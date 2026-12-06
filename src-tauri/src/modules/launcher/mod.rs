use crate::core::{AppError, Result};
use crate::core::config::LauncherSettings;

mod detector;
mod protocol;
mod process;
pub mod args;

pub use protocol::{register_protocol, unregister_protocol};

use crate::modules::launcher::{
    detector::RobloxDetector,
    protocol::LaunchParams,
    process::ProcessManager,
    args::{LaunchConfig, LaunchContext, validate_launch_config},
};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, warn};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LaunchResult {
    pub success: bool,
    pub pid: Option<u32>,
    pub place_id: u64,
    pub error: Option<String>,
}

pub struct Launcher {
    settings: Arc<Mutex<LauncherSettings>>,
    detector: RobloxDetector,
    process_manager: Arc<ProcessManager>,
    roblox_path: Arc<Mutex<Option<PathBuf>>>,
}

impl Launcher {
    pub fn new(settings: LauncherSettings) -> Self {
        Self {
            settings: Arc::new(Mutex::new(settings)),
            detector: RobloxDetector,
            process_manager: Arc::new(ProcessManager::new()),
            roblox_path: Arc::new(Mutex::new(None)),
        }
    }

    pub async fn initialize(&self) -> Result<()> {
        info!("Initializing launcher...");

        let settings = self.settings.lock().await;
        if settings.auto_detect {
            drop(settings);
            self.detect_roblox().await?;
        } else if let Some(path) = &settings.roblox_path {
            *self.roblox_path.lock().await = Some(path.clone());
        }

        info!("Launcher initialized");
        Ok(())
    }

    pub async fn detect_roblox(&self) -> Result<PathBuf> {
        info!("Detecting Roblox installation...");

        match RobloxDetector::find_roblox() {
            Ok(path) => {
                info!("Found Roblox at: {:?}", path);
                *self.roblox_path.lock().await = Some(path.clone());

                let mut settings = self.settings.lock().await;
                settings.roblox_path = Some(path.clone());
                drop(settings);

                crate::core::events::emit_event(crate::core::events::AppEvent::Launcher(
                    crate::core::events::LauncherEvent::RobloxDetected {
                        path: path.display().to_string(),
                    },
                ))?;

                Ok(path)
            }
            Err(e) => {
                warn!("Roblox not found: {}", e);

                crate::core::events::emit_event(crate::core::events::AppEvent::Launcher(
                    crate::core::events::LauncherEvent::RobloxNotFound,
                ))?;

                Err(e)
            }
        }
    }

    pub async fn get_roblox_path(&self) -> Option<PathBuf> {
        self.roblox_path.lock().await.clone()
    }

    pub async fn set_roblox_path(&self, path: PathBuf) -> Result<()> {
        if !path.exists() {
            return Err(AppError::RobloxNotFound("Specified path does not exist".to_string()));
        }

        *self.roblox_path.lock().await = Some(path.clone());

        let mut settings = self.settings.lock().await;
        settings.roblox_path = Some(path.clone());
        settings.auto_detect = false;
        drop(settings);

        Ok(())
    }

    pub async fn launch_game(&self, config: LaunchConfig) -> Result<LaunchResult> {
        info!("Launching game: place_id={}", config.place_id);

        validate_launch_config(&config)?;

        let roblox_path = {
            let path = self.roblox_path.lock().await;
            path.clone()
        };

        let roblox_path = roblox_path.ok_or_else(|| {
            AppError::RobloxNotFound("Roblox path not set. Run detect_roblox() first.".to_string())
        })?;

        let context = LaunchContext::new(roblox_path, config.clone());
        let args = context.args();

        let settings = self.settings.lock().await;
        let kill_existing = settings.kill_existing;
        drop(settings);

        if kill_existing {
            self.process_manager.kill_all().await.ok();
        }

        match self.process_manager.launch(
            &context.roblox_path,
            &args,
            context.working_directory.as_deref(),
            Some(config.place_id),
        ).await {
            Ok(pid) => {
                info!("Game launched successfully with PID: {}", pid);

                crate::core::events::emit_event(crate::core::events::AppEvent::Launcher(
                    crate::core::events::LauncherEvent::GameLaunched {
                        pid,
                        place_id: config.place_id,
                    },
                ))?;

                Ok(LaunchResult {
                    success: true,
                    pid: Some(pid),
                    place_id: config.place_id,
                    error: None,
                })
            }
            Err(e) => {
                let error_msg = e.to_string();
                warn!("Game launch failed: {}", error_msg);

                crate::core::events::emit_event(crate::core::events::AppEvent::Launcher(
                    crate::core::events::LauncherEvent::GameLaunchFailed {
                        place_id: config.place_id,
                        error: error_msg.clone(),
                    },
                ))?;

                Ok(LaunchResult {
                    success: false,
                    pid: None,
                    place_id: config.place_id,
                    error: Some(error_msg),
                })
            }
        }
    }

    pub async fn launch_from_url(&self, url: &str) -> Result<LaunchResult> {
        let params = LaunchParams::from_url(url)?;
        let config = LaunchConfig::from_params(params);
        self.launch_game(config).await
    }

    pub async fn get_active_processes(&self) -> Vec<crate::modules::launcher::process::RobloxProcess> {
        self.process_manager.get_active_processes().await
    }

    pub async fn kill_process(&self, pid: u32) -> Result<bool> {
        self.process_manager.kill_process(pid).await
    }

    pub async fn kill_all_processes(&self) -> Result<usize> {
        self.process_manager.kill_all().await
    }

    pub async fn update_settings(&self, settings: LauncherSettings) -> Result<()> {
        *self.settings.lock().await = settings;
        Ok(())
    }

    pub async fn get_settings(&self) -> LauncherSettings {
        self.settings.lock().await.clone()
    }
}

impl Default for Launcher {
    fn default() -> Self {
        Self::new(LauncherSettings::default())
    }
}