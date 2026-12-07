use crate::core::{AppError, Result};
use crate::modules::launcher::Launcher;
use crate::modules::{DeepLinkHandler, tweaks};
use crate::modules::launcher::args::LaunchConfig;
use crate::modules::updater::Updater;
use crate::modules::settings::SettingsManager;
use crate::ipc::*;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::{open_url, reveal_item_in_dir};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, warn};

pub struct LauncherState(pub Arc<Mutex<Launcher>>);
pub struct UpdaterState(pub Arc<Mutex<Updater>>);
pub struct SettingsState(pub Arc<Mutex<SettingsManager>>);
pub type DiscordState = crate::modules::DiscordState;

#[tauri::command]
pub async fn get_app_info() -> Result<AppInfo> {
    Ok(AppInfo {
        name: "RuaS".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        author: "Lunar".to_string(),
        github_repo: "HadeShiki/RuaS".to_string(),
        protocol_scheme: "roblox-player".to_string(),
    })
}

#[tauri::command]
pub async fn detect_roblox(launcher: State<'_, LauncherState>) -> Result<Option<String>> {
    let launcher = launcher.0.lock().await;
    match launcher.detect_roblox().await {
        Ok(path) => Ok(Some(path.display().to_string())),
        Err(_) => Ok(None),
    }
}

#[tauri::command]
pub async fn get_roblox_path(launcher: State<'_, LauncherState>) -> Result<Option<String>> {
    let launcher = launcher.0.lock().await;
    Ok(launcher.get_roblox_path().await.map(|p| p.display().to_string()))
}

#[tauri::command]
pub async fn set_roblox_path(path: String, launcher: State<'_, LauncherState>) -> Result<()> {
    let launcher = launcher.0.lock().await;
    launcher.set_roblox_path(std::path::PathBuf::from(path)).await
}

#[tauri::command]
pub async fn launch_game(request: LaunchRequest, launcher: State<'_, LauncherState>) -> Result<LaunchResponse> {
    let launcher = launcher.0.lock().await;

    let config = LaunchConfig {
        place_id: request.place_id,
        job_id: request.job_id,
        game_instance_id: request.game_instance_id,
        is_play_together: request.is_play_together,
        launch_data: request.launch_data,
        custom_args: request.custom_args,
        ..Default::default()
    };

    let result = launcher.launch_game(config).await?;

    Ok(LaunchResponse {
        success: result.success,
        pid: result.pid,
        place_id: result.place_id,
        error: result.error,
    })
}

#[tauri::command]
pub async fn launch_from_url(url: String, launcher: State<'_, LauncherState>) -> Result<LaunchResponse> {
    let launcher = launcher.0.lock().await;
    let result = launcher.launch_from_url(&url).await?;

    Ok(LaunchResponse {
        success: result.success,
        pid: result.pid,
        place_id: result.place_id,
        error: result.error,
    })
}

#[tauri::command]
pub async fn get_active_processes(launcher: State<'_, LauncherState>) -> Result<Vec<RobloxProcessInfo>> {
    let launcher = launcher.0.lock().await;
    let processes = launcher.get_active_processes().await;

    Ok(processes.into_iter().map(|p| RobloxProcessInfo {
        pid: p.pid,
        place_id: p.place_id,
        started_at: p.started_at.to_rfc3339(),
        executable_path: p.executable_path,
    }).collect())
}

#[tauri::command]
pub async fn kill_process(pid: u32, launcher: State<'_, LauncherState>) -> Result<bool> {
    let launcher = launcher.0.lock().await;
    launcher.kill_process(pid).await
}

#[tauri::command]
pub async fn kill_all_processes(launcher: State<'_, LauncherState>) -> Result<usize> {
    let launcher = launcher.0.lock().await;
    launcher.kill_all_processes().await
}

#[tauri::command]
pub async fn check_updates(updater: State<'_, UpdaterState>) -> Result<UpdateInfo> {
    let updater = updater.0.lock().await;
    let info = updater.check_for_updates().await?;

    Ok(UpdateInfo {
        available: info.available,
        current_version: info.current_version,
        latest_version: info.latest_version,
        release_name: info.release.as_ref().map(|r| r.name.clone()),
        changelog: info.changelog,
        download_url: info.download_url,
        published_at: info.release.as_ref().map(|r| r.published_at.clone()),
    })
}

#[tauri::command]
pub async fn download_update(download_url: String, updater: State<'_, UpdaterState>) -> Result<String> {
    let updater = updater.0.lock().await;
    let cache_dir = crate::core::config::AppConfig::cache_dir()?;
    let dest = cache_dir.join("update").join("update_installer");

    std::fs::create_dir_all(dest.parent().unwrap())?;

    let path = updater.download_update(&download_url, &dest).await?;
    Ok(path.display().to_string())
}

#[tauri::command]
pub async fn install_update(path: String, updater: State<'_, UpdaterState>) -> Result<()> {
    let updater = updater.0.lock().await;
    updater.install_update(std::path::Path::new(&path)).await
}

#[tauri::command]
pub async fn get_settings(settings: State<'_, SettingsState>) -> Result<SettingsExport> {
    let settings = settings.0.lock().await;
    let config = settings.get_config().await;

    Ok(SettingsExport {
        launcher: LauncherConfig {
            roblox_path: config.launcher.roblox_path.map(|p| p.display().to_string()),
            auto_detect: config.launcher.auto_detect,
            launch_args: config.launcher.launch_args,
            kill_existing: config.launcher.kill_existing,
            wait_for_exit: config.launcher.wait_for_exit,
            custom_client: config.launcher.custom_client.map(|p| p.display().to_string()),
            multi_instance: config.launcher.multi_instance,
        },
        updater: UpdaterConfig {
            enabled: config.updater.enabled,
            check_interval_hours: config.updater.check_interval_hours,
            auto_download: config.updater.auto_download,
            auto_install: config.updater.auto_install,
            channel: config.updater.channel,
            github_repo: config.updater.github_repo,
        },
        ui: UiConfig {
            theme: config.ui.theme,
            accent_color: config.ui.accent_color,
            animations_enabled: config.ui.animations_enabled,
            reduced_motion: config.ui.reduced_motion,
            compact_mode: config.ui.compact_mode,
            language: config.ui.language,
            start_minimized: config.ui.start_minimized,
            minimize_to_tray: config.ui.minimize_to_tray,
        },
        advanced: AdvancedConfig {
            log_level: config.advanced.log_level,
            debug_mode: config.advanced.debug_mode,
            telemetry_enabled: config.advanced.telemetry_enabled,
            hardware_acceleration: config.advanced.hardware_acceleration,
            custom_css: config.advanced.custom_css,
            experimental_features: config.advanced.experimental_features,
            discord_rich_presence: config.advanced.discord_rich_presence,
            discord_application_id: config.advanced.discord_application_id,
        },
    })
}

#[tauri::command]
pub async fn update_launcher_settings(
    config: LauncherConfig,
    settings: State<'_, SettingsState>,
    launcher: State<'_, LauncherState>,
) -> Result<()> {
    let new_settings = crate::core::config::LauncherSettings {
        roblox_path: config.roblox_path.clone().map(std::path::PathBuf::from),
        auto_detect: config.auto_detect,
        launch_args: config.launch_args.clone(),
        kill_existing: config.kill_existing,
        wait_for_exit: config.wait_for_exit,
        custom_client: config.custom_client.clone().map(std::path::PathBuf::from),
        multi_instance: config.multi_instance,
    };

    settings
        .0
        .lock()
        .await
        .update_launcher_settings(new_settings.clone())
        .await?;

    // ค่าที่เพิ่งบันทึกต้องมีผลกับ launcher ที่รันอยู่ทันที ไม่ใช่หลังรีสตาร์ท
    launcher.0.lock().await.update_settings(new_settings).await
}

#[tauri::command]
pub async fn update_updater_settings(config: UpdaterConfig, settings: State<'_, SettingsState>) -> Result<()> {
    let settings = settings.0.lock().await;
    settings.update_updater_settings(crate::core::config::UpdaterSettings {
        enabled: config.enabled,
        check_interval_hours: config.check_interval_hours,
        auto_download: config.auto_download,
        auto_install: config.auto_install,
        channel: config.channel,
        github_repo: config.github_repo,
    }).await
}

#[tauri::command]
pub async fn update_ui_settings(config: UiConfig, settings: State<'_, SettingsState>) -> Result<()> {
    let settings = settings.0.lock().await;
    settings.update_ui_settings(crate::core::config::UiSettings {
        theme: config.theme,
        accent_color: config.accent_color,
        animations_enabled: config.animations_enabled,
        reduced_motion: config.reduced_motion,
        compact_mode: config.compact_mode,
        language: config.language,
        start_minimized: config.start_minimized,
        minimize_to_tray: config.minimize_to_tray,
    }).await
}

#[tauri::command]
pub async fn update_advanced_settings(
    config: AdvancedConfig,
    settings: State<'_, SettingsState>,
    discord: State<'_, crate::modules::DiscordState>,
) -> Result<()> {
    let sm = settings.0.lock().await;
    sm.update_advanced_settings(crate::core::config::AdvancedSettings {
        log_level: config.log_level,
        debug_mode: config.debug_mode,
        telemetry_enabled: config.telemetry_enabled,
        hardware_acceleration: config.hardware_acceleration,
        custom_css: config.custom_css,
        experimental_features: config.experimental_features,
        discord_rich_presence: config.discord_rich_presence,
        discord_application_id: config.discord_application_id,
    }).await?;
    let cfg = sm.get_config().await;
    drop(sm);

    // Reconfigure Discord Rich Presence from the freshly saved settings.
    let mut d = discord.0.lock().await;
    d.configure(cfg.advanced.discord_rich_presence, cfg.advanced.discord_application_id);
    Ok(())
}

#[tauri::command]
pub async fn reset_settings(settings: State<'_, SettingsState>) -> Result<()> {
    let settings = settings.0.lock().await;
    settings.reset_to_defaults().await
}

#[tauri::command]
pub async fn export_settings(settings: State<'_, SettingsState>) -> Result<String> {
    let settings = settings.0.lock().await;
    settings.export_settings().await
}

#[tauri::command]
pub async fn import_settings(json: String, settings: State<'_, SettingsState>) -> Result<()> {
    let settings = settings.0.lock().await;
    settings.import_settings(&json).await
}

#[tauri::command]
pub async fn set_protocol_handler(enabled: bool, handler: State<'_, DeepLinkHandler>) -> Result<()> {
    if enabled {
        handler.register_protocol()
    } else {
        handler.unregister_protocol()
    }
}

#[tauri::command]
pub async fn is_protocol_handler_registered(handler: State<'_, DeepLinkHandler>) -> Result<bool> {
    Ok(handler.is_registered())
}

#[tauri::command]
pub async fn get_fastflags(launcher: State<'_, LauncherState>) -> Result<tweaks::FastFlagsState> {
    let path = launcher.0.lock().await.get_roblox_path().await;
    tweaks::read_fastflags(path.as_deref())
}

#[tauri::command]
pub async fn save_fastflags(
    values: BTreeMap<String, String>,
    launcher: State<'_, LauncherState>,
) -> Result<tweaks::FastFlagsState> {
    let path = launcher.0.lock().await.get_roblox_path().await.ok_or_else(|| {
        AppError::RobloxNotFound("Roblox is not installed, so there is no client to configure".to_string())
    })?;

    tweaks::save_fastflags(&path, &values)?;
    tweaks::read_fastflags(Some(&path))
}

#[tauri::command]
pub async fn set_fps_cap(
    limit: Option<u32>,
    launcher: State<'_, LauncherState>,
) -> Result<tweaks::FastFlagsState> {
    let path = launcher.0.lock().await.get_roblox_path().await.ok_or_else(|| {
        AppError::RobloxNotFound("Roblox is not installed, so there is no client to configure".to_string())
    })?;

    tweaks::set_fps_cap(&path, limit)
}

#[tauri::command]
pub async fn restore_fastflags_backup(
    launcher: State<'_, LauncherState>,
) -> Result<tweaks::FastFlagsState> {
    let path = launcher.0.lock().await.get_roblox_path().await.ok_or_else(|| {
        AppError::RobloxNotFound("Roblox is not installed, so there is no client to configure".to_string())
    })?;

    tweaks::restore_fastflags_backup(&path)
}

#[tauri::command]
pub async fn get_mods(launcher: State<'_, LauncherState>) -> Result<tweaks::ModsState> {
    let path = launcher.0.lock().await.get_roblox_path().await;
    tweaks::list_mods(path.as_deref())
}

#[tauri::command]
pub async fn apply_mods(launcher: State<'_, LauncherState>) -> Result<usize> {
    let path = launcher.0.lock().await.get_roblox_path().await.ok_or_else(|| {
        AppError::RobloxNotFound("Roblox is not installed, so there is no content folder".to_string())
    })?;

    tweaks::install_mods(&path)
}

#[tauri::command]
pub async fn set_multi_instance(
    enabled: bool,
    settings: State<'_, SettingsState>,
    launcher: State<'_, LauncherState>,
) -> Result<()> {
    let current = settings.0.lock().await.get_launcher_settings().await;
    let mut updated = current;
    updated.multi_instance = enabled;

    settings.0.lock().await.update_launcher_settings(updated.clone()).await?;
    launcher.0.lock().await.update_settings(updated).await?;

    if enabled && !tweaks::enable_multi_instance() {
        warn!("Multi-instance guard could not be acquired");
    }

    Ok(())
}

async fn build_diagnostics(
    app: &AppHandle,
    roblox_path: Option<&std::path::Path>,
    config: &crate::core::AppConfig,
    protocol_handler: bool,
) -> Result<serde_json::Value> {
    let flags = tweaks::read_fastflags(roblox_path)?;
    let mods = tweaks::list_mods(roblox_path)?;
    let log_dir = app.path().app_data_dir().ok().map(|dir| dir.join("logs"));

    Ok(serde_json::json!({
        "appVersion": env!("CARGO_PKG_VERSION"),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "robloxPath": roblox_path.map(|path| path.display().to_string()),
        "robloxVersion": roblox_path.and_then(tweaks::version_label),
        "fastflagsPath": flags.path,
        "fastflagCount": flags.values.len(),
        "backupPath": flags.backup_path,
        "lastLaunchFailed": flags.last_launch_failed,
        "modsDir": mods.mods_dir,
        "modCount": mods.files.len(),
        "contentDir": mods.content_dir,
        "multiInstance": config.launcher.multi_instance,
        "multiInstanceActive": tweaks::multi_instance_active(),
        "protocolHandler": protocol_handler,
        "configDir": crate::core::AppConfig::config_dir()
            .ok()
            .map(|path| path.display().to_string()),
        "logDir": log_dir.map(|path| path.display().to_string()),
    }))
}

#[tauri::command]
pub async fn get_diagnostics(
    app: AppHandle,
    launcher: State<'_, LauncherState>,
    settings: State<'_, SettingsState>,
    handler: State<'_, DeepLinkHandler>,
) -> Result<serde_json::Value> {
    let path = launcher.0.lock().await.get_roblox_path().await;
    let config = settings.0.lock().await.get_config().await;

    build_diagnostics(&app, path.as_deref(), &config, handler.is_registered()).await
}

#[tauri::command]
pub async fn export_diagnostics(
    app: AppHandle,
    launcher: State<'_, LauncherState>,
    settings: State<'_, SettingsState>,
    handler: State<'_, DeepLinkHandler>,
) -> Result<String> {
    let path = launcher.0.lock().await.get_roblox_path().await;
    let config = settings.0.lock().await.get_config().await;
    let report = build_diagnostics(&app, path.as_deref(), &config, handler.is_registered()).await?;

    let dir = crate::core::AppConfig::data_dir()?.join("diagnostics");
    std::fs::create_dir_all(&dir)?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let file = dir.join(format!("ruas-diagnostics-{stamp}.json"));
    std::fs::write(&file, serde_json::to_string_pretty(&report)?)?;

    Ok(file.display().to_string())
}

#[tauri::command]
pub async fn open_external(url: String) -> Result<()> {
    open_url(url, None::<&str>)
        .map_err(|e| AppError::Internal(e.to_string()))
}

#[tauri::command]
pub async fn show_in_folder(path: String) -> Result<()> {
    reveal_item_in_dir(std::path::Path::new(&path))
        .map_err(|e| AppError::Internal(e.to_string()))
}

#[tauri::command]
pub async fn get_system_info() -> Result<serde_json::Value> {
    let mut sys = sysinfo::System::new_all();
    sys.refresh_all();

    Ok(serde_json::json!({
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "total_memory": sys.total_memory(),
        "used_memory": sys.used_memory(),
        "available_memory": sys.available_memory(),
        "cpu_count": sys.cpus().len(),
        "cpu_brand": sys.cpus().first().map(|c| c.brand()).unwrap_or("Unknown"),
    }))
}