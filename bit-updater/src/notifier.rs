//! Update Notifier

use anyhow::Result;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::debug;

use crate::github::Release;

/// Update notifier for UI integration
pub struct UpdateNotifier {
    event_tx: broadcast::Sender<UpdateEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateEvent {
    pub event_type: UpdateEventType,
    pub release: Option<Release>,
    pub progress: Option<DownloadProgress>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateEventType {
    CheckStarted,
    UpdateAvailable,
    UpdateNotAvailable,
    DownloadStarted,
    DownloadProgress,
    DownloadComplete,
    DownloadFailed,
    InstallStarted,
    InstallProgress,
    InstallComplete,
    InstallFailed,
    RestartRequired,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub bytes_downloaded: u64,
    pub total_bytes: u64,
    pub percentage: f32,
    pub speed_bps: u64,
    pub eta_seconds: Option<u64>,
}

impl UpdateNotifier {
    /// Create new update notifier
    pub fn new() -> Self {
        let (event_tx, _) = broadcast::channel(100);
        Self { event_tx }
    }

    /// Subscribe to update events
    pub fn subscribe(&self) -> broadcast::Receiver<UpdateEvent> {
        self.event_tx.subscribe()
    }

    /// Notify check started
    pub async fn on_check_started(&self) {
        let _ = self.event_tx.send(UpdateEvent {
            event_type: UpdateEventType::CheckStarted,
            release: None,
            progress: None,
            message: Some("Checking for updates...".to_string()),
        });
    }

    /// Notify update available
    pub async fn on_update_available(&self, release: &Release) {
        let _ = self.event_tx.send(UpdateEvent {
            event_type: UpdateEventType::UpdateAvailable,
            release: Some(release.clone()),
            progress: None,
            message: Some(format!("Update available: {}", release.version)),
        });
    }

    /// Notify no update available
    pub async fn on_update_not_available(&self) {
        let _ = self.event_tx.send(UpdateEvent {
            event_type: UpdateEventType::UpdateNotAvailable,
            release: None,
            progress: None,
            message: Some("You are on the latest version".to_string()),
        });
    }

    /// Notify download started
    pub async fn on_download_started(&self, asset_name: &str) {
        let _ = self.event_tx.send(UpdateEvent {
            event_type: UpdateEventType::DownloadStarted,
            release: None,
            progress: None,
            message: Some(format!("Downloading {}...", asset_name)),
        });
    }

    /// Notify download progress
    pub async fn on_download_progress(&self, progress: crate::downloader::DownloadProgress) {
        let _ = self.event_tx.send(UpdateEvent {
            event_type: UpdateEventType::DownloadProgress,
            release: None,
            progress: Some(DownloadProgress {
                bytes_downloaded: progress.bytes_downloaded,
                total_bytes: progress.total_bytes,
                percentage: progress.percentage,
                speed_bps: progress.speed_bps,
                eta_seconds: progress.eta_seconds,
            }),
            message: Some(format!("Downloading... {:.1}%", progress.percentage)),
        });
    }

    /// Notify download complete
    pub async fn on_download_complete(&self) {
        let _ = self.event_tx.send(UpdateEvent {
            event_type: UpdateEventType::DownloadComplete,
            release: None,
            progress: None,
            message: Some("Download complete".to_string()),
        });
    }

    /// Notify download failed
    pub async fn on_download_failed(&self, error: &str) {
        let _ = self.event_tx.send(UpdateEvent {
            event_type: UpdateEventType::DownloadFailed,
            release: None,
            progress: None,
            message: Some(format!("Download failed: {}", error)),
        });
    }

    /// Notify install started
    pub async fn on_install_started(&self) {
        let _ = self.event_tx.send(UpdateEvent {
            event_type: UpdateEventType::InstallStarted,
            release: None,
            progress: None,
            message: Some("Installing update...".to_string()),
        });
    }

    /// Notify install complete
    pub async fn on_install_complete(&self, version: semver::Version) {
        let _ = self.event_tx.send(UpdateEvent {
            event_type: UpdateEventType::InstallComplete,
            release: None,
            progress: None,
            message: Some(format!("Update to {} installed successfully", version)),
        });
    }

    /// Notify install failed
    pub async fn on_install_failed(&self, error: &str) {
        let _ = self.event_tx.send(UpdateEvent {
            event_type: UpdateEventType::InstallFailed,
            release: None,
            progress: None,
            message: Some(format!("Installation failed: {}", error)),
        });
    }

    /// Notify restart required
    pub async fn on_restart_required(&self) {
        let _ = self.event_tx.send(UpdateEvent {
            event_type: UpdateEventType::RestartRequired,
            release: None,
            progress: None,
            message: Some("Restart required to complete update".to_string()),
        });
    }

    /// Notify error
    pub async fn on_error(&self, error: &str) {
        let _ = self.event_tx.send(UpdateEvent {
            event_type: UpdateEventType::Error,
            release: None,
            progress: None,
            message: Some(error.to_string()),
        });
    }
}

/// Update info for UI display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub release: Option<Release>,
    pub status: UpdateStatus,
    pub download_progress: Option<DownloadProgress>,
    pub last_check: Option<chrono::DateTime<chrono::Utc>>,
    pub auto_check_enabled: bool,
    pub channel: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateStatus {
    Unknown,
    Checking,
    UpToDate,
    UpdateAvailable,
    Downloading,
    Installing,
    RestartRequired,
    Error,
}

impl Default for UpdateNotifier {
    fn default() -> Self {
        Self::new()
    }
}

/// Update manager for high-level update operations
pub struct UpdateManager {
    notifier: Arc<UpdateNotifier>,
    current_version: semver::Version,
    config: crate::UpdaterConfig,
}

impl UpdateManager {
    /// Create new update manager
    pub fn new(
        notifier: Arc<UpdateNotifier>,
        current_version: semver::Version,
        config: crate::UpdaterConfig,
    ) -> Self {
        Self {
            notifier,
            current_version,
            config,
        }
    }

    /// Get update info for UI
    pub fn get_info(&self) -> UpdateInfo {
        UpdateInfo {
            current_version: self.current_version.to_string(),
            latest_version: None,
            release: None,
            status: UpdateStatus::Unknown,
            download_progress: None,
            last_check: None,
            auto_check_enabled: self.config.enabled,
            channel: format!("{:?}", self.config.channel).to_lowercase(),
        }
    }

    /// Get notifier
    pub fn notifier(&self) -> Arc<UpdateNotifier> {
        self.notifier.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_update_notifier() {
        let notifier = UpdateNotifier::new();
        let _rx = notifier.subscribe();
        assert!(true);
    }

    #[test]
    fn test_update_info() {
        let info = UpdateInfo {
            current_version: "1.0.0".to_string(),
            latest_version: Some("1.1.0".to_string()),
            release: None,
            status: UpdateStatus::UpdateAvailable,
            download_progress: None,
            last_check: Some(chrono::Utc::now()),
            auto_check_enabled: true,
            channel: "stable".to_string(),
        };
        assert_eq!(info.status, UpdateStatus::UpdateAvailable);
    }
}
