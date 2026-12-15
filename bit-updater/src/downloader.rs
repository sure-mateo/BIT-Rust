//! File Downloader with Progress

use anyhow::{Context, Result};
use futures::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use std::path::Path;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;
use tracing::debug;

/// Download progress information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub bytes_downloaded: u64,
    pub total_bytes: u64,
    pub percentage: f32,
    pub speed_bps: u64,
    pub eta_seconds: Option<u64>,
}

/// Downloader with progress reporting
pub struct Downloader {
    client: Client,
    timeout: u64,
}

impl Downloader {
    /// Create new downloader
    pub fn new(timeout_secs: u64) -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(timeout_secs))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            timeout: timeout_secs,
        }
    }

    /// Download file with progress channel
    pub async fn download(&self, url: &str) -> Result<mpsc::Receiver<DownloadProgress>> {
        let (tx, rx) = mpsc::channel(100);
        let url = url.to_string();
        let client = self.client.clone();

        tokio::spawn(async move {
            if let Err(e) = Self::download_internal(&client, &url, tx).await {
                debug!("Download error: {}", e);
            }
        });

        Ok(rx)
    }

    /// Internal download implementation
    async fn download_internal(
        client: &Client,
        url: &str,
        tx: mpsc::Sender<DownloadProgress>,
    ) -> Result<()> {
        let response = client
            .get(url)
            .send()
            .await
            .context("Failed to start download")?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("Download failed: {}", response.status()));
        }

        let total_size = response.content_length().unwrap_or(0);
        let mut downloaded = 0u64;
        let mut stream = response.bytes_stream();

        // Create progress bar
        let pb = ProgressBar::new(total_size);
        pb.set_style(ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
            .unwrap()
            .progress_chars("#>-"));

        let mut file = File::create("update.tmp").await?;

        let start_time = std::time::Instant::now();
        let mut last_update = start_time;
        let mut last_downloaded = 0u64;

        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            downloaded += chunk.len() as u64;

            let now = std::time::Instant::now();
            if now.duration_since(last_update).as_millis() >= 100 {
                let elapsed = now.duration_since(start_time).as_secs_f64();
                let speed = if elapsed > 0.0 {
                    (downloaded as f64 / elapsed) as u64
                } else {
                    0
                };
                let percentage = if total_size > 0 {
                    (downloaded as f32 / total_size as f32) * 100.0
                } else {
                    0.0
                };
                let eta = if speed > 0 && total_size > downloaded {
                    Some(((total_size - downloaded) / speed) as u64)
                } else {
                    None
                };

                let progress = DownloadProgress {
                    bytes_downloaded: downloaded,
                    total_bytes: total_size,
                    percentage,
                    speed_bps: speed,
                    eta_seconds: eta,
                };

                pb.set_position(downloaded);
                let _ = tx.send(progress).await;

                last_update = now;
                last_downloaded = downloaded;
            }
        }

        file.flush().await?;
        pb.finish();

        let _ = tx
            .send(DownloadProgress {
                bytes_downloaded: downloaded,
                total_bytes: total_size,
                percentage: 100.0,
                speed_bps: 0,
                eta_seconds: Some(0),
            })
            .await;

        Ok(())
    }

    /// Download to specific path
    pub async fn download_to_path(&self, url: &str, path: &Path) -> Result<u64> {
        let response = self
            .client
            .get(url)
            .send()
            .await
            .context("Failed to start download")?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("Download failed: {}", response.status()));
        }

        let total_size = response.content_length().unwrap_or(0);
        let mut downloaded = 0u64;
        let mut stream = response.bytes_stream();

        let mut file = File::create(path).await?;

        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            downloaded += chunk.len() as u64;
        }

        file.flush().await?;
        Ok(downloaded)
    }

    /// Download with resume support
    pub async fn download_resume(&self, url: &str, path: &Path) -> Result<u64> {
        let existing_size = if path.exists() {
            tokio::fs::metadata(path).await?.len()
        } else {
            0
        };

        let mut request = self.client.get(url);
        if existing_size > 0 {
            request = request.header("Range", format!("bytes={}-", existing_size));
        }

        let response = request.send().await.context("Failed to start download")?;

        if !response.status().is_success() && response.status() != 206 {
            return Err(anyhow::anyhow!("Download failed: {}", response.status()));
        }

        let total_size = response.content_length().unwrap_or(0) + existing_size;
        let mut downloaded = existing_size;
        let mut stream = response.bytes_stream();

        let mut file = if existing_size > 0 {
            std::fs::OpenOptions::new().append(true).open(path).await?
        } else {
            File::create(path).await?
        };

        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            downloaded += chunk.len() as u64;
        }

        file.flush().await?;
        Ok(downloaded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_downloader_creation() {
        let downloader = Downloader::new(30);
        assert_eq!(downloader.timeout, 30);
    }
}
