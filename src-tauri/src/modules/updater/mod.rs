use crate::core::{AppError, Result};
use crate::core::config::{UpdaterSettings, UpdateChannel};
use crate::core::events::{emit_event, UpdaterEvent};
use reqwest::Client;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{Duration, interval};
use tracing::{info, warn, error};
use futures_util::StreamExt;
use tokio::io::AsyncWriteExt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub name: String,
    pub body: String,
    pub draft: bool,
    pub prerelease: bool,
    pub published_at: String,
    pub html_url: String,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub size: u64,
    pub download_count: u32,
    pub browser_download_url: String,
    pub content_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub available: bool,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub release: Option<Release>,
    pub download_url: Option<String>,
    pub changelog: Option<String>,
}

pub struct Updater {
    settings: Arc<Mutex<UpdaterSettings>>,
    client: Client,
    current_version: String,
    github_repo: String,
    check_task: Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
}

impl Updater {
    pub fn new(settings: UpdaterSettings, current_version: String, github_repo: String) -> Self {
        let client = Client::builder()
            .user_agent(format!("RuaS/{}", current_version))
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            settings: Arc::new(Mutex::new(settings)),
            client,
            current_version,
            github_repo,
            check_task: Arc::new(Mutex::new(None)),
        }
    }

    pub async fn start_auto_check(&self) {
        let settings = self.settings.lock().await;
        if !settings.enabled {
            return;
        }
        let interval_hours = settings.check_interval_hours;
        drop(settings);

        let updater = self.clone();
        let handle = tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(interval_hours * 3600));
            interval.tick().await;

            loop {
                if let Err(e) = updater.check_for_updates().await {
                    error!("Auto update check failed: {}", e);
                }
                interval.tick().await;
            }
        });

        *self.check_task.lock().await = Some(handle);
    }

    pub async fn stop_auto_check(&self) {
        if let Some(handle) = self.check_task.lock().await.take() {
            handle.abort();
        }
    }

    pub async fn check_for_updates(&self) -> Result<UpdateInfo> {
        info!("Checking for updates...");

        emit_event(crate::core::events::AppEvent::Updater(UpdaterEvent::CheckStarted))?;

        let settings = self.settings.lock().await;
        let channel = settings.channel.clone();
        let repo = self.github_repo.clone();
        drop(settings);

        let releases = self.fetch_releases(&repo).await?;
        let latest = self.find_latest_release(releases, &channel)?;

        let current = Version::parse(&self.current_version)
            .map_err(|e| AppError::Update(format!("Invalid current version: {}", e)))?;

        let update_info = if let Some(release) = latest {
            let latest_version = Version::parse(&release.tag_name.trim_start_matches('v'))
                .map_err(|e| AppError::Update(format!("Invalid release version: {}", e)))?;

            if latest_version > current {
                let asset = self.find_asset(&release)?;
                let download_url = asset.browser_download_url.clone();

                let info = UpdateInfo {
                    available: true,
                    current_version: self.current_version.clone(),
                    latest_version: Some(release.tag_name.clone()),
                    release: Some(release.clone()),
                    download_url: Some(download_url.clone()),
                    changelog: Some(release.body.clone()),
                };

                emit_event(crate::core::events::AppEvent::Updater(UpdaterEvent::UpdateAvailable {
                    version: release.tag_name.clone(),
                    changelog: release.body.clone(),
                    download_url: download_url.clone(),
                }))?;

                info!("Update available: {}", release.tag_name);
                info
            } else {
                let info = UpdateInfo {
                    available: false,
                    current_version: self.current_version.clone(),
                    latest_version: Some(release.tag_name.clone()),
                    release: None,
                    download_url: None,
                    changelog: None,
                };

                emit_event(crate::core::events::AppEvent::Updater(UpdaterEvent::UpdateNotAvailable {
                    current_version: self.current_version.clone(),
                }))?;

                info!("No update available");
                info
            }
        } else {
            let info = UpdateInfo {
                available: false,
                current_version: self.current_version.clone(),
                latest_version: None,
                release: None,
                download_url: None,
                changelog: None,
            };

            emit_event(crate::core::events::AppEvent::Updater(UpdaterEvent::UpdateNotAvailable {
                current_version: self.current_version.clone(),
            }))?;

            info!("No releases found");
            info
        };

        Ok(update_info)
    }

    async fn fetch_releases(&self, repo: &str) -> Result<Vec<Release>> {
        let url = format!("https://api.github.com/repos/{}/releases", repo);
        let response = self.client.get(&url).send().await?;
        
        if !response.status().is_success() {
            return Err(AppError::Network(format!("GitHub API error: {}", response.status())));
        }

        let releases: Vec<Release> = response.json().await?;
        Ok(releases)
    }

    fn find_latest_release(&self, releases: Vec<Release>, channel: &UpdateChannel) -> Result<Option<Release>> {
        let filtered: Vec<Release> = releases.into_iter()
            .filter(|r| !r.draft)
            .filter(|r| match channel {
                UpdateChannel::Stable => !r.prerelease,
                UpdateChannel::Beta => true,
                UpdateChannel::Nightly => true,
            })
            .collect();

        Ok(filtered.into_iter().max_by_key(|r| r.published_at.clone()))
    }

    fn find_asset(&self, release: &Release) -> Result<ReleaseAsset> {
        let target = if cfg!(target_os = "windows") {
            "windows"
        } else if cfg!(target_os = "macos") {
            "macos"
        } else {
            "linux"
        };

        let arch = if cfg!(target_arch = "x86_64") {
            "x64"
        } else if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "unknown"
        };

        let patterns = [
            format!("{}-{}-{}", target, arch, "msi"),
            format!("{}-{}-{}", target, arch, "exe"),
            format!("{}-{}-{}", target, arch, "dmg"),
            format!("{}-{}-{}", target, arch, "AppImage"),
            format!("{}-{}", target, arch),
        ];

        for pattern in patterns {
            if let Some(asset) = release.assets.iter().find(|a| a.name.contains(&pattern)) {
                return Ok(asset.clone());
            }
        }

        release.assets.first()
            .cloned()
            .ok_or_else(|| AppError::Update("No suitable asset found for this platform".to_string()))
    }

    pub async fn download_update(&self, download_url: &str, dest: &Path) -> Result<PathBuf> {
        info!("Downloading update from: {}", download_url);

        let mut response = self.client.get(download_url).send().await?;
        let total_size = response.content_length().unwrap_or(0);

        let mut file = tokio::fs::File::create(dest).await?;
        let mut downloaded: u64 = 0;
        let mut stream = response.bytes_stream();

        while let Some(chunk_result) = stream.next().await {
            let chunk = chunk_result?;
            AsyncWriteExt::write_all(&mut file, &chunk).await?;
            downloaded += chunk.len() as u64;

            let progress = if total_size > 0 {
                downloaded as f32 / total_size as f32
            } else {
                0.0
            };

            emit_event(crate::core::events::AppEvent::Updater(UpdaterEvent::DownloadProgress {
                progress,
                downloaded,
                total: total_size,
            }))?;
        }

        AsyncWriteExt::flush(&mut file).await?;
        drop(file);

        emit_event(crate::core::events::AppEvent::Updater(UpdaterEvent::DownloadComplete {
            path: dest.display().to_string(),
        }))?;

        info!("Update downloaded to: {:?}", dest);
        Ok(dest.to_path_buf())
    }

    pub async fn install_update(&self, update_path: &Path) -> Result<()> {
        info!("Installing update from: {:?}", update_path);

        emit_event(crate::core::events::AppEvent::Updater(UpdaterEvent::InstallStarted))?;

        #[cfg(target_os = "windows")]
        {
            use std::process::Command;
            let output = Command::new("msiexec")
                .args(["/i", update_path.to_str().unwrap(), "/quiet", "/norestart"])
                .output()
                .map_err(|e| AppError::Update(format!("Failed to run installer: {}", e)))?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(AppError::Update(format!("Installer failed: {}", stderr)));
            }
        }

        #[cfg(target_os = "macos")]
        {
            use std::process::Command;
            let output = Command::new("hdiutil")
                .args(["attach", update_path.to_str().unwrap()])
                .output()
                .map_err(|e| AppError::Update(format!("Failed to mount DMG: {}", e)))?;

            if !output.status.success() {
                return Err(AppError::Update("Failed to mount DMG".to_string()));
            }
        }

        #[cfg(target_os = "linux")]
        {
            use std::process::Command;
            let output = Command::new("chmod")
                .args(["+x", update_path.to_str().unwrap()])
                .output()
                .map_err(|e| AppError::Update(format!("Failed to make executable: {}", e)))?;

            if !output.status.success() {
                return Err(AppError::Update("Failed to make AppImage executable".to_string()));
            }
        }

        emit_event(crate::core::events::AppEvent::Updater(UpdaterEvent::InstallComplete))?;
        info!("Update installed successfully");
        Ok(())
    }

    pub async fn update_settings(&self, settings: UpdaterSettings) -> Result<()> {
        let was_enabled = self.settings.lock().await.enabled;
        *self.settings.lock().await = settings.clone();

        if settings.enabled && !was_enabled {
            self.start_auto_check().await;
        } else if !settings.enabled && was_enabled {
            self.stop_auto_check().await;
        }

        Ok(())
    }

    pub async fn get_settings(&self) -> UpdaterSettings {
        self.settings.lock().await.clone()
    }
}

impl Clone for Updater {
    fn clone(&self) -> Self {
        Self {
            settings: self.settings.clone(),
            client: self.client.clone(),
            current_version: self.current_version.clone(),
            github_repo: self.github_repo.clone(),
            check_task: self.check_task.clone(),
        }
    }
}