use crate::core::{AppError, Result};
use std::collections::HashMap;
use url::Url;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LaunchParams {
    pub place_id: u64,
    pub job_id: Option<String>,
    pub game_instance_id: Option<String>,
    pub is_play_together: bool,
    pub launch_data: Option<String>,
    pub custom_args: Vec<String>,
}

impl LaunchParams {
    pub fn from_url(url: &str) -> Result<Self> {
        let parsed = Url::parse(url).map_err(|e| AppError::Protocol(format!("Invalid URL: {}", e)))?;

        if parsed.scheme() != "roblox-player" && parsed.scheme() != "roblox" {
            return Err(AppError::Protocol(format!("Unsupported scheme: {}", parsed.scheme())));
        }

        let mut params = LaunchParams {
            place_id: 0,
            job_id: None,
            game_instance_id: None,
            is_play_together: false,
            launch_data: None,
            custom_args: Vec::new(),
        };

        for (key, value) in parsed.query_pairs() {
            match key.as_ref() {
                "placeId" | "place_id" => {
                    params.place_id = value.parse().map_err(|_| {
                        AppError::Protocol(format!("Invalid placeId: {}", value))
                    })?;
                }
                "jobId" | "job_id" => {
                    params.job_id = Some(value.to_string());
                }
                "gameInstanceId" | "game_instance_id" => {
                    params.game_instance_id = Some(value.to_string());
                }
                "isPlayTogether" | "is_play_together" => {
                    params.is_play_together = value == "true" || value == "1";
                }
                "launchData" | "launch_data" => {
                    params.launch_data = Some(value.to_string());
                }
                "args" | "customArgs" | "custom_args" => {
                    params.custom_args = value.split(',').map(|s| s.trim().to_string()).collect();
                }
                _ => {}
            }
        }

        if params.place_id == 0 {
            return Err(AppError::Protocol("Missing placeId".to_string()));
        }

        Ok(params)
    }

    pub fn to_args(&self, roblox_path: &std::path::Path) -> Vec<String> {
        let mut args = Vec::new();

        args.push("--app".to_string());
        args.push(format!("roblox-player:1+launchmode:play+gameinfo:{}", self.place_id));

        if let Some(job_id) = &self.job_id {
            args.push(format!("+jobId:{}", job_id));
        }

        if let Some(instance_id) = &self.game_instance_id {
            args.push(format!("+gameInstanceId:{}", instance_id));
        }

        if self.is_play_together {
            args.push("+isPlayTogether:true".to_string());
        }

        if let Some(launch_data) = &self.launch_data {
            args.push(format!("+launchData:{}", launch_data));
        }

        args.extend(self.custom_args.clone());

        args
    }
}

pub fn register_protocol(scheme: &str) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        use std::ffi::OsString;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let classes = hkcu.open_subkey_with_flags("Software\\Classes", KEY_WRITE)?;

        let (protocol_key, _) = classes.create_subkey(&format!("{}\\shell\\open\\command", scheme))?;

        let exe_path = std::env::current_exe()?;
        let command = format!("\"{}\" \"%1\"", exe_path.display());

        protocol_key.set_value("", &command)?;

        let (scheme_key, _) = classes.create_subkey(scheme)?;
        scheme_key.set_value("", &format!("URL:{} Protocol", scheme))?;
        scheme_key.set_value("URL Protocol", &"")?;
        scheme_key.set_value("FriendlyTypeName", &format!("{} Protocol", scheme))?;

        let (icon_key, _) = scheme_key.create_subkey("DefaultIcon")?;
        icon_key.set_value("", &format!("\"{}\",0", exe_path.display()))?;
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let bundle_id = "com.lunar.ruas";
        Command::new("defaults")
            .args(["write", "com.apple.LaunchServices/com.apple.launchservices.secure", "LSHandlers", "-array-add", &format!("{{LSHandlerURLScheme={}; LSHandlerRoleAll={};}}", scheme, bundle_id)])
            .output()?;
    }

    #[cfg(target_os = "linux")]
    {
        use std::fs;
        let desktop_entry = format!(
            r#"[Desktop Entry]
Type=Application
Name=RuaS
Exec={} %u
MimeType=x-scheme-handler/{};
Terminal=false
Categories=Game;
"#,
            std::env::current_exe()?.display(),
            scheme
        );

        let applications_dir = dirs::data_dir()
            .ok_or_else(|| AppError::Internal("Could not find data directory".to_string()))?
            .join("applications");

        fs::create_dir_all(&applications_dir)?;
        fs::write(applications_dir.join("ruas.desktop"), desktop_entry)?;

        Command::new("update-desktop-database")
            .arg(&applications_dir)
            .output()
            .ok();
    }

    Ok(())
}

pub fn unregister_protocol(scheme: &str) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::*;
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let classes = hkcu.open_subkey_with_flags("Software\\Classes", KEY_WRITE)?;

        let _ = classes.delete_subkey_all(&format!("{}\\shell", scheme));
        let _ = classes.delete_subkey_all(scheme);
    }

    Ok(())
}