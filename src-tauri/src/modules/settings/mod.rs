use crate::core::{AppError, Result};
use crate::core::config::{AppConfig, UiSettings, LauncherSettings, UpdaterSettings, AdvancedSettings, Theme, UpdateChannel, LogLevel};
use crate::core::events::{emit_event, SettingsEvent};
use tauri::{AppHandle, Emitter};
use tauri_plugin_store::StoreExt;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, warn};

const SETTINGS_STORE: &str = "settings.json";

pub struct SettingsManager {
    app_handle: AppHandle,
    config: Arc<Mutex<AppConfig>>,
}

impl SettingsManager {
    pub fn new(app_handle: AppHandle) -> Self {
        Self {
            app_handle,
            config: Arc::new(Mutex::new(AppConfig::default())),
        }
    }

    pub async fn initialize(&self) -> Result<()> {
        info!("Initializing settings manager...");

        let stored = self.load_from_store().await?;
        if let Some(config) = stored {
            *self.config.lock().await = config;
        } else {
            self.save_to_store().await?;
        }

        self.apply_settings().await?;
        info!("Settings initialized");
        Ok(())
    }

    async fn load_from_store(&self) -> Result<Option<AppConfig>> {
        let store = self.app_handle.store(SETTINGS_STORE)?;
        let value = store.get("config");

        if let Some(val) = value {
            let config: AppConfig = serde_json::from_value(val.clone())?;
            Ok(Some(config))
        } else {
            Ok(None)
        }
    }

    async fn save_to_store(&self) -> Result<()> {
        let config = self.config.lock().await.clone();
        let store = self.app_handle.store(SETTINGS_STORE)?;
        store.set("config", serde_json::to_value(&config)?);
        store.save()?;
        Ok(())
    }

    async fn apply_settings(&self) -> Result<()> {
        let config = self.config.lock().await;

        if config.ui.theme != Theme::System {
            self.set_theme(&config.ui.theme).await?;
        }

        if config.advanced.hardware_acceleration {
            // Handled by Tauri/WebView
        }

        Ok(())
    }

    async fn set_theme(&self, theme: &Theme) -> Result<()> {
        let theme_str = match theme {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::System => "system",
        };

        self.app_handle.emit("ruas://theme-change", theme_str)?;
        Ok(())
    }

    pub async fn get_config(&self) -> AppConfig {
        self.config.lock().await.clone()
    }

    pub async fn update_config<F>(&self, f: F) -> Result<()>
    where
        F: FnOnce(&mut AppConfig),
    {
        let mut config = self.config.lock().await;
        let old_config = config.clone();
        f(&mut config);
        drop(config);

        self.save_to_store().await?;
        self.apply_settings().await?;

        let new_config = self.config.lock().await.clone();
        self.emit_changes(&old_config, &new_config).await;

        Ok(())
    }

    async fn emit_changes(&self, old: &AppConfig, new: &AppConfig) {
        let old_json = serde_json::to_value(old).unwrap();
        let new_json = serde_json::to_value(new).unwrap();

        if let (serde_json::Value::Object(old_map), serde_json::Value::Object(new_map)) = (old_json, new_json) {
            for (key, new_val) in new_map {
                let old_val = old_map.get(&key);
                if old_val != Some(&new_val) {
                    let _ = emit_event(crate::core::events::AppEvent::Settings(SettingsEvent::Changed {
                        key,
                        value: new_val,
                    }));
                }
            }
        }
    }

    pub async fn reset_to_defaults(&self) -> Result<()> {
        *self.config.lock().await = AppConfig::default();
        self.save_to_store().await?;
        self.apply_settings().await?;
        emit_event(crate::core::events::AppEvent::Settings(SettingsEvent::Reset))?;
        Ok(())
    }

    pub async fn export_settings(&self) -> Result<String> {
        let config = self.config.lock().await.clone();
        Ok(serde_json::to_string_pretty(&config)?)
    }

    pub async fn import_settings(&self, json: &str) -> Result<()> {
        let config: AppConfig = serde_json::from_str(json)?;
        *self.config.lock().await = config;
        self.save_to_store().await?;
        self.apply_settings().await?;
        Ok(())
    }

    pub async fn get_ui_settings(&self) -> UiSettings {
        self.config.lock().await.ui.clone()
    }

    pub async fn update_ui_settings(&self, settings: UiSettings) -> Result<()> {
        self.update_config(|c| c.ui = settings).await
    }

    pub async fn get_launcher_settings(&self) -> LauncherSettings {
        self.config.lock().await.launcher.clone()
    }

    pub async fn update_launcher_settings(&self, settings: LauncherSettings) -> Result<()> {
        self.update_config(|c| c.launcher = settings).await
    }

    pub async fn get_updater_settings(&self) -> UpdaterSettings {
        self.config.lock().await.updater.clone()
    }

    pub async fn update_updater_settings(&self, settings: UpdaterSettings) -> Result<()> {
        self.update_config(|c| c.updater = settings).await
    }

    pub async fn get_advanced_settings(&self) -> AdvancedSettings {
        self.config.lock().await.advanced.clone()
    }

    pub async fn update_advanced_settings(&self, settings: AdvancedSettings) -> Result<()> {
        self.update_config(|c| c.advanced = settings).await
    }

    pub async fn set_theme_mode(&self, theme: Theme) -> Result<()> {
        self.update_config(|c| c.ui.theme = theme).await
    }

    pub async fn set_accent_color(&self, color: String) -> Result<()> {
        self.update_config(|c| c.ui.accent_color = color).await
    }

    pub async fn set_language(&self, language: String) -> Result<()> {
        self.update_config(|c| c.ui.language = language).await
    }

    pub async fn toggle_animations(&self, enabled: bool) -> Result<()> {
        self.update_config(|c| c.ui.animations_enabled = enabled).await
    }

    pub async fn toggle_reduced_motion(&self, enabled: bool) -> Result<()> {
        self.update_config(|c| c.ui.reduced_motion = enabled).await
    }

    pub async fn set_log_level(&self, level: LogLevel) -> Result<()> {
        self.update_config(|c| c.advanced.log_level = level).await
    }

    pub async fn migrate_settings(&self, from_version: &str, to_version: &str) -> Result<()> {
        info!("Migrating settings from {} to {}", from_version, to_version);
        emit_event(crate::core::events::AppEvent::Settings(SettingsEvent::Migrated {
            from_version: from_version.to_string(),
            to_version: to_version.to_string(),
        }))?;
        Ok(())
    }
}