pub mod core;
pub mod modules;
pub mod commands;
pub mod ipc;

use crate::core::{AppConfig, Result};
use crate::modules::{Launcher, Updater, SettingsManager, init_logging, DeepLinkHandler, init_global};
use crate::commands::{
    LauncherState, UpdaterState, SettingsState,
    get_app_info, detect_roblox, get_roblox_path, set_roblox_path,
    launch_game, launch_from_url, get_active_processes, kill_process, kill_all_processes,
    check_updates, download_update, install_update,
    get_settings, update_launcher_settings, update_updater_settings,
    update_ui_settings, update_advanced_settings, reset_settings,
    export_settings, import_settings, open_external, show_in_folder, set_protocol_handler,
    is_protocol_handler_registered, get_system_info,
    get_fastflags, save_fastflags, set_fps_cap, restore_fastflags_backup, get_mods, apply_mods,
    set_multi_instance, get_diagnostics, export_diagnostics,
};
use tauri::{Manager, State};
use tauri_plugin_deep_link::DeepLinkExt;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::info;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::new().build())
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

            // โหลด settings ที่ผู้ใช้บันทึกไว้ก่อนสร้าง Launcher ไม่งั้นค่าที่ตั้งไว้จะไม่มีผล
            let settings_manager = Arc::new(Mutex::new(SettingsManager::new(app_handle.clone())));
            let config = tauri::async_runtime::block_on(async {
                let settings = settings_manager.lock().await;
                if let Err(e) = settings.initialize().await {
                    tracing::error!("Settings init failed: {}", e);
                }
                settings.get_config().await
            });

            // multi-instance ต้องจับ singleton guard ก่อน client ตัวแรกจะเริ่ม
            if config.launcher.multi_instance {
                crate::modules::tweaks::enable_multi_instance();
            }

            let launcher = Arc::new(Mutex::new(Launcher::new(config.launcher.clone())));
            let updater = Arc::new(Mutex::new(Updater::new(
                config.updater.clone(),
                config.app.version.clone(),
                config.app.github_repo.clone(),
            )));

            let launcher_clone = launcher.clone();
            let updater_clone = updater.clone();

            tauri::async_runtime::spawn(async move {
                if let Err(e) = launcher_clone.lock().await.initialize().await {
                    tracing::error!("Launcher init failed: {}", e);
                }
                updater_clone.lock().await.start_auto_check().await;
            });

            app.manage(LauncherState(launcher.clone()));
            app.manage(UpdaterState(updater));
            app.manage(SettingsState(settings_manager.clone()));
            app.manage(DeepLinkHandler::new(launcher));

            // Discord Rich Presence (Bloxstrap-style), gated by settings.
            let discord = init_global();
            {
                let cfg = config.clone();
                let d = discord.clone();
                tauri::async_runtime::spawn(async move {
                    let mut guard = d.lock().await;
                    guard.configure(cfg.advanced.discord_rich_presence, cfg.advanced.discord_application_id);
                });
            }
            app.manage(discord.clone());

            // ลิงก์ roblox-player:// ที่ OS ส่งเข้ามาขณะแอปรันอยู่
            let link_handle = app_handle.clone();
            app.deep_link().on_open_url(move |event| {
                for url in event.urls() {
                    let handle = link_handle.clone();
                    let url = url.to_string();
                    tauri::async_runtime::spawn(async move {
                        if let Some(handler) = handle.try_state::<DeepLinkHandler>() {
                            if let Err(e) = handler.handle_deep_link(url).await {
                                tracing::warn!("Deep link failed: {}", e);
                            }
                        }
                    });
                }
            });

            // ลิงก์ที่แนบมากับ argv ตอน OS เปิดแอปขึ้นมาจากเบราว์เซอร์
            if let Some(url) = std::env::args()
                .find(|arg| arg.starts_with("roblox-player:") || arg.starts_with("roblox://"))
            {
                let handle = app_handle.clone();
                tauri::async_runtime::spawn(async move {
                    if let Some(handler) = handle.try_state::<DeepLinkHandler>() {
                        let _ = handler.handle_deep_link(url).await;
                    }
                });
            }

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
            set_protocol_handler,
            is_protocol_handler_registered,
            get_fastflags,
            save_fastflags,
            set_fps_cap,
            restore_fastflags_backup,
            get_mods,
            apply_mods,
            set_multi_instance,
            get_diagnostics,
            export_diagnostics,
            get_system_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}