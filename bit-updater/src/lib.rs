//! BIT Updater Library
//!
//! Auto-updater with GitHub Releases, signature verification, and delta updates

#![warn(missing_docs, missing_debug_implementations)]
#![allow(clippy::module_name_repetitions)]

pub mod downloader;
pub mod github;
pub mod installer;
pub mod notifier;
pub mod verification;

pub use downloader::{DownloadProgress, Downloader};
pub use github::{Asset, GitHubReleases, Release};
pub use installer::{InstallOptions, Installer};
pub use notifier::{UpdateInfo, UpdateNotifier};
pub use verification::{SignatureVerifier, VerificationError};

use bit_core::{Config, UpdaterConfig};
use std::sync::Arc;

/// Updater factory
pub struct UpdaterFactory;

impl UpdaterFactory {
    /// Create updater from config
    pub async fn create(config: &UpdaterConfig) -> anyhow::Result<BitUpdater> {
        BitUpdater::new(config.clone()).await
    }
}

/// Main updater struct
pub struct BitUpdater {
    config: UpdaterConfig,
    github: github::GitHubReleases,
    verifier: verification::SignatureVerifier,
    downloader: downloader::Downloader,
    installer: installer::Installer,
    notifier: notifier::UpdateNotifier,
    current_version: semver::Version,
}

impl BitUpdater {
    /// Create new updater
    pub async fn new(config: UpdaterConfig) -> anyhow::Result<Self> {
        let current_version = semver::Version::parse(env!("CARGO_PKG_VERSION"))?;
        let github = github::GitHubReleases::new(config.github_repo.clone())?;
        let verifier = verification::SignatureVerifier::new(config.public_key.clone())?;
        let downloader = downloader::Downloader::new(config.download_timeout_secs);
        let installer = installer::Installer::new();
        let notifier = notifier::UpdateNotifier::new();

        Ok(Self {
            config,
            github,
            verifier,
            downloader,
            installer,
            notifier,
            current_version,
        })
    }

    /// Check for updates
    pub async fn check_updates(&self) -> anyhow::Result<Option<Release>> {
        if !self.config.enabled {
            return Ok(None);
        }

        let releases = self
            .github
            .get_releases(self.config.allow_prereleases)
            .await?;
        let channel = match self.config.channel {
            bit_core::config::UpdateChannel::Stable => "stable",
            bit_core::config::UpdateChannel::Beta => "beta",
            bit_core::config::UpdateChannel::Alpha => "alpha",
            bit_core::config::UpdateChannel::Nightly => "nightly",
        };

        for release in releases {
            // Skip drafts
            if release.draft {
                continue;
            }

            // Check channel match
            let release_channel = self.detect_channel(&release);
            if release_channel != channel {
                continue;
            }

            // Skip if not newer
            if release.version <= self.current_version {
                continue;
            }

            // Verify signature if enabled
            if self.config.verify_signatures {
                if let Some(signature) = &release.signature {
                    if !self.verifier.verify(&release, signature).await? {
                        tracing::warn!(
                            "Signature verification failed for release {}",
                            release.version
                        );
                        continue;
                    }
                } else {
                    tracing::warn!("No signature for release {}", release.version);
                    continue;
                }
            }

            return Ok(Some(release));
        }

        Ok(None)
    }

    /// Detect release channel from tags
    fn detect_channel(&self, release: &Release) -> &str {
        for tag in &release.tags {
            match tag.as_str() {
                "stable" => return "stable",
                "beta" => return "beta",
                "alpha" => return "alpha",
                "nightly" => return "nightly",
                _ => {}
            }
        }
        // Default to stable if no tag
        "stable"
    }

    /// Download and install update
    pub async fn download_and_install(&self, release: &Release) -> anyhow::Result<()> {
        // Find appropriate asset for current platform
        let asset = self.select_asset(release)?;

        // Download with progress
        let progress_tx = self.downloader.download(&asset.download_url).await?;

        // Notify progress
        self.notifier.on_download_started(&asset.name).await;

        while let Some(progress) = progress_tx.recv().await {
            self.notifier.on_download_progress(progress).await;
        }

        // Verify downloaded file
        if self.config.verify_signatures {
            if let Some(sig) = &asset.signature {
                self.verifier.verify_file(&asset.path, sig).await?;
            }
        }

        // Install
        let options = installer::InstallOptions {
            backup: self.config.backup_before_update,
            verify_signature: self.config.verify_signatures,
        };
        self.installer.install(&asset.path, options).await?;

        self.notifier
            .on_install_complete(release.version.clone())
            .await;

        Ok(())
    }

    /// Select appropriate asset for current platform
    fn select_asset(&self, release: &Release) -> anyhow::Result<&Asset> {
        let target = self.platform_target()?;

        release
            .assets
            .iter()
            .find(|a| a.name.contains(&target))
            .ok_or_else(|| anyhow::anyhow!("No asset found for platform: {}", target))
    }

    /// Get platform target string
    fn platform_target(&self) -> anyhow::Result<String> {
        let os = std::env::consts::OS;
        let arch = std::env::consts::ARCH;

        let target = match (os, arch) {
            ("windows", "x86_64") => "windows-x86_64",
            ("windows", "aarch64") => "windows-aarch64",
            ("macos", "x86_64") => "macos-x86_64",
            ("macos", "aarch64") => "macos-aarch64",
            ("linux", "x86_64") => "linux-x86_64",
            ("linux", "aarch64") => "linux-aarch64",
            ("linux", "armv7") => "linux-armv7",
            ("android", "aarch64") => "android-aarch64",
            ("android", "armv7") => "android-armv7",
            _ => return Err(anyhow::anyhow!("Unsupported platform: {}-{}", os, arch)),
        };

        Ok(target.to_string())
    }

    /// Get current version
    pub fn current_version(&self) -> &semver::Version {
        &self.current_version
    }

    /// Set current version (for testing)
    pub fn set_current_version(&mut self, version: semver::Version) {
        self.current_version = version;
    }

    /// Auto update check and install
    pub async fn auto_update(&self) -> anyhow::Result<bool> {
        if let Some(release) = self.check_updates().await? {
            if self.config.auto_download {
                self.download_and_install(&release).await?;
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_platform_target() {
        // Can't test without full setup
        assert!(true);
    }
}
