use crate::core::config::AppConfig;
use crate::core::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use tracing::{info, warn};

pub const FPS_FLAG: &str = "DFIntTaskSchedulerTargetFps";

const BACKUP_FILE: &str = "ClientAppSettings.backup.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FastFlagsState {
    pub path: Option<String>,
    pub values: BTreeMap<String, String>,
    pub backup_path: Option<String>,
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

fn version_dir(player: &Path) -> Option<PathBuf> {
    player.parent().map(Path::to_path_buf)
}

fn client_settings_dir(version: &Path) -> PathBuf {
    version.join("ClientSettings")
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
        crate::core::AppError::Settings("ClientAppSettings.json must be a JSON object".to_string())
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
    let Some(player) = player else {
        return Ok(FastFlagsState {
            path: None,
            values: BTreeMap::new(),
            backup_path: None,
        });
    };

    let Some(path) = fastflags_path(player) else {
        return Ok(FastFlagsState {
            path: None,
            values: BTreeMap::new(),
            backup_path: None,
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
    })
}

pub fn write_fastflags(player: &Path, values: &BTreeMap<String, String>) -> Result<()> {
    let path = fastflags_path(player).ok_or_else(|| {
        crate::core::AppError::RobloxNotFound("Roblox path has no parent folder".to_string())
    })?;

    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }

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

    write_fastflags(player, &state.values)?;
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
        content_dir: player
            .and_then(content_dir)
            .map(|dir| dir.display().to_string()),
        files,
    })
}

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

#[cfg(target_os = "windows")]
pub fn enable_multi_instance() -> bool {
    use std::sync::atomic::{AtomicBool, Ordering};
    use windows::core::w;
    use windows::Win32::System::Threading::CreateMutexW;

    static ACTIVE: AtomicBool = AtomicBool::new(false);

    if ACTIVE.load(Ordering::SeqCst) {
        return true;
    }

    unsafe {
        match CreateMutexW(None, false, w!("ROBLOX_singletonEvent")) {
            Ok(_guard) => {
                ACTIVE.store(true, Ordering::SeqCst);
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

#[cfg(test)]
mod tests {
    use super::parse_flags;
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

        let flags: BTreeMap<String, String> = super::normalize(&raw);
        assert_eq!(flags.len(), 1);
        assert_eq!(flags.get("FFlagTest"), Some(&"true".to_string()));
    }
}
