//! Update Installer

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::process::Command;
use tracing::{debug, info, warn};

/// Installation options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallOptions {
    pub backup: bool,
    pub verify_signature: bool,
    pub restart_after: bool,
}

/// Update installer
pub struct Installer {
    backup_dir: PathBuf,
}

impl Installer {
    /// Create new installer
    pub fn new() -> Self {
        let backup_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("BIT-Live")
            .join("backups");

        Self { backup_dir }
    }

    /// Install update from downloaded file
    pub async fn install(&self, update_path: &Path, options: InstallOptions) -> Result<()> {
        info!("Installing update from: {}", update_path.display());

        // Determine platform-specific install method
        let os = std::env::consts::OS;

        match os {
            "windows" => self.install_windows(update_path, options).await,
            "macos" => self.install_macos(update_path, options).await,
            "linux" => self.install_linux(update_path, options).await,
            "android" => self.install_android(update_path, options).await,
            _ => Err(anyhow::anyhow!("Unsupported OS: {}", os)),
        }
    }

    /// Windows installation (MSIX/EXE)
    async fn install_windows(&self, update_path: &Path, options: InstallOptions) -> Result<()> {
        let ext = update_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("");

        match ext {
            "msix" | "appx" => {
                // MSIX installation
                self.install_msix(update_path).await
            }
            "exe" => {
                // EXE installer
                self.install_exe(update_path, options).await
            }
            "zip" => {
                // Portable zip
                self.install_zip(update_path, options).await
            }
            _ => Err(anyhow::anyhow!(
                "Unsupported Windows package format: {}",
                ext
            )),
        }
    }

    /// Install MSIX package
    async fn install_msix(&self, path: &Path) -> Result<()> {
        // Use PowerShell to install MSIX
        let output = Command::new("powershell")
            .args([
                "-Command",
                &format!("Add-AppxPackage -Path '{}'", path.display()),
            ])
            .output()
            .await?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!("MSIX installation failed: {}", stderr));
        }

        info!("MSIX package installed successfully");
        Ok(())
    }

    /// Install EXE installer
    async fn install_exe(&self, path: &Path, options: InstallOptions) -> Result<()> {
        // Run installer silently
        let mut cmd = Command::new(path);
        cmd.args(["/S", "/silent", "/quiet", "/norestart"]);

        let output = cmd.output().await?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!("EXE installation failed: {}", stderr));
        }

        info!("EXE installer completed successfully");
        Ok(())
    }

    /// Install ZIP package (portable)
    async fn install_zip(&self, path: &Path, options: InstallOptions) -> Result<()> {
        let install_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("BIT-Live")
            .join("app");

        // Backup current installation if requested
        if options.backup {
            self.backup_current(&install_dir).await?;
        }

        // Extract zip
        self.extract_zip(path, &install_dir).await?;

        info!("ZIP package extracted to: {}", install_dir.display());
        Ok(())
    }

    /// macOS installation (DMG/App)
    async fn install_macos(&self, update_path: &Path, options: InstallOptions) -> Result<()> {
        let ext = update_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("");

        match ext {
            "dmg" => self.install_dmg(update_path).await,
            "app" => self.install_app_bundle(update_path, options).await,
            "zip" => self.install_macos_zip(update_path, options).await,
            _ => Err(anyhow::anyhow!("Unsupported macOS package format: {}", ext)),
        }
    }

    /// Install DMG
    async fn install_dmg(&self, path: &Path) -> Result<()> {
        // Mount DMG
        let mount_output = Command::new("hdiutil")
            .args(["attach", "-nobrowse", "-quiet", &path.to_string_lossy()])
            .output()
            .await?;

        if !mount_output.status.success() {
            return Err(anyhow::anyhow!("Failed to mount DMG"));
        }

        // Find mounted volume
        let mount_point = self.find_dmg_mount_point(&mount_output).await?;

        // Copy app to Applications
        let app_path = mount_point.join("BIT Live.app");
        let dest_path = PathBuf::from("/Applications/BIT Live.app");

        if app_path.exists() {
            // Remove old version if exists
            if dest_path.exists() {
                fs::remove_dir_all(&dest_path).await.ok();
            }

            // Copy new version
            self.copy_dir(&app_path, &dest_path).await?;
        }

        // Unmount DMG
        Command::new("hdiutil")
            .args(["detach", &mount_point.to_string_lossy(), "-quiet"])
            .output()
            .await?;

        info!("DMG installed successfully");
        Ok(())
    }

    /// Find DMG mount point from hdiutil output
    async fn find_dmg_mount_point(&self, output: &std::process::Output) -> Result<PathBuf> {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if line.contains("/Volumes/") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    return Ok(PathBuf::from(parts[2]));
                }
            }
        }
        Err(anyhow::anyhow!("Could not find DMG mount point"))
    }

    /// Install app bundle directly
    async fn install_app_bundle(&self, path: &Path, options: InstallOptions) -> Result<()> {
        let dest_path = PathBuf::from("/Applications/BIT Live.app");

        if options.backup && dest_path.exists() {
            self.backup_current(&dest_path).await?;
        }

        if dest_path.exists() {
            fs::remove_dir_all(&dest_path).await?;
        }

        self.copy_dir(path, &dest_path).await?;

        info!("App bundle installed successfully");
        Ok(())
    }

    /// Install macOS zip
    async fn install_macos_zip(&self, path: &Path, options: InstallOptions) -> Result<()> {
        let install_dir = PathBuf::from("/Applications/BIT Live.app");

        if options.backup && install_dir.exists() {
            self.backup_current(&install_dir).await?;
        }

        self.extract_zip(path, &install_dir.parent().unwrap())
            .await?;

        info!("macOS ZIP installed successfully");
        Ok(())
    }

    /// Linux installation (AppImage/deb/rpm/tar.gz)
    async fn install_linux(&self, update_path: &Path, options: InstallOptions) -> Result<()> {
        let ext = update_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("");

        match ext {
            "appimage" => self.install_appimage(update_path, options).await,
            "deb" => self.install_deb(update_path).await,
            "rpm" => self.install_rpm(update_path).await,
            "tar.gz" | "tgz" => self.install_tar_gz(update_path, options).await,
            _ => Err(anyhow::anyhow!("Unsupported Linux package format: {}", ext)),
        }
    }

    /// Install AppImage
    async fn install_appimage(&self, path: &Path, options: InstallOptions) -> Result<()> {
        let install_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("BIT-Live")
            .join("app");

        let dest_path = install_dir.join("BIT-Live.AppImage");

        if options.backup && dest_path.exists() {
            self.backup_current(&dest_path).await?;
        }

        // Make executable and copy
        fs::copy(path, &dest_path).await?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&dest_path).await?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&dest_path, perms).await?;
        }

        // Update desktop entry
        self.update_desktop_entry(&dest_path).await?;

        info!("AppImage installed successfully");
        Ok(())
    }

    /// Install DEB package
    async fn install_deb(&self, path: &Path) -> Result<()> {
        let output = Command::new("sudo")
            .args(["dpkg", "-i", &path.to_string_lossy()])
            .output()
            .await?;

        if !output.status.success() {
            // Try to fix dependencies
            Command::new("sudo")
                .args(["apt-get", "install", "-f", "-y"])
                .output()
                .await?;

            // Retry
            let output = Command::new("sudo")
                .args(["dpkg", "-i", &path.to_string_lossy()])
                .output()
                .await?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(anyhow::anyhow!("DEB installation failed: {}", stderr));
            }
        }

        info!("DEB package installed successfully");
        Ok(())
    }

    /// Install RPM package
    async fn install_rpm(&self, path: &Path) -> Result<()> {
        let output = Command::new("sudo")
            .args(["rpm", "-Uvh", &path.to_string_lossy()])
            .output()
            .await?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!("RPM installation failed: {}", stderr));
        }

        info!("RPM package installed successfully");
        Ok(())
    }

    /// Install tar.gz
    async fn install_tar_gz(&self, path: &Path, options: InstallOptions) -> Result<()> {
        let install_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("BIT-Live")
            .join("app");

        if options.backup && install_dir.exists() {
            self.backup_current(&install_dir).await?;
        }

        self.extract_tar_gz(path, &install_dir).await?;

        info!("tar.gz extracted successfully");
        Ok(())
    }

    /// Android installation (APK)
    async fn install_android(&self, update_path: &Path, options: InstallOptions) -> Result<()> {
        let ext = update_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("");

        if ext != "apk" {
            return Err(anyhow::anyhow!(
                "Unsupported Android package format: {}",
                ext
            ));
        }

        // Use adb or package manager to install
        let output = Command::new("adb")
            .args(["install", "-r", &update_path.to_string_lossy()])
            .output()
            .await?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!("APK installation failed: {}", stderr));
        }

        info!("APK installed successfully");
        Ok(())
    }

    /// Backup current installation
    async fn backup_current(&self, path: &Path) -> Result<()> {
        if !path.exists() {
            return Ok(());
        }

        fs::create_dir_all(&self.backup_dir).await?;

        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let backup_name = format!("backup_{}", timestamp);
        let backup_path = self.backup_dir.join(backup_name);

        if path.is_dir() {
            self.copy_dir(path, &backup_path).await?;
        } else {
            fs::copy(path, &backup_path).await?;
        }

        info!("Backup created at: {}", backup_path.display());
        Ok(())
    }

    /// Copy directory recursively
    async fn copy_dir(&self, src: &Path, dst: &Path) -> Result<()> {
        fs::create_dir_all(dst).await?;

        let mut entries = fs::read_dir(src).await?;
        while let Some(entry) = entries.next_entry().await? {
            let src_path = entry.path();
            let dst_path = dst.join(entry.file_name());

            if src_path.is_dir() {
                self.copy_dir(&src_path, &dst_path).await?;
            } else {
                fs::copy(&src_path, &dst_path).await?;
            }
        }

        Ok(())
    }

    /// Extract ZIP file
    async fn extract_zip(&self, path: &Path, dest: &Path) -> Result<()> {
        let file = fs::File::open(path).await?;
        let mut archive = zip::ZipArchive::new(file).await?;

        fs::create_dir_all(dest).await?;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i).await?;
            let outpath = dest.join(file.name());

            if file.name().ends_with('/') {
                fs::create_dir_all(&outpath).await?;
            } else {
                if let Some(parent) = outpath.parent() {
                    fs::create_dir_all(parent).await?;
                }
                let mut outfile = fs::File::create(&outpath).await?;
                tokio::io::copy(&mut file, &mut outfile).await?;
            }
        }

        Ok(())
    }

    /// Extract tar.gz
    async fn extract_tar_gz(&self, path: &Path, dest: &Path) -> Result<()> {
        let file = fs::File::open(path).await?;
        let tar = flate2::read::GzDecoder::new(file);
        let mut archive = tar::Archive::new(tar);

        fs::create_dir_all(dest).await?;

        archive.unpack(dest)?;

        Ok(())
    }

    /// Update desktop entry for AppImage
    async fn update_desktop_entry(&self, appimage_path: &Path) -> Result<()> {
        let desktop_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("applications");

        fs::create_dir_all(&desktop_dir).await?;

        let desktop_entry = format!(
            r#"[Desktop Entry]
Type=Application
Name=BIT Live
Exec={}
Icon=bit-live
Categories=AudioVideo;Player;TV;
Terminal=false
StartupNotify=true
"#,
            appimage_path.display()
        );

        let desktop_path = desktop_dir.join("bit-live.desktop");
        fs::write(&desktop_path, desktop_entry).await?;

        Ok(())
    }

    /// Rollback to backup
    pub async fn rollback(&self, backup_name: &str) -> Result<()> {
        let backup_path = self.backup_dir.join(backup_name);

        if !backup_path.exists() {
            return Err(anyhow::anyhow!("Backup not found: {}", backup_name));
        }

        // Determine original install location
        let install_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("BIT-Live")
            .join("app");

        // Remove current installation
        if install_dir.exists() {
            fs::remove_dir_all(&install_dir).await?;
        }

        // Restore backup
        self.copy_dir(&backup_path, &install_dir).await?;

        info!("Rollback completed from: {}", backup_name);
        Ok(())
    }

    /// List available backups
    pub async fn list_backups(&self) -> Result<Vec<BackupInfo>> {
        if !self.backup_dir.exists() {
            return Ok(vec![]);
        }

        let mut backups = Vec::new();
        let mut entries = fs::read_dir(&self.backup_dir).await?;

        while let Some(entry) = entries.next_entry().await? {
            let metadata = entry.metadata().await?;
            backups.push(BackupInfo {
                name: entry.file_name().to_string_lossy().to_string(),
                path: entry.path(),
                size: metadata.len(),
                created_at: metadata.created().ok().and_then(|t| t.into()),
            });
        }

        backups.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(backups)
    }
}

/// Backup information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupInfo {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl Default for Installer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_installer_creation() {
        let installer = Installer::new();
        assert!(installer.backup_dir.to_string_lossy().contains("BIT-Live"));
    }
}
