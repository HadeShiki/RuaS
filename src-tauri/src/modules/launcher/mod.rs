use crate::core::{AppError, Result};
use crate::core::config::LauncherSettings;

mod detector;
mod protocol;
mod process;
pub mod args;

pub use protocol::{is_protocol_registered, register_protocol, unregister_protocol};

use crate::modules::launcher::{
    detector::RobloxDetector,
    protocol::LaunchParams,
    process::ProcessManager,
    args::{LaunchConfig, validate_launch_config},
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

        let (auto_detect, configured_path) = {
            let settings = self.settings.lock().await;
            (settings.auto_detect, settings.roblox_path.clone())
        };

        if auto_detect {
            self.detect_roblox().await?;
        } else if let Some(path) = configured_path {
            *self.roblox_path.lock().await = Some(path);
        }

        // flags/mods ต้องถูก re-apply ตั้งแต่เปิดแอป ไม่ใช่รอจนกดเล่น
        self.prepare_client().await;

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
        self.hand_off(config).await
    }

    /// ส่งต่อลิงก์ให้ OS/Roblox — Roblox เติม auth ticket จาก session ของผู้ใช้เอง
    /// จึงไม่ต้องเก็บคุกกี้ใด ๆ ในเครื่อง
    async fn hand_off(&self, config: LaunchConfig) -> Result<LaunchResult> {
        let uri = config.handoff_uri();
        info!("Handing off launch to Roblox: {}", uri);

        let kill_existing = self.settings.lock().await.kill_existing;
        if kill_existing {
            self.process_manager.kill_all().await.ok();
        }

        self.prepare_client().await;

        // เก็บ client ที่มีอยู่ก่อน handoff เพื่อรู้ว่า OS เปิด process ใหม่หรือไม่
        let before = crate::modules::launcher::process::find_roblox_processes();

        if tauri_plugin_opener::open_url(&uri, None::<&str>).is_err() {
            let fallback = format!(
                "https://www.roblox.com/games/start?placeId={}",
                config.place_id
            );
            warn!(
                "roblox:// handoff failed for {}, falling back to {}",
                uri, fallback
            );
            tauri_plugin_opener::open_url(&fallback, None::<&str>).map_err(|e| {
                AppError::Process(format!("Could not open Roblox. Is it installed? {}", e))
            })?;
        }

        self.watch_for_client(config.place_id, before).await;

        Ok(LaunchResult {
            success: true,
            pid: None,
            place_id: config.place_id,
            error: None,
        })
    }

    /// ส่งต่อ URI ที่มี auth ticket อยู่แล้วไปให้ RobloxPlayerBeta ตรง ๆ
    /// (URI เดียวกับที่ Bloxstrap ส่งเป็น argument แรก)
    async fn forward_uri(&self, uri: &str) -> Result<LaunchResult> {
        info!("Forwarding Roblox launch URI to the player");

        let cached_path = self.roblox_path.lock().await.clone();
        let roblox_path = match cached_path {
            Some(path) => path,
            None => self.detect_roblox().await.map_err(|_| {
                AppError::RobloxNotFound(
                    "Roblox is not installed. Install the Roblox player to handle links."
                        .to_string(),
                )
            })?,
        };

        let (kill_existing, launch_args, wait_for_exit) = {
            let settings = self.settings.lock().await;
            (
                settings.kill_existing,
                settings.launch_args.clone(),
                settings.wait_for_exit,
            )
        };

        let mut args = vec![uri.to_string()];
        args.extend(launch_args);

        if kill_existing {
            self.process_manager.kill_all().await.ok();
        }

        self.prepare_client().await;

        let working_directory = roblox_path.parent().map(|p| p.to_path_buf());

                    match self
            .process_manager
            .launch(&roblox_path, &args, working_directory.as_deref(), None)
            .await
        {
            Ok(pid) => {
                info!("Roblox player started with PID: {}", pid);

                crate::core::events::emit_event(crate::core::events::AppEvent::Launcher(
                    crate::core::events::LauncherEvent::GameLaunched {
                        pid,
                        place_id: 0,
                    },
                ))?;

                // Discord Rich Presence
                if let Some(d) = crate::modules::discord::global() {
                    let d = d.clone();
                    tauri::async_runtime::spawn(async move {
                        d.lock().await.set_playing(None);
                    });
                }

                crate::modules::tweaks::mark_launch(true);
                Self::watch_pid(pid, wait_for_exit);

                Ok(LaunchResult {
                    success: true,
                    pid: Some(pid),
                    place_id: 0,
                    error: None,
                })
            }
            Err(e) => {
                let error_msg = e.to_string();
                warn!("Forwarding launch URI failed: {}", error_msg);

                crate::core::events::emit_event(crate::core::events::AppEvent::Launcher(
                    crate::core::events::LauncherEvent::GameLaunchFailed {
                        place_id: 0,
                        error: error_msg.clone(),
                    },
                ))?;

                Ok(LaunchResult {
                    success: false,
                    pid: None,
                    place_id: 0,
                    error: Some(error_msg),
                })
            }
        }
    }

    pub async fn launch_from_url(&self, url: &str) -> Result<LaunchResult> {
        let params = LaunchParams::from_url(url)?;

        if params.has_ticket {
            return self.forward_uri(&params.raw).await;
        }

        let config = LaunchConfig::from_params(params);
        self.hand_off(config).await
    }

    /// ตั้งค่า client ก่อนเปิดเกม: multi-instance guard, re-apply flags หลังอัปเดต,
    /// และคัดลอก mods ลง content/
    async fn prepare_client(&self) {
        let multi_instance = self.settings.lock().await.multi_instance;

        if multi_instance && !crate::modules::tweaks::enable_multi_instance() {
            warn!("Multi-instance is enabled but another Roblox client already holds the lock");
        }

        let path = self.roblox_path.lock().await.clone();
        if let Some(path) = path {
            match crate::modules::tweaks::sync_after_update(&path) {
                Ok(true) => info!("Re-applied fast flags to the new Roblox version"),
                Ok(false) => {}
                Err(e) => warn!("Could not re-apply fast flags: {}", e),
            }

            match crate::modules::tweaks::install_mods(&path) {
                Ok(0) => {}
                Ok(count) => info!("Applied {} mod file(s) to Roblox", count),
                Err(e) => warn!("Could not apply mods: {}", e),
            }
        }
    }

    /// handoff ไม่ได้ให้ pid กลับมา — เฝ้าดู process ใหม่เพื่อยืนยันว่าเกมขึ้นจริง
    async fn watch_for_client(&self, place_id: u64, before: Vec<u32>) {
        use crate::core::events::{emit_event, AppEvent, LauncherEvent};
        use crate::modules::launcher::process::{find_roblox_processes, ExitProbe};

        let wait_for_exit = self.settings.lock().await.wait_for_exit;

        tokio::spawn(async move {
            let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
            let mut started = None;

            while tokio::time::Instant::now() < deadline {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;

                if let Some(pid) = find_roblox_processes()
                    .into_iter()
                    .find(|pid| !before.contains(pid))
                {
                    started = Some(pid);
                    break;
                }
            }

            match started {
                Some(pid) => {
                    let probe = ExitProbe::open(pid);

                    let _ = emit_event(AppEvent::Launcher(LauncherEvent::GameLaunched {
                        pid,
                        place_id,
                    }));

                    // Discord Rich Presence: update on launch
                    if let Some(d) = crate::modules::discord::global() {
                        let d = d.clone();
                        let pid_place = place_id;
                        tauri::async_runtime::spawn(async move {
                            d.lock().await.set_playing(Some(pid_place));
                        });
                    }

                    crate::modules::tweaks::mark_launch(true);

                    if wait_for_exit {
                        while find_roblox_processes().contains(&pid) {
                            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                        }

                        let exit_code = probe.and_then(|probe| probe.exit_code());
                        let _ = emit_event(AppEvent::Launcher(LauncherEvent::GameClosed {
                            pid,
                            exit_code,
                        }));

                        // Clear presence if no Roblox clients remain
                        if find_roblox_processes().is_empty() {
                            if let Some(d) = crate::modules::discord::global() {
                                let d = d.clone();
                                tauri::async_runtime::spawn(async move {
                                    d.lock().await.clear();
                                });
                            }
                        }
                    }
                }
                None if before.is_empty() => {
                    crate::modules::tweaks::mark_launch(false);
                    let _ = emit_event(AppEvent::Launcher(LauncherEvent::GameLaunchFailed {
                        place_id,
                        error: "Roblox did not start within 30 seconds".to_string(),
                    }));
                }
                // มี client อยู่ก่อนแล้ว — Roblox อาจส่ง launch ไปตัวเดิม จึงไม่ถือว่าล้มเหลว
                None => {}
            }
        });
    }

    /// process ที่เราสร้างเอง: รอจนปิดแล้วรายงาน exit code
    fn watch_pid(pid: u32, wait_for_exit: bool) {
        if !wait_for_exit {
            return;
        }

        use crate::core::events::{emit_event, AppEvent, LauncherEvent};
        use crate::modules::launcher::process::{find_roblox_processes, ExitProbe};

        let probe = ExitProbe::open(pid);

        tokio::spawn(async move {
            while find_roblox_processes().contains(&pid) {
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            }

            let exit_code = probe.and_then(|probe| probe.exit_code());
            let _ = emit_event(AppEvent::Launcher(LauncherEvent::GameClosed { pid, exit_code }));

            if find_roblox_processes().is_empty() {
                if let Some(d) = crate::modules::discord::global() {
                    let d = d.clone();
                    tauri::async_runtime::spawn(async move {
                        d.lock().await.clear();
                    });
                }
            }
        });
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