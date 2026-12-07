use crate::core::error::Result;
use directories::ProjectDirs;
use figment::{Figment, providers::{Format, Toml, Env}};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use toml;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub app: AppSettings,
    pub launcher: LauncherSettings,
    pub updater: UpdaterSettings,
    pub ui: UiSettings,
    pub advanced: AdvancedSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub name: String,
    pub version: String,
    pub author: String,
    pub github_repo: String,
    pub protocol_scheme: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LauncherSettings {
    pub roblox_path: Option<PathBuf>,
    pub auto_detect: bool,
    pub launch_args: Vec<String>,
    pub kill_existing: bool,
    pub wait_for_exit: bool,
    pub custom_client: Option<PathBuf>,
    /// เปิด Roblox ได้หลายอินสแตนซ์พร้อมกัน (Bloxstrap-style)
    #[serde(default)]
    pub multi_instance: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdaterSettings {
    pub enabled: bool,
    pub check_interval_hours: u64,
    pub auto_download: bool,
    pub auto_install: bool,
    pub channel: UpdateChannel,
    pub github_repo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum UpdateChannel {
    Stable,
    Beta,
    Nightly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiSettings {
    pub theme: Theme,
    pub accent_color: String,
    pub animations_enabled: bool,
    pub reduced_motion: bool,
    pub compact_mode: bool,
    pub language: String,
    pub start_minimized: bool,
    pub minimize_to_tray: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedSettings {
    pub log_level: LogLevel,
    pub debug_mode: bool,
    pub telemetry_enabled: bool,
    pub hardware_acceleration: bool,
    pub custom_css: Option<String>,
    pub experimental_features: bool,
    /// Enable Discord Rich Presence (Bloxstrap-style). Requires a valid application id.
    #[serde(default)]
    pub discord_rich_presence: bool,
    /// Discord application (client) id used for Rich Presence.
    #[serde(default)]
    pub discord_application_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app: AppSettings {
                name: "RuaS".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                author: "Lunar".to_string(),
                github_repo: "HadeShiki/RuaS".to_string(),
                protocol_scheme: "roblox-player".to_string(),
            },
            launcher: LauncherSettings {
                roblox_path: None,
                auto_detect: true,
                launch_args: vec![],
                kill_existing: false,
                wait_for_exit: false,
                custom_client: None,
                multi_instance: false,
            },
            updater: UpdaterSettings {
                enabled: true,
                check_interval_hours: 4,
                auto_download: true,
                auto_install: false,
                channel: UpdateChannel::Stable,
                github_repo: "HadeShiki/RuaS".to_string(),
            },
            ui: UiSettings {
                theme: Theme::System,
                accent_color: "#38bdf8".to_string(),
                animations_enabled: true,
                reduced_motion: false,
                compact_mode: false,
                language: "en".to_string(),
                start_minimized: false,
                minimize_to_tray: true,
            },
            advanced: AdvancedSettings {
                log_level: LogLevel::Info,
                debug_mode: false,
                telemetry_enabled: false,
                hardware_acceleration: true,
                custom_css: None,
                experimental_features: false,
                discord_rich_presence: false,
                discord_application_id: String::new(),
            },
        }
    }
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let config_dir = Self::config_dir()?;
        let config_path = config_dir.join("config.toml");

        let figment = Figment::new()
            .merge(Toml::file(config_path))
            .merge(Env::prefixed("RUAS_").global());

        Ok(figment.extract()?)
    }

    pub fn save(&self) -> Result<()> {
        let config_dir = Self::config_dir()?;
        std::fs::create_dir_all(&config_dir)?;
        let config_path = config_dir.join("config.toml");
        let toml = toml::to_string_pretty(self)?;
        std::fs::write(config_path, toml)?;
        Ok(())
    }

    pub fn config_dir() -> Result<PathBuf> {
        ProjectDirs::from("com", "lunar", "ruas")
            .map(|dirs| dirs.config_dir().to_path_buf())
            .ok_or_else(|| crate::core::error::AppError::Settings("Could not determine config directory".to_string()))
    }

    pub fn data_dir() -> Result<PathBuf> {
        ProjectDirs::from("com", "lunar", "ruas")
            .map(|dirs| dirs.data_dir().to_path_buf())
            .ok_or_else(|| crate::core::error::AppError::Settings("Could not determine data directory".to_string()))
    }

    pub fn cache_dir() -> Result<PathBuf> {
        ProjectDirs::from("com", "lunar", "ruas")
            .map(|dirs| dirs.cache_dir().to_path_buf())
            .ok_or_else(|| crate::core::error::AppError::Settings("Could not determine cache directory".to_string()))
    }
}