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
    /// URI ต้นฉบับที่ได้รับมา — ต้องส่งต่อให้ Roblox ตามเดิมเพื่อรักษา auth ticket
    pub raw: String,
    /// มี `gameinfo` = URI นี้พก authentication ticket มาจากเบราว์เซอร์
    pub has_ticket: bool,
}

impl LaunchParams {
    pub fn from_url(url: &str) -> Result<Self> {
        let parsed = Url::parse(url)
            .map_err(|e| AppError::Protocol(format!("Invalid URL: {}", e)))?;

        let scheme = parsed.scheme();
        if scheme != "roblox-player" && scheme != "roblox" {
            return Err(AppError::Protocol(format!("Unsupported scheme: {}", scheme)));
        }

        // `roblox-player:1+launchmode:play+gameinfo:...` เป็น key/value คั่นด้วย '+'
        // ส่วน `roblox://experiences/start?placeId=...` ใช้ query string
        let mut fields: HashMap<String, String> = HashMap::new();

        for part in parsed.path().split('+') {
            if let Some((key, value)) = part.split_once(':') {
                fields.insert(key.to_lowercase(), percent_decode(value));
            }
        }

        for (key, value) in parsed.query_pairs() {
            fields.insert(key.to_lowercase(), value.into_owned());
        }

        let place_id = fields
            .get("placeid")
            .and_then(|value| value.parse::<u64>().ok())
            .or_else(|| {
                fields
                    .get("placelauncherurl")
                    .and_then(|value| place_id_from_launcher_url(value))
            })
            .unwrap_or(0);

        // ค่า `gameinfo` ที่เป็นตัวเลขล้วนคือ place id ปลอมจากไคลเอนต์เก่า ไม่ใช่ ticket
        let has_ticket = fields
            .get("gameinfo")
            .map(|ticket| !ticket.is_empty() && ticket.parse::<u64>().is_err())
            .unwrap_or(false);

        Ok(LaunchParams {
            place_id,
            job_id: non_empty(&fields, "jobid"),
            game_instance_id: non_empty(&fields, "gameinstanceid"),
            is_play_together: matches!(
                fields.get("isplaytogether").map(String::as_str),
                Some("true") | Some("1")
            ),
            launch_data: non_empty(&fields, "launchdata"),
            custom_args: fields
                .get("args")
                .or_else(|| fields.get("customargs"))
                .map(|value| {
                    value
                        .split(',')
                        .map(|part| part.trim().to_string())
                        .filter(|part| !part.is_empty())
                        .collect()
                })
                .unwrap_or_default(),
            raw: url.to_string(),
            has_ticket,
        })
    }
}

fn non_empty(fields: &HashMap<String, String>, key: &str) -> Option<String> {
    fields.get(key).filter(|value| !value.is_empty()).cloned()
}

fn percent_decode(value: &str) -> String {
    url::form_urlencoded::parse(format!("v={}", value).as_bytes())
        .next()
        .map(|(_, decoded)| decoded.into_owned())
        .unwrap_or_else(|| value.to_string())
}

fn place_id_from_launcher_url(value: &str) -> Option<u64> {
    let candidate = if value.contains("://") {
        value.to_string()
    } else {
        format!("https://{}", value)
    };

    Url::parse(&candidate)
        .ok()?
        .query_pairs()
        .find(|(key, _)| key.eq_ignore_ascii_case("placeId"))
        .and_then(|(_, place)| place.parse().ok())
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

pub fn is_protocol_registered(scheme: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        use winreg::RegKey;

        let hkcu = RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
        let Ok(command) = hkcu.open_subkey(format!(
            "Software\\Classes\\{}\\shell\\open\\command",
            scheme
        )) else {
            return false;
        };
        let Ok(value) = command.get_value::<String, _>("") else {
            return false;
        };

        // ถ้าคำสั่งชี้ไปที่โปรแกรมอื่น (เช่น RobloxClient) แปลว่าเรายังไม่ได้เป็นเจ้าของ scheme นี้
        std::env::current_exe()
            .map(|exe| value.to_lowercase().contains(&exe.display().to_string().to_lowercase()))
            .unwrap_or(false)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = scheme;
        false
    }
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
#[cfg(test)]
mod tests {
    use super::LaunchParams;

    #[test]
    fn parses_ticket_launch_uri() {
        let url = "roblox-player:1+launchmode:play+gameinfo:ABCDEF0123456789ABCDEF0123456789\
+launchtime:1700000000000+placelauncherurl:https%3A%2F%2Fassetgame.roblox.com%2Fgame%2FPlaceLauncher.ashx%3Frequest%3DRequestGame%26placeId%3D1818%26isPlayTogetherGame%3Dfalse\
+browsertrackerid:0+robloxLocale:en_us+gameLocale:en_us";

        let params = LaunchParams::from_url(url).expect("uri should parse");
        assert!(params.has_ticket, "gameinfo should be treated as a ticket");
        assert_eq!(params.place_id, 1818, "place id comes from placelauncherurl");
    }

    #[test]
    fn parses_experience_link_without_ticket() {
        let params =
            LaunchParams::from_url("roblox://experiences/start?placeId=4483381587&launchData=abc123")
                .expect("uri should parse");

        assert!(!params.has_ticket);
        assert_eq!(params.place_id, 4483381587);
        assert_eq!(params.launch_data.as_deref(), Some("abc123"));
    }

    #[test]
    fn numeric_gameinfo_is_not_a_ticket() {
        let params =
            LaunchParams::from_url("roblox-player:1+launchmode:play+gameinfo:1818").expect("uri should parse");

        assert!(!params.has_ticket);
        assert_eq!(params.place_id, 0);
    }

    #[test]
    fn rejects_foreign_scheme() {
        assert!(LaunchParams::from_url("https://example.com/?placeId=1").is_err());
    }
}
