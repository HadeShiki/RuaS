use crate::core::{AppError, Result};
use std::path::{Path, PathBuf};
use tracing::info;

#[cfg(target_os = "windows")]
use winreg::enums::*;
#[cfg(target_os = "windows")]
use std::os::windows::ffi::OsStrExt;

pub struct RobloxDetector;

impl RobloxDetector {
    pub fn find_roblox() -> Result<PathBuf> {
        #[cfg(target_os = "windows")]
        {
            if let Some(path) = Self::find_windows()? {
                return Ok(path);
            }
        }
        #[cfg(target_os = "macos")]
        {
            if let Some(path) = Self::find_macos()? {
                return Ok(path);
            }
        }
        #[cfg(target_os = "linux")]
        {
            if let Some(path) = Self::find_linux()? {
                return Ok(path);
            }
        }
        Err(AppError::RobloxNotFound("Roblox installation not found".to_string()))
    }

    #[cfg(target_os = "windows")]
    fn find_windows() -> Result<Option<PathBuf>> {
        // เก็บแค่ค่าคงที่ของ hive (Copy) แล้วสร้าง RegKey ใหม่ในแต่ละรอบ
        // เพราะ RegKey ไม่ implement Copy จึงใช้ซ้ำใน array ไม่ได้
        let paths = [
            (HKEY_CURRENT_USER, r"Software\Roblox\RobloxStudioBrowser\roblox.com"),
            (HKEY_LOCAL_MACHINE, r"Software\Roblox\RobloxStudioBrowser\roblox.com"),
            (HKEY_CURRENT_USER, r"Software\Classes\roblox-player\shell\open\command"),
            (HKEY_LOCAL_MACHINE, r"Software\Classes\roblox-player\shell\open\command"),
        ];

        for (hive, key_path) in paths {
            let root = winreg::RegKey::predef(hive);
            if let Ok(key) = root.open_subkey(key_path) {
                if let Ok(value) = key.get_value::<String, _>("") {
                    let path = Self::extract_path_from_command(&value);
                    if path.exists() {
                        info!("Found Roblox at: {:?}", path);
                        return Ok(Some(path));
                    }
                }
            }
        }

        for root in Self::version_roots() {
            if let Some(player_path) = Self::newest_player_in(&root) {
                info!("Found Roblox at: {:?}", player_path);
                return Ok(Some(player_path));
            }
        }

        Ok(None)
    }

    #[cfg(target_os = "windows")]
    fn version_roots() -> Vec<PathBuf> {
        ["LOCALAPPDATA", "PROGRAMFILES"]
            .iter()
            .filter_map(|variable| std::env::var(variable).ok())
            .map(|base| Path::new(&base).join("Roblox\\Versions"))
            .filter(|root| root.exists())
            .collect()
    }

    /// Roblox เก็บหลายเวอร์ชันไว้พร้อมกัน — ต้องเลือกตัวที่ใหม่ที่สุด ไม่ใช่ตัวแรกที่เจอ
    #[cfg(target_os = "windows")]
    fn newest_player_in(root: &Path) -> Option<PathBuf> {
        let mut newest: Option<(std::time::SystemTime, PathBuf)> = None;

        for entry in std::fs::read_dir(root).ok()? {
            let player_path = entry.ok()?.path().join("RobloxPlayerBeta.exe");
            if !player_path.exists() {
                continue;
            }

            let modified = std::fs::metadata(&player_path)
                .and_then(|meta| meta.modified())
                .unwrap_or(std::time::UNIX_EPOCH);

            let is_newer = newest
                .as_ref()
                .map(|(best, _)| modified > *best)
                .unwrap_or(true);

            if is_newer {
                newest = Some((modified, player_path));
            }
        }

        newest.map(|(_, path)| path)
    }

    #[cfg(target_os = "windows")]
    fn extract_path_from_command(cmd: &str) -> PathBuf {
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        for part in parts {
            let trimmed = part.trim_matches('"');
            let path = Path::new(trimmed);
            if path.exists() && path.extension().map_or(false, |ext| ext == "exe") {
                return path.to_path_buf();
            }
        }
        PathBuf::from(cmd)
    }

    #[cfg(target_os = "macos")]
    fn find_macos() -> Result<Option<PathBuf>> {
        let paths = [
            "/Applications/Roblox.app/Contents/MacOS/RobloxPlayer",
            "/Applications/RobloxPlayer.app/Contents/MacOS/RobloxPlayer",
            "/Applications/Roblox Studio.app/Contents/MacOS/RobloxPlayer",
        ];

        for path in paths {
            let p = Path::new(path);
            if p.exists() {
                return Ok(Some(p.to_path_buf()));
            }
        }
        Ok(None)
    }

    #[cfg(target_os = "linux")]
    fn find_linux() -> Result<Option<PathBuf>> {
        let paths = [
            "/usr/bin/roblox-player",
            "/usr/local/bin/roblox-player",
            "/opt/roblox/roblox-player",
        ];

        for path in paths {
            let p = Path::new(path);
            if p.exists() {
                return Ok(Some(p.to_path_buf()));
            }
        }

        if let Ok(home) = std::env::var("HOME") {
            let flatpak = Path::new(&home).join(".var/app/org.roblox.Roblox/data/roblox-player");
            if flatpak.exists() {
                return Ok(Some(flatpak));
            }
        }

        Ok(None)
    }

    pub fn get_version(path: &Path) -> Result<String> {
        #[cfg(target_os = "windows")]
        {
            use winapi::um::winver::GetFileVersionInfoSizeW;
            use winapi::um::winver::GetFileVersionInfoW;
            use winapi::um::winver::VerQueryValueW;
            use std::ptr;

            let path_wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
            let size = unsafe { GetFileVersionInfoSizeW(path_wide.as_ptr(), ptr::null_mut()) };
            if size == 0 {
                return Err(AppError::Internal("Failed to get version info size".to_string()));
            }

            let mut buffer = vec![0u8; size as usize];
            if unsafe { GetFileVersionInfoW(path_wide.as_ptr(), 0, size, buffer.as_mut_ptr() as *mut _) } == 0 {
                return Err(AppError::Internal("Failed to get version info".to_string()));
            }

            let mut sub_block = "StringFileInfo\\040904b0\\FileVersion";
            let mut sub_block_wide: Vec<u16> = sub_block.encode_utf16().chain(Some(0)).collect();
            // winapi ต้องการ winapi::ctypes::c_void ไม่ใช่ std::ffi::c_void
            let mut value_ptr: *mut winapi::ctypes::c_void = ptr::null_mut();
            let mut value_len: u32 = 0;

            if unsafe { VerQueryValueW(buffer.as_ptr() as *const _, sub_block_wide.as_mut_ptr(), &mut value_ptr, &mut value_len) } == 0 {
                return Err(AppError::Internal("Failed to query version value".to_string()));
            }

            let version_slice = unsafe { std::slice::from_raw_parts(value_ptr as *const u16, value_len as usize) };
            let version = String::from_utf16_lossy(version_slice).trim_end_matches('\0').to_string();
            Ok(version)
        }

        #[cfg(not(target_os = "windows"))]
        {
            Ok("unknown".to_string())
        }
    }
}
