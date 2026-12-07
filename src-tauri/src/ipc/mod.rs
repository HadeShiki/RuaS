use serde::{Deserialize, Serialize};
use crate::core::config::{Theme, UpdateChannel, LogLevel};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherConfig {
    pub roblox_path: Option<String>,
    pub auto_detect: bool,
    pub launch_args: Vec<String>,
    pub kill_existing: bool,
    pub wait_for_exit: bool,
    pub custom_client: Option<String>,
    #[serde(default)]
    pub multi_instance: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdaterConfig {
    pub enabled: bool,
    pub check_interval_hours: u64,
    pub auto_download: bool,
    pub auto_install: bool,
    pub channel: UpdateChannel,
    pub github_repo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiConfig {
    pub theme: Theme,
    pub accent_color: String,
    pub animations_enabled: bool,
    pub reduced_motion: bool,
    pub compact_mode: bool,
    pub language: String,
    pub start_minimized: bool,
    pub minimize_to_tray: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedConfig {
    pub log_level: LogLevel,
    pub debug_mode: bool,
    pub telemetry_enabled: bool,
    pub hardware_acceleration: bool,
    pub custom_css: Option<String>,
    pub experimental_features: bool,
    #[serde(default)]
    pub discord_rich_presence: bool,
    #[serde(default)]
    pub discord_application_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchRequest {
    pub place_id: u64,
    pub job_id: Option<String>,
    pub game_instance_id: Option<String>,
    pub is_play_together: bool,
    pub launch_data: Option<String>,
    pub custom_args: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchResponse {
    pub success: bool,
    pub pid: Option<u32>,
    pub place_id: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub available: bool,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub release_name: Option<String>,
    pub changelog: Option<String>,
    pub download_url: Option<String>,
    pub published_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub progress: f32,
    pub downloaded: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RobloxProcessInfo {
    pub pid: u32,
    pub place_id: Option<u64>,
    pub started_at: String,
    pub executable_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub author: String,
    pub github_repo: String,
    pub protocol_scheme: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsExport {
    pub launcher: LauncherConfig,
    pub updater: UpdaterConfig,
    pub ui: UiConfig,
    pub advanced: AdvancedConfig,
}