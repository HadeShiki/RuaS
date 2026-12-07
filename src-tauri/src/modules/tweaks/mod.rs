// Tweaks - FastFlags, mods และ multi-instance (แนวทางแบบ Bloxstrap)
use crate::core::config::AppConfig;
use crate::core::{AppError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use tracing::{info, warn};

/// FastFlag ที่คุมเพดาน FPS ของ client
pub const FPS_FLAG: &str = "DFIntTaskSchedulerTargetFps";

const BACKUP_FILE: &str = "ClientAppSettings.backup.json";
const SNAPSHOT_FILE: &str = "tweaks.json";

#[cfg(target_os = "windows")]
static MULTI_INSTANCE_ACTIVE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FastFlagsState {
    /// ตำแหน่งไฟล์ ClientAppSettings.json (null เมื่อยังไม่พบ Roblox)
    pub path: Option<String>,
    pub values: BTreeMap<String, String>,
    pub backup_path: Option<String>,
    /// โฟลเดอร์ version ที่ไฟล์นี้อยู่ (เช่น version-abc123)
    pub version: Option<String>,
    /// version ที่ RuaS จำค่า flags ไว้ — ต่างจาก `version` แปลว่าเพิ่ง re-apply หลัง Roblox อัปเดต
    pub snapshot_version: Option<String>,
    /// true เมื่อเกมไม่ขึ้นหลังบันทึก flags ครั้งล่าสุด — ใช้เตือนให้กู้ backup
    pub last_launch_failed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModFileInfo {
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModsState {
    pub mods_dir: String,
    pub content_dir: Option<String>,
    pub files: Vec<ModFileInfo>,
}

/// ค่า flags ที่ RuaS จัดการอยู่ ใช้ re-apply ให้ client version ใหม่หลัง Roblox อัปเดต
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct TweaksSnapshot {
    version: Option<String>,
    fastflags: BTreeMap<String, String>,
    failed_after_write: bool,
}

fn version_dir(player: &Path) -> Option<PathBuf> {
    player.parent().map(Path::to_path_buf)
}

fn client_settings_dir(version: &Path) -> PathBuf {
    version.join("ClientSettings")
}

pub fn version_label(player: &Path) -> Option<String> {
    version_dir(player)?
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
}

pub fn fastflags_path(player: &Path) -> Option<PathBuf> {
    version_dir(player).map(|version| client_settings_dir(&version).join("ClientAppSettings.json"))
}

pub fn content_dir(player: &Path) -> Option<PathBuf> {
    version_dir(player).map(|version| version.join("content"))
}

/// โฟลเดอร์ mods ของ RuaS เอง — ไฟล์ในนี้จะถูกคัดลอกลง `content/` ก่อนเปิดเกม
pub fn mods_dir() -> Result<PathBuf> {
    let dir = AppConfig::data_dir()?.join("mods");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn snapshot_path() -> Result<PathBuf> {
    Ok(AppConfig::data_dir()?.join(SNAPSHOT_FILE))
}

fn load_snapshot() -> TweaksSnapshot {
    snapshot_path()
        .ok()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_snapshot(snapshot: &TweaksSnapshot) -> Result<()> {
    let path = snapshot_path()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(snapshot)?)?;
    Ok(())
}

fn normalize(values: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    values
        .iter()
        .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
        .filter(|(key, _)| !key.is_empty())
        .collect()
}

fn parse_flags(raw: &str) -> Result<BTreeMap<String, String>> {
    let value: serde_json::Value = serde_json::from_str(raw)?;
    let object = value.as_object().ok_or_else(|| {
        AppError::Settings("ClientAppSettings.json must be a JSON object".to_string())
    })?;

    let mut values = BTreeMap::new();
    for (key, value) in object {
        let text = match value {
            serde_json::Value::String(text) => text.clone(),
            serde_json::Value::Null => continue,
            other => other.to_string(),
        };
        values.insert(key.clone(), text);
    }

    Ok(values)
}

pub fn read_fastflags(player: Option<&Path>) -> Result<FastFlagsState> {
    let snapshot = load_snapshot();

    let Some(player) = player else {
        return Ok(FastFlagsState {
            path: None,
            values: BTreeMap::new(),
            backup_path: None,
            version: None,
            snapshot_version: snapshot.version,
            last_launch_failed: snapshot.failed_after_write,
        });
    };

    let Some(path) = fastflags_path(player) else {
        return Ok(FastFlagsState {
            path: None,
            values: BTreeMap::new(),
            backup_path: None,
            version: None,
            snapshot_version: snapshot.version,
            last_launch_failed: snapshot.failed_after_write,
        });
    };

    let values = if path.exists() {
        parse_flags(&std::fs::read_to_string(&path)?)?
    } else {
        BTreeMap::new()
    };

    let backup = path.with_file_name(BACKUP_FILE);

    Ok(FastFlagsState {
        path: Some(path.display().to_string()),
        values,
        backup_path: backup.exists().then(|| backup.display().to_string()),
        version: version_label(player),
        snapshot_version: snapshot.version,
        last_launch_failed: snapshot.failed_after_write,
    })
}

fn write_flags_file(player: &Path, values: &BTreeMap<String, String>) -> Result<()> {
    let path = fastflags_path(player).ok_or_else(|| {
        AppError::RobloxNotFound("Roblox path has no parent folder".to_string())
    })?;

    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }

    // เก็บไฟล์เดิมไว้ครั้งเดียวก่อน RuaS เขียนทับครั้งแรก
    let backup = path.with_file_name(BACKUP_FILE);
    if path.exists() && !backup.exists() {
        std::fs::copy(&path, &backup)?;
        info!("Backed up ClientAppSettings.json to {:?}", backup);
    }

    let values = normalize(values);
    std::fs::write(&path, serde_json::to_string_pretty(&values)?)?;
    info!("Saved {} fast flag(s) to {:?}", values.len(), path);

    Ok(())
}

/// บันทึก flags ที่ผู้ใช้แก้ และจำค่าไว้สำหรับ re-apply หลัง Roblox อัปเดต
pub fn save_fastflags(player: &Path, values: &BTreeMap<String, String>) -> Result<()> {
    write_flags_file(player, values)?;

    let mut snapshot = load_snapshot();
    snapshot.version = version_label(player);
    snapshot.fastflags = normalize(values);
    snapshot.failed_after_write = false;
    save_snapshot(&snapshot)
}

pub fn set_fps_cap(player: &Path, limit: Option<u32>) -> Result<FastFlagsState> {
    let mut state = read_fastflags(Some(player))?;

    match limit {
        Some(fps) => {
            state.values.insert(FPS_FLAG.to_string(), fps.to_string());
        }
        None => {
            state.values.remove(FPS_FLAG);
        }
    }

    save_fastflags(player, &state.values)?;
    read_fastflags(Some(player))
}

/// ถ้า Roblox ลง version ใหม่ ให้เขียน flags ที่จำไว้ลง version นั้นทันที
/// (Roblox เขียนทับ/ย้าย ClientSettings ทุกครั้งที่อัปเดต)
pub fn sync_after_update(player: &Path) -> Result<bool> {
    let mut snapshot = load_snapshot();
    if snapshot.fastflags.is_empty() {
        return Ok(false);
    }

    let current = version_label(player);
    if snapshot.version == current {
        return Ok(false);
    }

    write_flags_file(player, &snapshot.fastflags)?;
    snapshot.version = current;
    save_snapshot(&snapshot)?;
    info!("Re-applied fast flags to the new Roblox version");
    Ok(true)
}

/// ใช้เตือนผู้ใช้ว่า flags ชุดล่าสุดทำเกมเปิดไม่ขึ้น
pub fn mark_launch(success: bool) {
    let snapshot = load_snapshot();
    if snapshot.fastflags.is_empty() {
        return;
    }

    let failed = !success;
    if snapshot.failed_after_write != failed {
        let mut snapshot = snapshot;
        snapshot.failed_after_write = failed;
        if let Err(e) = save_snapshot(&snapshot) {
            warn!("Could not persist launch state: {}", e);
        }
    }
}

/// คืนค่าไฟล์ต้นฉบับที่สำรองไว้ก่อน RuaS เขียน flags
pub fn restore_fastflags_backup(player: &Path) -> Result<FastFlagsState> {
    let path = fastflags_path(player).ok_or_else(|| {
        AppError::RobloxNotFound("Roblox path has no parent folder".to_string())
    })?;
    let backup = path.with_file_name(BACKUP_FILE);

    if !backup.exists() {
        return Err(AppError::NotFound(
            "No backup of ClientAppSettings.json exists yet".to_string(),
        ));
    }

    std::fs::copy(&backup, &path)?;

    let mut snapshot = load_snapshot();
    snapshot.fastflags.clear();
    snapshot.failed_after_write = false;
    snapshot.version = version_label(player);
    save_snapshot(&snapshot)?;
    info!("Restored ClientAppSettings.json from backup");

    read_fastflags(Some(player))
}

pub fn list_mods(player: Option<&Path>) -> Result<ModsState> {
    let mods = mods_dir()?;
    let mut files = Vec::new();

    for entry in walkdir::WalkDir::new(&mods).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let Ok(relative) = entry.path().strip_prefix(&mods) else {
            continue;
        };
        files.push(ModFileInfo {
            name: relative.to_string_lossy().replace('\\', "/"),
            size: entry.metadata().map(|meta| meta.len()).unwrap_or(0),
        });
    }

    files.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(ModsState {
        mods_dir: mods.display().to_string(),
        content_dir: player.and_then(content_dir).map(|dir| dir.display().to_string()),
        files,
    })
}

/// คัดลอกไฟล์ mods ลง `Versions\<version>\content` — เรียกก่อนเปิดเกมทุกครั้ง
pub fn install_mods(player: &Path) -> Result<usize> {
    let source = mods_dir()?;
    let Some(target) = content_dir(player) else {
        return Ok(0);
    };

    if !target.exists() {
        return Ok(0);
    }

    let mut copied = 0usize;

    for entry in walkdir::WalkDir::new(&source).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }

        let Ok(relative) = entry.path().strip_prefix(&source) else {
            continue;
        };

        let destination = target.join(relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let same_size = std::fs::metadata(entry.path())
            .ok()
            .map(|meta| meta.len())
            .zip(std::fs::metadata(&destination).ok().map(|meta| meta.len()))
            .map(|(source_len, target_len)| source_len == target_len)
            .unwrap_or(false);

        if same_size {
            continue;
        }

        std::fs::copy(entry.path(), &destination)?;
        copied += 1;
    }

    Ok(copied)
}

/// ถือ mutex ชื่อเดียวกับ singleton event ของ Roblox ไว้ตลอดอายุแอป
/// ทำให้ CreateEvent ของ client ใหม่ล้มเหลวและเปิดได้หลายอินสแตนซ์
#[cfg(target_os = "windows")]
pub fn enable_multi_instance() -> bool {
    use std::sync::atomic::Ordering;
    use windows::core::w;
    use windows::Win32::System::Threading::CreateMutexW;

    // ถ้าครั้งแรกพลาด (Roblox ถือชื่อนี้อยู่) ให้ลองใหม่ได้หลังผู้ใช้ปิด client
    if MULTI_INSTANCE_ACTIVE.load(Ordering::SeqCst) {
        return true;
    }

    unsafe {
        match CreateMutexW(None, false, w!("ROBLOX_singletonEvent")) {
            Ok(handle) => {
                // HANDLE is a plain Copy pointer in windows-rs (no Drop), so the kernel
                // keeps the mutex alive until the process exits even after this scope ends.
                // Just ignore the value to avoid the unused-variable warning.
                let _ = handle;
                MULTI_INSTANCE_ACTIVE.store(true, Ordering::SeqCst);
                info!("Multi-instance guard is active");
                true
            }
            Err(_) => {
                warn!("Multi-instance guard unavailable; close every running Roblox client first");
                false
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn enable_multi_instance() -> bool {
    false
}

#[cfg(target_os = "windows")]
pub fn multi_instance_active() -> bool {
    MULTI_INSTANCE_ACTIVE.load(std::sync::atomic::Ordering::SeqCst)
}

#[cfg(not(target_os = "windows"))]
pub fn multi_instance_active() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::{normalize, parse_flags};
    use std::collections::BTreeMap;

    #[test]
    fn parses_numeric_flags_as_strings() {
        let values = parse_flags(r#"{"DFIntTaskSchedulerTargetFps": 240, "FFlagA": true}"#)
            .expect("flags should parse");

        assert_eq!(values.get("DFIntTaskSchedulerTargetFps"), Some(&"240".to_string()));
        assert_eq!(values.get("FFlagA"), Some(&"true".to_string()));
    }

    #[test]
    fn rejects_non_object_documents() {
        assert!(parse_flags("[1, 2, 3]").is_err());
        assert!(parse_flags("not json").is_err());
    }

    #[test]
    fn normalizes_keys_and_values() {
        let mut raw = BTreeMap::new();
        raw.insert("  FFlagTest  ".to_string(), " true ".to_string());
        raw.insert("   ".to_string(), "1".to_string());

        let flags: BTreeMap<String, String> = normalize(&raw);
        assert_eq!(flags.len(), 1);
        assert_eq!(flags.get("FFlagTest"), Some(&"true".to_string()));
    }
}
