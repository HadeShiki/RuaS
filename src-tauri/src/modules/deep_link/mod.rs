use crate::core::{AppError, Result};
use crate::core::events::{emit_event, LauncherEvent};
use crate::modules::launcher::Launcher;
use std::sync::Arc;
use tokio::sync::Mutex;
use tauri::{AppHandle, Manager};
use tracing::{info, warn};

pub struct DeepLinkHandler {
    launcher: Arc<Mutex<Launcher>>,
    app_handle: Option<AppHandle>,
}

impl DeepLinkHandler {
    pub fn new(launcher: Arc<Mutex<Launcher>>) -> Self {
        Self {
            launcher,
            app_handle: None,
        }
    }

    pub fn set_app_handle(&mut self, app_handle: AppHandle) {
        self.app_handle = Some(app_handle);
    }

    pub async fn handle_deep_link(&self, url: String) -> Result<()> {
        info!("Handling deep link: {}", url);

        let launcher = self.launcher.lock().await;
        match launcher.launch_from_url(&url).await {
            Ok(result) => {
                if result.success {
                    info!("Deep link launch successful: PID {:?}", result.pid);
                } else {
                    warn!("Deep link launch failed: {:?}", result.error);
                }
            }
            Err(e) => {
                warn!("Deep link error: {}", e);
                emit_event(crate::core::events::AppEvent::Launcher(LauncherEvent::GameLaunchFailed {
                    place_id: 0,
                    error: e.to_string(),
                }))?;
            }
        }

        Ok(())
    }

    pub fn register_protocol(&self) -> Result<()> {
        crate::modules::launcher::register_protocol("roblox-player")?;
        crate::modules::launcher::register_protocol("roblox")?;
        info!("Protocol handlers registered");
        Ok(())
    }

    pub fn unregister_protocol(&self) -> Result<()> {
        crate::modules::launcher::unregister_protocol("roblox-player")?;
        crate::modules::launcher::unregister_protocol("roblox")?;
        info!("Protocol handlers unregistered");
        Ok(())
    }
}

pub fn setup_deep_link(app_handle: &AppHandle, launcher: Arc<Mutex<Launcher>>) -> Result<()> {
    let mut handler = DeepLinkHandler::new(launcher);
    handler.set_app_handle(app_handle.clone());
    handler.register_protocol()?;

    app_handle.manage(handler);

    Ok(())
}