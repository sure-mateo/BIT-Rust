//! Real-Debrid API Client
//!
//! Provides integration with Real-Debrid for premium link generation,
//! torrent management, and streaming.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

use crate::config::RealDebridConfig;
use crate::crypto::CryptoService;
use crate::database::Database;
use crate::error::{Error, Result};
use crate::models::*;
use crate::networking::{CachedHttpClient, HttpClient, RateLimiter};

/// Real-Debrid API Client
pub struct RealDebridClient {
    http: HttpClient,
    cached: CachedHttpClient,
    rate_limiter: RateLimiter,
    config: Arc<RealDebridConfig>,
    db: Arc<Database>,
    crypto: Arc<CryptoService>,
    token: Arc<RwLock<Option<String>>>,
}

impl RealDebridClient {
    /// Create new Real-Debrid client
    pub fn new(
        config: RealDebridConfig,
        http: HttpClient,
        db: Arc<Database>,
        crypto: Arc<CryptoService>,
    ) -> Result<Self> {
        let rate_limiter = RateLimiter::new(10.0); // 10 req/s default
        let cached = CachedHttpClient::new(http.clone(), config.unrestrict_cache_ttl_secs);

        Ok(Self {
            http,
            cached,
            rate_limiter,
            config: Arc::new(config),
            db,
            crypto,
            token: Arc::new(RwLock::new(None)),
        })
    }

    /// Initialize client (load token from database)
    pub async fn initialize(&self, user_id: uuid::Uuid) -> Result<()> {
        if let Some(user) = self.db.get_user_by_id(user_id).await.ok().flatten() {
            if !user.realdebrid_key.is_empty() {
                let decrypted = self.crypto.decrypt_string(&crate::crypto::EncryptedData {
                    nonce: vec![],
                    ciphertext: base64::decode(&user.realdebrid_key)?,
                })?;
                *self.token.write().await = Some(decrypted);
                info!("Real-Debrid token loaded for user {}", user_id);
            }
        }
        Ok(())
    }

    /// Set API token
    pub async fn set_token(&self, token: &str, user_id: uuid::Uuid) -> Result<()> {
        // Validate token by getting user info
        self.validate_token(token).await?;

        // Encrypt and store
        let encrypted = self.crypto.encrypt_string(token)?;
        let encrypted_b64 = base64::encode(&encrypted.ciphertext);

        // Update user
        let mut user = self.db.get_user_by_id(user_id).await?;
        user.realdebrid_key = encrypted_b64;
        self.db.update_user(&user).await?;

        *self.token.write().await = Some(token.to_string());
        info!("Real-Debrid token saved for user {}", user_id);
        Ok(())
    }

    /// Remove token
    pub async fn remove_token(&self, user_id: uuid::Uuid) -> Result<()> {
        let mut user = self.db.get_user_by_id(user_id).await?;
        user.realdebrid_key = String::new();
        self.db.update_user(&user).await?;
        *self.token.write().await = None;
        info!("Real-Debrid token removed for user {}", user_id);
        Ok(())
    }

    /// Check if token is set
    pub async fn has_token(&self) -> bool {
        self.token.read().await.is_some()
    }

    /// Get current token
    pub async fn get_token(&self) -> Option<String> {
        self.token.read().await.clone()
    }

    // ========================================================================
    // User
    // ========================================================================

    /// Get user info
    pub async fn get_user(&self) -> Result<RealDebridUser> {
        let token = self
            .get_token()
            .await
            .ok_or(Error::RealDebrid("Not authenticated".to_string()))?;
        let url = format!("{}/user", self.config.base_url);
        let response = self.authenticated_request(&url).await?;
        response
            .json()
            .await
            .map_err(|e| Error::RealDebrid(e.to_string()))
    }

    // ========================================================================
    // Torrents
    // ========================================================================

    /// Get active torrents
    pub async fn get_torrents(&self, limit: Option<u32>) -> Result<Vec<RealDebridTorrent>> {
        let token = self
            .get_token()
            .await
            .ok_or(Error::RealDebrid("Not authenticated".to_string()))?;
        let mut url = format!("{}/torrents", self.config.base_url);
        if let Some(l) = limit {
            url.push_str(&format!("?limit={}", l));
        }
        let response = self.authenticated_request(&url).await?;
        response
            .json()
            .await
            .map_err(|e| Error::RealDebrid(e.to_string()))
    }

    /// Add magnet link
    pub async fn add_magnet(&self, magnet: &str) -> Result<RealDebridTorrent> {
        let token = self
            .get_token()
            .await
            .ok_or(Error::RealDebrid("Not authenticated".to_string()))?;
        let url = format!("{}/torrents/addMagnet", self.config.base_url);
        let response = self
            .authenticated_request(&url)
            .await?
            .form(&[("magnet", magnet)])
            .send()
            .await?;
        response
            .json()
            .await
            .map_err(|e| Error::RealDebrid(e.to_string()))
    }

    /// Add torrent file
    pub async fn add_torrent(&self, torrent_bytes: &[u8]) -> Result<RealDebridTorrent> {
        let token = self
            .get_token()
            .await
            .ok_or(Error::RealDebrid("Not authenticated".to_string()))?;
        let url = format!("{}/torrents/addTorrent", self.config.base_url);
        let response = self
            .authenticated_request(&url)
            .await?
            .multipart(
                reqwest::multipart::Form::new().part(
                    "torrent",
                    reqwest::multipart::Part::bytes(torrent_bytes.to_vec())
                        .file_name("torrent.torrent")
                        .mime_str("application/x-bittorrent")?,
                ),
            )
            .send()
            .await?;
        response
            .json()
            .await
            .map_err(|e| Error::RealDebrid(e.to_string()))
    }

    /// Select files in torrent
    pub async fn select_files(&self, torrent_id: &str, files: &[i64]) -> Result<()> {
        let token = self
            .get_token()
            .await
            .ok_or(Error::RealDebrid("Not authenticated".to_string()))?;
        let url = format!(
            "{}/torrents/selectFiles/{}",
            self.config.base_url, torrent_id
        );
        let files_str = files
            .iter()
            .map(|f| f.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let response = self
            .authenticated_request(&url)
            .await?
            .form(&[("files", files_str)])
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(Error::RealDebrid(format!(
                "Failed to select files: {}",
                response.status()
            )));
        }
        Ok(())
    }

    /// Delete torrent
    pub async fn delete_torrent(&self, torrent_id: &str) -> Result<()> {
        let token = self
            .get_token()
            .await
            .ok_or(Error::RealDebrid("Not authenticated".to_string()))?;
        let url = format!("{}/torrents/delete/{}", self.config.base_url, torrent_id);
        let response = self
            .authenticated_request(&url)
            .await?
            .method(reqwest::Method::DELETE)
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(Error::RealDebrid(format!(
                "Failed to delete torrent: {}",
                response.status()
            )));
        }
        Ok(())
    }

    /// Get available hosts
    pub async fn get_hosts(&self) -> Result<Vec<RealDebridHost>> {
        let url = format!("{}/hosts", self.config.base_url);
        let response = self.http.execute_with_retry(self.http.get(&url)).await?;
        let data: RealDebridHosts = response
            .json()
            .await
            .map_err(|e| Error::RealDebrid(e.to_string()))?;
        Ok(data.hosts)
    }

    // ========================================================================
    // Unrestrict / Streaming
    // ========================================================================

    /// Unrestrict link (get direct download/stream URL)
    pub async fn unrestrict(&self, link: &str) -> Result<RealDebridUnrestrict> {
        let token = self
            .get_token()
            .await
            .ok_or(Error::RealDebrid("Not authenticated".to_string()))?;
        let url = format!("{}/unrestrict/link", self.config.base_url);

        // Check cache first
        let cache_key = format!("unrestrict:{}", link);
        if let Some(cached) = self.cached.get_cached(&cache_key).await.ok() {
            if let Ok(resp) = serde_json::from_slice::<RealDebridUnrestrict>(&cached) {
                return Ok(resp);
            }
        }

        let response = self
            .authenticated_request(&url)
            .await?
            .form(&[("link", link)])
            .send()
            .await?;

        let unrestrict: RealDebridUnrestrict = response
            .json()
            .await
            .map_err(|e| Error::RealDebrid(e.to_string()))?;

        // Cache result
        self.cached.cache.insert(
            cache_key,
            crate::networking::CachedResponse {
                data: serde_json::to_vec(&unrestrict).unwrap_or_default(),
                content_type: "application/json".to_string(),
                etag: None,
                last_modified: None,
                expires_at: std::time::Instant::now()
                    + Duration::from_secs(self.config.unrestrict_cache_ttl_secs),
            },
        );

        Ok(unrestrict)
    }

    /// Get streaming link for torrent file
    pub async fn get_stream_link(&self, torrent_id: &str, file_id: i64) -> Result<String> {
        let torrent = self.get_torrent_info(torrent_id).await?;
        if let Some(file) = torrent.files.iter().find(|f| f.id == file_id) {
            if file.selected == 1 {
                return self.unrestrict(&file.path).await.map(|u| u.download);
            }
        }
        Err(Error::RealDebrid(
            "File not selected or not found".to_string(),
        ))
    }

    /// Get torrent info
    pub async fn get_torrent_info(&self, torrent_id: &str) -> Result<RealDebridTorrent> {
        let token = self
            .get_token()
            .await
            .ok_or(Error::RealDebrid("Not authenticated".to_string()))?;
        let url = format!("{}/torrents/info/{}", self.config.base_url, torrent_id);
        let response = self.authenticated_request(&url).await?;
        response
            .json()
            .await
            .map_err(|e| Error::RealDebrid(e.to_string()))
    }

    // ========================================================================
    // Downloads
    // ========================================================================

    /// Get download history
    pub async fn get_downloads(&self, limit: Option<u32>) -> Result<Vec<RealDebridDownload>> {
        let token = self
            .get_token()
            .await
            .ok_or(Error::RealDebrid("Not authenticated".to_string()))?;
        let mut url = format!("{}/downloads", self.config.base_url);
        if let Some(l) = limit {
            url.push_str(&format!("?limit={}", l));
        }
        let response = self.authenticated_request(&url).await?;
        response
            .json()
            .await
            .map_err(|e| Error::RealDebrid(e.to_string()))
    }

    /// Delete download history entry
    pub async fn delete_download(&self, download_id: &str) -> Result<()> {
        let token = self
            .get_token()
            .await
            .ok_or(Error::RealDebrid("Not authenticated".to_string()))?;
        let url = format!("{}/downloads/delete/{}", self.config.base_url, download_id);
        let response = self
            .authenticated_request(&url)
            .await?
            .method(reqwest::Method::DELETE)
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(Error::RealDebrid(format!(
                "Failed to delete download: {}",
                response.status()
            )));
        }
        Ok(())
    }

    // ========================================================================
    // Helpers
    // ========================================================================

    /// Make authenticated request
    async fn authenticated_request(&self, url: &str) -> Result<RequestBuilder> {
        let token = self
            .token
            .read()
            .await
            .clone()
            .ok_or_else(|| Error::RealDebrid("Not authenticated".to_string()))?;

        self.rate_limiter.acquire().await;
        Ok(self
            .http
            .post(url)
            .bearer_auth(token)
            .header("User-Agent", &self.http.config.user_agent))
    }

    /// Validate token by making a test request
    async fn validate_token(&self, token: &str) -> Result<()> {
        let url = format!("{}/user", self.config.base_url);
        let response = self
            .http
            .post(url)
            .bearer_auth(token)
            .header("User-Agent", &self.http.config.user_agent)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(Error::RealDebrid("Invalid token".to_string()));
        }
        Ok(())
    }

    /// Convert magnet to torrent info (for preview)
    pub async fn magnet_to_torrent_info(&self, magnet: &str) -> Result<RealDebridTorrent> {
        // Add magnet, get info, then delete
        let torrent = self.add_magnet(magnet).await?;
        let info = self.get_torrent_info(&torrent.id).await?;
        // Optionally delete if just previewing
        Ok(info)
    }

    /// Find best quality file in torrent
    pub fn find_best_file<'a>(
        torrent: &'a RealDebridTorrent,
        quality_pref: &[String],
    ) -> Option<&'a RealDebridFile> {
        let video_files: Vec<_> = torrent
            .files
            .iter()
            .filter(|f| f.selected == 1)
            .filter(|f| is_video_file(&f.path))
            .collect();

        if video_files.is_empty() {
            return None;
        }

        // Sort by quality preference
        for pref in quality_pref {
            if let Some(file) = video_files
                .iter()
                .find(|f| f.path.to_lowercase().contains(&pref.to_lowercase()))
            {
                return Some(file);
            }
        }

        // Fallback: largest file
        video_files.into_iter().max_by_key(|f| f.bytes)
    }
}

/// Check if file is video
fn is_video_file(path: &str) -> bool {
    let ext = path.split('.').last().unwrap_or("").to_lowercase();
    matches!(
        ext.as_str(),
        "mkv"
            | "mp4"
            | "avi"
            | "mov"
            | "wmv"
            | "flv"
            | "webm"
            | "m4v"
            | "ts"
            | "m3u8"
            | "mpg"
            | "mpeg"
    )
}

/// Real-Debrid hosts response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealDebridHosts {
    pub hosts: Vec<RealDebridHost>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealDebridHost {
    pub id: String,
    pub name: String,
    pub domains: Vec<String>,
}

/// Real-Debrid download history
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealDebridDownload {
    pub id: String,
    pub filename: String,
    pub filesize: i64,
    pub link: String,
    pub host: String,
    pub generated: String,
    pub download: String,
}

/// Quality preference ordering
pub fn default_quality_preference() -> Vec<String> {
    vec![
        "4K".to_string(),
        "2160p".to_string(),
        "1080p".to_string(),
        "720p".to_string(),
        "480p".to_string(),
        "HEVC".to_string(),
        "H.265".to_string(),
        "H.264".to_string(),
        "x265".to_string(),
        "x264".to_string(),
    ]
}

use crate::networking::RequestBuilder;
use base64;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_video_file() {
        assert!(is_video_file("video.mkv"));
        assert!(is_video_file("movie.mp4"));
        assert!(is_video_file("show.avi"));
        assert!(!is_video_file("document.pdf"));
        assert!(!is_video_file("image.jpg"));
    }

    #[test]
    fn test_quality_preference() {
        let prefs = default_quality_preference();
        assert!(prefs.contains(&"4K".to_string()));
        assert!(prefs.contains(&"1080p".to_string()));
    }
}
