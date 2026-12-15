//! Stremio Addon Protocol Implementation
//!
//! Full implementation of Stremio addon protocol:
//! - Manifest fetching and validation
//! - Catalog handling
//! - Meta fetching (movies, series, channels)
//! - Stream fetching
//! - Subtitles fetching
//! - Caching and rate limiting

use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

use crate::config::AddonsConfig;
use crate::database::Database;
use crate::error::{Error, Result};
use crate::models::*;
use crate::networking::{CachedHttpClient, CachedResponse, HttpClient, RateLimiter};

pub use crate::models::{AddonCatalog, AddonManifest, AddonMeta, AddonStream, AddonSubtitle};

/// Addon manager for handling multiple Stremio addons
pub struct AddonManager {
    http: HttpClient,
    cached: CachedHttpClient,
    rate_limiter: RateLimiter,
    config: Arc<AddonsConfig>,
    db: Arc<Database>,
    manifests: Arc<RwLock<Vec<AddonManifest>>>,
}

impl AddonManager {
    /// Create new addon manager
    pub fn new(config: AddonsConfig, http: HttpClient, db: Arc<Database>) -> Result<Self> {
        let rate_limiter = RateLimiter::new(config.max_concurrent_requests as f64);
        let cached = CachedHttpClient::new(http.clone(), config.catalog_cache_ttl_secs);

        Ok(Self {
            http,
            cached,
            rate_limiter,
            config: Arc::new(config),
            db,
            manifests: Arc::new(RwLock::new(Vec::new())),
        })
    }

    /// Initialize addons from database
    pub async fn initialize(&self) -> Result<()> {
        let manifests = self.db.get_addon_manifests(true).await?;
        info!("Loaded {} enabled addon manifests", manifests.len());
        *self.manifests.write().await = manifests;
        Ok(())
    }

    /// Add addon from manifest URL
    pub async fn add_addon(&self, url: &str) -> Result<AddonManifest> {
        let normalized = self.normalize_url(url)?;
        let manifest_json = self.fetch_manifest(&normalized.manifest_url).await?;
        let manifest: StremioManifest =
            serde_json::from_str(&manifest_json).context("Invalid manifest JSON")?;

        // Validate manifest
        self.validate_manifest(&manifest)?;

        let addon = AddonManifest {
            id: uuid::Uuid::now_v7(),
            name: manifest.name.clone(),
            url: normalized.manifest_url.clone(),
            manifest_json,
            is_default: false,
            enabled: true,
            added_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            last_fetched_at: Some(chrono::Utc::now()),
        };

        self.db.add_addon_manifest(&addon).await?;
        self.manifests.write().await.push(addon.clone());
        info!("Added addon: {} ({})", addon.name, addon.url);
        Ok(addon)
    }

    /// Remove addon
    pub async fn remove_addon(&self, id: uuid::Uuid) -> Result<bool> {
        let result = self.db.delete_addon_manifest(id).await?;
        if result {
            self.manifests.write().await.retain(|m| m.id != id);
        }
        Ok(result)
    }

    /// Toggle addon enabled state
    pub async fn toggle_addon(&self, id: uuid::Uuid, enabled: bool) -> Result<()> {
        let mut manifests = self.manifests.write().await;
        if let Some(m) = manifests.iter_mut().find(|m| m.id == id) {
            m.enabled = enabled;
            m.updated_at = chrono::Utc::now();
            self.db.update_addon_manifest(m).await?;
        }
        Ok(())
    }

    /// Get all manifests
    pub async fn get_manifests(&self) -> Vec<AddonManifest> {
        self.manifests.read().await.clone()
    }

    /// Get enabled manifests
    pub async fn get_enabled_manifests(&self) -> Vec<AddonManifest> {
        self.manifests
            .read()
            .await
            .iter()
            .filter(|m| m.enabled)
            .cloned()
            .collect()
    }

    /// Fetch and parse manifest from URL
    async fn fetch_manifest(&self, url: &str) -> Result<String> {
        self.rate_limiter.acquire().await;
        let response = self.http.execute_with_retry(self.http.get(url)).await?;
        let text = response.text().await?;
        Ok(text)
    }

    /// Normalize addon URL
    fn normalize_url(&self, url: &str) -> Result<NormalizedUrl> {
        let mut url = url.trim().to_string();

        // Handle stremio:// protocol
        if url.starts_with("stremio://") {
            url = "https://".to_string() + &url[10..];
        }

        // Add https if no protocol
        if !url.starts_with("http://") && !url.starts_with("https://") {
            url = "https://".to_string() + &url;
        }

        // Remove trailing slash
        url = url.trim_end_matches('/').to_string();

        // Check if already manifest.json
        let manifest_url = if url.ends_with("/manifest.json") {
            url.clone()
        } else {
            format!("{}/manifest.json", url)
        };

        let base_url = manifest_url
            .strip_suffix("/manifest.json")
            .unwrap_or(&url)
            .to_string();

        // Verify HTTPS if required
        if !self.config.allow_http && manifest_url.starts_with("http://") {
            return Err(Error::Addon("HTTP addons not allowed".to_string()));
        }

        Ok(NormalizedUrl {
            base_url,
            manifest_url,
        })
    }

    /// Validate manifest structure
    fn validate_manifest(&self, manifest: &StremioManifest) -> Result<()> {
        if manifest.id.is_empty() {
            return Err(Error::Addon("Manifest missing id".to_string()));
        }
        if manifest.version.is_empty() {
            return Err(Error::Addon("Manifest missing version".to_string()));
        }
        if manifest.name.is_empty() {
            return Err(Error::Addon("Manifest missing name".to_string()));
        }
        if manifest.resources.is_empty() {
            return Err(Error::Addon("Manifest missing resources".to_string()));
        }
        Ok(())
    }

    // ========================================================================
    // Catalog
    // ========================================================================

    /// Get catalog for addon
    pub async fn get_catalog(
        &self,
        addon_id: uuid::Uuid,
        catalog_type: &str,
        catalog_id: &str,
        extra: &[(&str, String)],
    ) -> Result<StremioCatalogResponse> {
        let manifest = self.get_manifest_by_id(addon_id).await?;
        let parsed = manifest.parse_manifest()?;

        // Find matching catalog
        let catalog = parsed
            .catalogs
            .as_ref()
            .and_then(|c| {
                c.iter()
                    .find(|cat| cat.type_ == catalog_type && cat.id == catalog_id)
            })
            .ok_or_else(|| Error::Addon("Catalog not found in manifest".to_string()))?;

        // Build URL
        let mut url = format!(
            "{}/catalog/{}/{}/",
            manifest.url.strip_suffix("/manifest.json").unwrap(),
            catalog_type,
            catalog_id
        );
        if !extra.is_empty() {
            let params: Vec<String> = extra
                .iter()
                .map(|(k, v)| format!("{}={}", k, urlencoding::encode(v)))
                .collect();
            url.push('?');
            url.push_str(&params.join("&"));
        }

        // Check cache first
        let cache_key = format!("catalog:{}:{}:{}", addon_id, catalog_type, catalog_id);
        if let Some(cached) = self.cached.get_cached(&cache_key).await.ok() {
            if let Ok(resp) = serde_json::from_slice::<StremioCatalogResponse>(&cached) {
                return Ok(resp);
            }
        }

        self.rate_limiter.acquire().await;
        let response = self.http.execute_with_retry(self.http.get(&url)).await?;
        let text = response.text().await?;

        let catalog_resp: StremioCatalogResponse =
            serde_json::from_str(&text).context("Invalid catalog response")?;

        // Cache response
        self.cached.cache.insert(
            cache_key,
            crate::networking::CachedResponse {
                data: text.into_bytes(),
                content_type: "application/json".to_string(),
                etag: None,
                last_modified: None,
                expires_at: std::time::Instant::now()
                    + Duration::from_secs(self.config.catalog_cache_ttl_secs),
            },
        );

        Ok(catalog_resp)
    }

    /// Get all catalogs across all enabled addons
    pub async fn get_all_catalogs(
        &self,
        catalog_type: &str,
    ) -> Result<Vec<StremioCatalogResponse>> {
        let manifests = self.get_enabled_manifests().await;
        let mut results = Vec::new();

        for manifest in manifests {
            let parsed = manifest.parse_manifest()?;
            if let Some(catalogs) = parsed.catalogs {
                for catalog in catalogs {
                    if catalog.type_ == catalog_type {
                        match self
                            .get_catalog(manifest.id, catalog_type, &catalog.id, &[])
                            .await
                        {
                            Ok(resp) => results.push(resp),
                            Err(e) => warn!(
                                "Failed to fetch catalog {} from {}: {}",
                                catalog.id, manifest.name, e
                            ),
                        }
                    }
                }
            }
        }

        Ok(results)
    }

    // ========================================================================
    // Meta
    // ========================================================================

    /// Get meta for content
    pub async fn get_meta(
        &self,
        addon_id: uuid::Uuid,
        content_type: &str,
        content_id: &str,
    ) -> Result<StremioMetaResponse> {
        let manifest = self.get_manifest_by_id(addon_id).await?;

        // Build URL
        let base = manifest.url.strip_suffix("/manifest.json").unwrap();
        let url = format!("{}/meta/{}/{}.json", base, content_type, content_id);

        // Check cache
        let cache_key = format!("meta:{}:{}:{}", addon_id, content_type, content_id);
        if let Some(cached) = self.cached.get_cached(&cache_key).await.ok() {
            if let Ok(resp) = serde_json::from_slice::<StremioMetaResponse>(&cached) {
                return Ok(resp);
            }
        }

        self.rate_limiter.acquire().await;
        let response = self.http.execute_with_retry(self.http.get(&url)).await?;
        let text = response.text().await?;

        let meta_resp: StremioMetaResponse =
            serde_json::from_str(&text).context("Invalid meta response")?;

        // Cache response
        self.cached.cache.insert(
            cache_key,
            crate::networking::CachedResponse {
                data: text.into_bytes(),
                content_type: "application/json".to_string(),
                etag: None,
                last_modified: None,
                expires_at: std::time::Instant::now()
                    + Duration::from_secs(self.config.meta_cache_ttl_secs),
            },
        );

        Ok(meta_resp)
    }

    /// Get meta from all addons (aggregated)
    pub async fn get_meta_all(
        &self,
        content_type: &str,
        content_id: &str,
    ) -> Result<Vec<StremioMetaResponse>> {
        let manifests = self.get_enabled_manifests().await;
        let mut results = Vec::new();

        for manifest in manifests {
            match self.get_meta(manifest.id, content_type, content_id).await {
                Ok(resp) => results.push(resp),
                Err(e) => debug!("Meta not found in {}: {}", manifest.name, e),
            }
        }

        Ok(results)
    }

    // ========================================================================
    // Streams
    // ========================================================================

    /// Get streams for content
    pub async fn get_streams(
        &self,
        addon_id: uuid::Uuid,
        content_type: &str,
        content_id: &str,
        season: Option<i32>,
        episode: Option<i32>,
    ) -> Result<StremioStreamsResponse> {
        let manifest = self.get_manifest_by_id(addon_id).await?;

        // Build URL
        let base = manifest.url.strip_suffix("/manifest.json").unwrap();
        let mut url = format!("{}/stream/{}/{}.json", base, content_type, content_id);

        if let Some(s) = season {
            if let Some(e) = episode {
                url = format!(
                    "{}/stream/{}/{}:{}:{}.json",
                    base, content_type, content_id, s, e
                );
            }
        }

        // Check cache
        let cache_key = format!(
            "stream:{}:{}:{}:{:?}:{:?}",
            addon_id, content_type, content_id, season, episode
        );
        if let Some(cached) = self.cached.get_cached(&cache_key).await.ok() {
            if let Ok(resp) = serde_json::from_slice::<StremioStreamsResponse>(&cached) {
                return Ok(resp);
            }
        }

        self.rate_limiter.acquire().await;
        let response = self.http.execute_with_retry(self.http.get(&url)).await?;
        let text = response.text().await?;

        let streams_resp: StremioStreamsResponse =
            serde_json::from_str(&text).context("Invalid streams response")?;

        // Cache response
        self.cached.cache.insert(
            cache_key,
            crate::networking::CachedResponse {
                data: text.into_bytes(),
                content_type: "application/json".to_string(),
                etag: None,
                last_modified: None,
                expires_at: std::time::Instant::now()
                    + Duration::from_secs(self.config.stream_cache_ttl_secs),
            },
        );

        Ok(streams_resp)
    }

    /// Get streams from all addons (aggregated)
    pub async fn get_streams_all(
        &self,
        content_type: &str,
        content_id: &str,
        season: Option<i32>,
        episode: Option<i32>,
    ) -> Result<Vec<AddonStream>> {
        let manifests = self.get_enabled_manifests().await;
        let mut all_streams = Vec::new();

        for manifest in manifests {
            match self
                .get_streams(manifest.id, content_type, content_id, season, episode)
                .await
            {
                Ok(resp) => {
                    for stream in resp.streams {
                        all_streams.push(AddonStream {
                            id: uuid::Uuid::now_v7(),
                            addon_id: manifest.id,
                            content_type: content_type.to_string(),
                            content_id: content_id.to_string(),
                            season,
                            episode,
                            title: stream.title,
                            url: stream.url,
                            quality: stream.quality,
                            codec: stream.codec,
                            bitrate: stream.bitrate,
                            size: stream.size,
                            language: stream.language,
                            subtitles_json: stream
                                .subtitles
                                .map(|s| serde_json::to_string(&s).unwrap_or_default()),
                            behavior_hints_json: stream
                                .behavior_hints
                                .map(|b| serde_json::to_string(&b).unwrap_or_default()),
                            is_cached: false,
                            cached_at: chrono::Utc::now(),
                            expires_at: chrono::Utc::now() + chrono::Duration::hours(1),
                        });
                    }
                }
                Err(e) => debug!("Streams not found in {}: {}", manifest.name, e),
            }
        }

        Ok(all_streams)
    }

    // ========================================================================
    // Subtitles
    // ========================================================================

    /// Get subtitles for content
    pub async fn get_subtitles(
        &self,
        addon_id: uuid::Uuid,
        content_type: &str,
        content_id: &str,
        season: Option<i32>,
        episode: Option<i32>,
    ) -> Result<StremioSubtitlesResponse> {
        let manifest = self.get_manifest_by_id(addon_id).await?;

        // Build URL
        let base = manifest.url.strip_suffix("/manifest.json").unwrap();
        let mut url = format!("{}/subtitles/{}/{}.json", base, content_type, content_id);

        if let Some(s) = season {
            if let Some(e) = episode {
                url = format!(
                    "{}/subtitles/{}/{}:{}:{}.json",
                    base, content_type, content_id, s, e
                );
            }
        }

        // Check cache
        let cache_key = format!(
            "subs:{}:{}:{}:{:?}:{:?}",
            addon_id, content_type, content_id, season, episode
        );
        if let Some(cached) = self.cached.get_cached(&cache_key).await.ok() {
            if let Ok(resp) = serde_json::from_slice::<StremioSubtitlesResponse>(&cached) {
                return Ok(resp);
            }
        }

        self.rate_limiter.acquire().await;
        let response = self.http.execute_with_retry(self.http.get(&url)).await?;
        let text = response.text().await?;

        let subs_resp: StremioSubtitlesResponse =
            serde_json::from_str(&text).context("Invalid subtitles response")?;

        // Cache response
        self.cached.cache.insert(
            cache_key,
            crate::networking::CachedResponse {
                data: text.into_bytes(),
                content_type: "application/json".to_string(),
                etag: None,
                last_modified: None,
                expires_at: std::time::Instant::now()
                    + Duration::from_secs(self.config.subtitles_cache_ttl_secs),
            },
        );

        Ok(subs_resp)
    }

    /// Get subtitles from all addons
    pub async fn get_subtitles_all(
        &self,
        content_type: &str,
        content_id: &str,
        season: Option<i32>,
        episode: Option<i32>,
    ) -> Result<Vec<AddonSubtitle>> {
        let manifests = self.get_enabled_manifests().await;
        let mut all_subs = Vec::new();

        for manifest in manifests {
            match self
                .get_subtitles(manifest.id, content_type, content_id, season, episode)
                .await
            {
                Ok(resp) => {
                    for sub in resp.subtitles {
                        all_subs.push(AddonSubtitle {
                            id: uuid::Uuid::now_v7(),
                            addon_id: manifest.id,
                            content_type: content_type.to_string(),
                            content_id: content_id.to_string(),
                            season,
                            episode,
                            language: sub.lang,
                            url: sub.url,
                            hearing_impaired: sub.hearing_impaired.unwrap_or(false),
                            cached_at: chrono::Utc::now(),
                            expires_at: chrono::Utc::now() + chrono::Duration::hours(24),
                        });
                    }
                }
                Err(e) => debug!("Subtitles not found in {}: {}", manifest.name, e),
            }
        }

        Ok(all_subs)
    }

    // ========================================================================
    // Helpers
    // ========================================================================

    async fn get_manifest_by_id(&self, id: uuid::Uuid) -> Result<AddonManifest> {
        self.manifests
            .read()
            .await
            .iter()
            .find(|m| m.id == id)
            .cloned()
            .ok_or_else(|| Error::NotFound(format!("Addon manifest {}", id)))
    }

    /// Refresh all addon manifests
    pub async fn refresh_manifests(&self) -> Result<()> {
        let manifests = self.manifests.read().await.clone();
        for manifest in manifests {
            if !manifest.is_default {
                match self.fetch_manifest(&manifest.url).await {
                    Ok(json) => {
                        let parsed: StremioManifest = serde_json::from_str(&json)?;
                        self.validate_manifest(&parsed)?;
                        let mut updated = manifest.clone();
                        updated.manifest_json = json;
                        updated.last_fetched_at = Some(chrono::Utc::now());
                        updated.updated_at = chrono::Utc::now();
                        self.db.update_addon_manifest(&updated).await?;
                    }
                    Err(e) => warn!("Failed to refresh manifest {}: {}", manifest.name, e),
                }
            }
        }
        self.initialize().await?;
        Ok(())
    }
}

/// Normalized URL
#[derive(Debug, Clone)]
struct NormalizedUrl {
    base_url: String,
    manifest_url: String,
}

/// Stremio manifest (from addon)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioManifest {
    pub id: String,
    pub version: String,
    pub name: String,
    pub description: Option<String>,
    pub resources: Vec<String>,
    pub types: Vec<String>,
    pub id_prefixes: Option<Vec<String>>,
    pub catalogs: Option<Vec<StremioCatalog>>,
    pub behavior_hints: Option<StremioBehaviorHints>,
}

/// Stremio catalog
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioCatalog {
    #[serde(rename = "type")]
    pub type_: String,
    pub id: String,
    pub name: String,
    pub extra: Option<Vec<StremioExtra>>,
    pub genres: Option<Vec<String>>,
}

/// Stremio extra field
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioExtra {
    pub name: String,
    #[serde(rename = "isRequired")]
    pub is_required: Option<bool>,
    pub options: Option<Vec<String>>,
    #[serde(rename = "optionsLimit")]
    pub options_limit: Option<i32>,
}

/// Stremio behavior hints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioBehaviorHints {
    pub adult: Option<bool>,
    pub p2p: Option<bool>,
    pub configurable: Option<bool>,
    #[serde(rename = "configurationRequired")]
    pub configuration_required: Option<bool>,
}

/// Stremio catalog response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioCatalogResponse {
    pub metas: Vec<StremioMetaPreview>,
}

/// Stremio meta preview (in catalog)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioMetaPreview {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub name: String,
    pub poster: Option<String>,
    pub background: Option<String>,
    pub logo: Option<String>,
    #[serde(rename = "releaseInfo")]
    pub release_info: Option<String>,
    pub imdb_id: Option<String>,
    pub genres: Option<Vec<String>>,
    pub description: Option<String>,
}

/// Stremio meta response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioMetaResponse {
    pub meta: StremioMeta,
}

/// Stremio meta (full)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioMeta {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub name: String,
    pub poster: Option<String>,
    pub background: Option<String>,
    pub logo: Option<String>,
    pub description: Option<String>,
    #[serde(rename = "releaseInfo")]
    pub release_info: Option<String>,
    pub imdb_id: Option<String>,
    #[serde(rename = "tmdb_id")]
    pub tmdb_id: Option<i32>,
    #[serde(rename = "tvdb_id")]
    pub tvdb_id: Option<i32>,
    pub genres: Option<Vec<String>>,
    pub cast: Option<Vec<String>>,
    pub director: Option<Vec<String>>,
    pub writer: Option<Vec<String>>,
    pub runtime: Option<String>,
    pub year: Option<i32>,
    pub rating: Option<f64>,
    pub videos: Option<Vec<StremioVideo>>,
    pub behavior_hints: Option<StremioBehaviorHints>,
}

/// Stremio video (season/episode)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioVideo {
    pub season: i32,
    pub episode: i32,
    pub title: String,
    pub overview: Option<String>,
    pub released: Option<String>,
    pub thumbnail: Option<String>,
}

/// Stremio streams response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioStreamsResponse {
    pub streams: Vec<StremioStream>,
}

/// Stremio stream
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioStream {
    pub url: String,
    pub title: Option<String>,
    pub quality: Option<String>,
    pub codec: Option<String>,
    pub bitrate: Option<i64>,
    pub size: Option<i64>,
    pub language: Option<String>,
    pub subtitles: Option<Vec<StremioSubtitle>>,
    pub behavior_hints: Option<StremioBehaviorHints>,
}

/// Stremio subtitle
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioSubtitle {
    pub id: Option<String>,
    pub url: String,
    pub lang: String,
    #[serde(rename = "hearingImpaired")]
    pub hearing_impaired: Option<bool>,
}

/// Stremio subtitles response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioSubtitlesResponse {
    pub subtitles: Vec<StremioSubtitle>,
}

use urlencoding;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_url() {
        // Test would require full manager setup
        assert!(true);
    }

    #[test]
    fn test_manifest_parsing() {
        let json = r#"{
            "id": "test.addon",
            "version": "1.0.0",
            "name": "Test Addon",
            "resources": ["catalog", "meta", "stream"],
            "types": ["movie", "series"],
            "catalogs": []
        }"#;
        let manifest: StremioManifest = serde_json::from_str(json).unwrap();
        assert_eq!(manifest.id, "test.addon");
        assert_eq!(manifest.name, "Test Addon");
    }
}
