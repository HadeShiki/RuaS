pub mod core;
pub mod modules;
pub mod commands;
pub mod ipc;

use crate::core::{AppConfig, Result};
use crate::modules::{Launcher, Updater, SettingsManager, init_logging, DeepLinkHandler};
use crate::commands::{
    LauncherState, UpdaterState, SettingsState,
    get_app_info, detect_roblox, get_roblox_path, set_roblox_path,
    launch_game, launch_from_url, get_active_processes, kill_process, kill_all_processes,
    check_updates, download_update, install_update,
    get_settings, update_launcher_settings, update_updater_settings,
    update_ui_settings, update_advanced_settings, reset_settings,
    export_settings, import_settings, open_external, show_in_folder, get_system_info,
};
use tauri::{Manager, State};
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::info;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_log::Builder::new()
            .level(log::LevelFilter::Info)
            .build())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_window_state::Builder::new().build())
        .setup(|app| {
            let app_handle = app.handle().clone();

            init_logging(&app_handle, AppConfig::default().advanced.log_level)?;

            let config = AppConfig::default();

            let launcher = Arc::new(Mutex::new(Launcher::new(config.launcher.clone())));
            let updater = Arc::new(Mutex::new(Updater::new(
                config.updater.clone(),
                config.app.version.clone(),
                config.app.github_repo.clone(),
            )));
            let settings_manager = Arc::new(Mutex::new(SettingsManager::new(app_handle.clone())));

            let launcher_clone = launcher.clone();
            let updater_clone = updater.clone();
            let settings_clone = settings_manager.clone();

            tauri::async_runtime::spawn(async move {
                if let Err(e) = launcher_clone.lock().await.initialize().await {
                    tracing::error!("Launcher init failed: {}", e);
                }
                if let Err(e) = settings_clone.lock().await.initialize().await {
                    tracing::error!("Settings init failed: {}", e);
                }
                updater_clone.lock().await.start_auto_check().await;
            });

            let mut deep_link_handler = DeepLinkHandler::new(launcher.clone());
            deep_link_handler.set_app_handle(app_handle.clone());

            app.manage(LauncherState(launcher));
            app.manage(UpdaterState(updater));
            app.manage(SettingsState(settings_manager));
            app.manage(deep_link_handler);

            let main_window = app.get_webview_window("main").unwrap();
            main_window.set_title("RuaS").ok();

            info!("RuaS initialized");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            detect_roblox,
            get_roblox_path,
            set_roblox_path,
            launch_game,
            launch_from_url,
            get_active_processes,
            kill_process,
            kill_all_processes,
            check_updates,
            download_update,
            install_update,
            get_settings,
            update_launcher_settings,
            update_updater_settings,
            update_ui_settings,
            update_advanced_settings,
            reset_settings,
            export_settings,
            import_settings,
            open_external,
            show_in_folder,
            get_system_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}