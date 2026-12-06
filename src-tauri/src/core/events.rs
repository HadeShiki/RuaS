use crate::core::error::Result;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};
use tokio::sync::broadcast;
use once_cell::sync::Lazy;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", content = "payload")]
pub enum AppEvent {
    Launcher(LauncherEvent),
    Updater(UpdaterEvent),
    Settings(SettingsEvent),
    System(SystemEvent),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum LauncherEvent {
    GameLaunchRequested { place_id: u64, job_id: Option<String> },
    GameLaunched { pid: u32, place_id: u64 },
    GameLaunchFailed { place_id: u64, error: String },
    GameClosed { pid: u32, exit_code: Option<i32> },
    RobloxDetected { path: String },
    RobloxNotFound,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum UpdaterEvent {
    CheckStarted,
    UpdateAvailable { version: String, changelog: String, download_url: String },
    UpdateNotAvailable { current_version: String },
    DownloadProgress { progress: f32, downloaded: u64, total: u64 },
    DownloadComplete { path: String },
    DownloadFailed { error: String },
    InstallStarted,
    InstallComplete,
    InstallFailed { error: String },
    CheckFailed { error: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum SettingsEvent {
    Changed { key: String, value: serde_json::Value },
    Reset,
    Migrated { from_version: String, to_version: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum SystemEvent {
    Startup,
    Shutdown,
    WindowFocusChanged { focused: bool },
    ThemeChanged { theme: String },
    LanguageChanged { language: String },
}

pub struct EventBus {
    tx: broadcast::Sender<AppEvent>,
    app_handle: Option<AppHandle>,
}

impl EventBus {
    pub fn new() -> Self {
        let (tx, _rx) = broadcast::channel(100);
        Self { tx, app_handle: None }
    }

    pub fn set_app_handle(&mut self, app_handle: AppHandle) {
        self.app_handle = Some(app_handle);
    }

    pub fn emit(&self, event: AppEvent) -> Result<()> {
        let _ = self.tx.send(event.clone());
        if let Some(handle) = &self.app_handle {
            handle.emit("ruas://event", &event)?;
        }
        Ok(())
    }

    pub fn subscribe(&self) -> broadcast::Receiver<AppEvent> {
        self.tx.subscribe()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

pub static EVENT_BUS: Lazy<Arc<Mutex<EventBus>>> = Lazy::new(|| Arc::new(Mutex::new(EventBus::new())));

pub fn emit_event(event: AppEvent) -> Result<()> {
    EVENT_BUS.lock().unwrap().emit(event)
}

pub fn subscribe_events() -> broadcast::Receiver<AppEvent> {
    EVENT_BUS.lock().unwrap().subscribe()
}

pub fn init_event_bus(app_handle: AppHandle) {
    EVENT_BUS.lock().unwrap().set_app_handle(app_handle);
}