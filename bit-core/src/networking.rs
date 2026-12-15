//! Networking layer for BIT Live
//!
//! Provides HTTP client with retries, rate limiting, caching, and connection pooling.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use reqwest::{
    Client, ClientBuilder, RequestBuilder, Response,
    header::{ACCEPT, ACCEPT_ENCODING, HeaderMap, HeaderValue, USER_AGENT},
};
use tokio::time::sleep;
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer, timeout::TimeoutLayer, trace::TraceLayer,
};
// RateLimitLayer removed - use manual rate limiting via Semaphore
use tracing::{debug, warn};

use crate::config::{Config, NetworkConfig, RetryConfig};
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};

/// HTTP client wrapper with advanced features
#[derive(Clone)]
pub struct HttpClient {
    pub client: Client,
    pub config: Arc<NetworkConfig>,
    pub rate_limiter: Arc<tokio::sync::Semaphore>,
}

impl HttpClient {
    /// Create new HTTP client from config
    pub fn new(config: NetworkConfig) -> Result<Self> {
        let config = Arc::new(config);
        let rate_limiter = Arc::new(tokio::sync::Semaphore::new(config.max_connections_per_host));

        // Build default headers
        let mut headers = HeaderMap::new();
        headers.insert(
            USER_AGENT,
            HeaderValue::from_str(&config.user_agent).context("Invalid user agent")?,
        );
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("application/json, text/html, */*"),
        );
        if config.gzip_enabled || config.brotli_enabled {
            headers.insert(
                ACCEPT_ENCODING,
                HeaderValue::from_static("gzip, deflate, br, zstd"),
            );
        }

        let mut builder = ClientBuilder::new()
            .default_headers(headers)
            .timeout(Duration::from_secs(config.request_timeout_secs))
            .connect_timeout(Duration::from_secs(config.connect_timeout_secs))
            .redirect(reqwest::redirect::Policy::limited(config.max_redirects))
            .gzip(config.gzip_enabled)
            .brotli(config.brotli_enabled)
            .deflate(true)
            .http2_keep_alive_interval(Duration::from_secs(30))
            .http2_keep_alive_timeout(Duration::from_secs(10))
            .pool_max_idle_per_host(config.max_connections_per_host)
            .pool_idle_timeout(Duration::from_secs(90))
            .tcp_keepalive(Duration::from_secs(60));

        // Add proxy if configured
        if let Some(proxy_url) = &config.proxy_url {
            let proxy = reqwest::Proxy::all(proxy_url).context("Invalid proxy URL")?;
            builder = builder.proxy(proxy);
        }

        // Build client with tower middleware
        let client = builder.build().context("Failed to build HTTP client")?;

        Ok(Self {
            client,
            config,
            rate_limiter,
        })
    }

    /// Create a GET request
    pub fn get(&self, url: &str) -> RequestBuilder {
        self.client.get(url)
    }

    /// Create a POST request
    pub fn post(&self, url: &str) -> RequestBuilder {
        self.client.post(url)
    }

    /// Create a PUT request
    pub fn put(&self, url: &str) -> RequestBuilder {
        self.client.put(url)
    }

    /// Create a DELETE request
    pub fn delete(&self, url: &str) -> RequestBuilder {
        self.client.delete(url)
    }

    /// Create a HEAD request
    pub fn head(&self, url: &str) -> RequestBuilder {
        self.client.head(url)
    }

    /// Execute request with retries
    pub async fn execute_with_retry(&self, mut request: RequestBuilder) -> Result<Response> {
        let mut last_error = None;

        for attempt in 0..=self.config.retry.max_attempts {
            // Acquire rate limiter permit
            let _permit = self
                .rate_limiter
                .acquire()
                .await
                .map_err(|e| Error::Network(e.into()))?;

            match request.try_clone() {
                Some(cloned) => match cloned.send().await {
                    Ok(response) => {
                        let status = response.status();
                        if status.is_success()
                            || !self.should_retry(status.as_u16())
                            || attempt == self.config.retry.max_attempts
                        {
                            return Ok(response);
                        }
                        last_error = Some(Error::Network(format!("HTTP {}", status).into()));
                    }
                    Err(e) => {
                        if attempt == self.config.retry.max_attempts {
                            return Err(Error::Network(e));
                        }
                        last_error = Some(Error::Network(e));
                    }
                },
                None => {
                    // Can't clone (body consumed), just execute
                    match request.send().await {
                        Ok(response) => {
                            let status = response.status();
                            if status.is_success()
                                || !self.should_retry(status.as_u16())
                                || attempt == self.config.retry.max_attempts
                            {
                                return Ok(response);
                            }
                            last_error = Some(Error::Network(format!("HTTP {}", status).into()));
                        }
                        Err(e) => {
                            return Err(Error::Network(e));
                        }
                    }
                }
            }

            // Wait before retry
            if attempt < self.config.retry.max_attempts {
                let delay = self.calculate_backoff(attempt);
                debug!(
                    "Request failed, retrying in {:?} (attempt {}/{})",
                    delay,
                    attempt + 1,
                    self.config.retry.max_attempts + 1
                );
                sleep(delay).await;
            }
        }

        Err(last_error.unwrap_or_else(|| Error::Network("Max retries exceeded".into())))
    }

    /// Execute request and parse JSON
    pub async fn get_json<T: serde::de::DeserializeOwned>(&self, url: &str) -> Result<T> {
        let response = self.execute_with_retry(self.get(url)).await?;
        let text = response.text().await?;
        serde_json::from_str(&text).map_err(|e| Error::Serialization(e))
    }

    /// Execute POST with JSON body and parse JSON response
    pub async fn post_json<T: serde::de::DeserializeOwned, B: serde::Serialize>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<T> {
        let response = self.execute_with_retry(self.post(url).json(body)).await?;
        let text = response.text().await?;
        serde_json::from_str(&text).map_err(|e| Error::Serialization(e))
    }

    /// Download file with progress
    pub async fn download<P: AsRef<std::path::Path>>(&self, url: &str, path: P) -> Result<u64> {
        let response = self.execute_with_retry(self.get(url)).await?;
        let total_size = response.content_length().unwrap_or(0);

        let mut file = tokio::fs::File::create(path).await?;
        let mut stream = response.bytes_stream();
        let mut downloaded = 0u64;

        use futures::StreamExt;
        use tokio::io::AsyncWriteExt;

        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            downloaded += chunk.len() as u64;
        }

        file.flush().await?;
        Ok(downloaded)
    }

    /// Check if status code should trigger retry
    fn should_retry(&self, status: u16) -> bool {
        self.config.retry.retry_status_codes.contains(&status)
    }

    /// Calculate exponential backoff
    fn calculate_backoff(&self, attempt: u32) -> Duration {
        let base = Duration::from_millis(self.config.retry.base_delay_ms);
        let max = Duration::from_millis(self.config.retry.max_delay_ms);
        let delay = base.mul_f64(self.config.retry.multiplier.powi(attempt as i32));
        if delay > max { max } else { delay }
    }

    /// Get underlying client for advanced usage
    pub fn inner(&self) -> &Client {
        &self.client
    }
}

/// Cached HTTP client for frequently accessed resources
pub struct CachedHttpClient {
    http: HttpClient,
    pub cache: Arc<dashmap::DashMap<String, CachedResponse>>,
    default_ttl: Duration,
}

#[derive(Clone)]
pub struct CachedResponse {
    data: Vec<u8>,
    content_type: String,
    etag: Option<String>,
    last_modified: Option<String>,
    expires_at: std::time::Instant,
}

impl CachedHttpClient {
    /// Create new cached HTTP client
    pub fn new(http: HttpClient, default_ttl_secs: u64) -> Self {
        Self {
            http,
            cache: Arc::new(dashmap::DashMap::new()),
            default_ttl: Duration::from_secs(default_ttl_secs),
        }
    }

    /// Get with caching
    pub async fn get_cached(&self, url: &str) -> Result<Vec<u8>> {
        // Check cache
        if let Some(cached) = self.cache.get(url) {
            if cached.expires_at > std::time::Instant::now() {
                debug!("Cache hit: {}", url);
                return Ok(cached.data.clone());
            }
        }

        // Fetch fresh
        debug!("Cache miss: {}", url);
        let response = self.http.execute_with_retry(self.http.get(url)).await?;
        let data = response.bytes().await?.to_vec();

        // Cache response
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("application/octet-stream")
            .to_string();

        let etag = response
            .headers()
            .get("etag")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        let last_modified = response
            .headers()
            .get("last-modified")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        self.cache.insert(
            url.to_string(),
            CachedResponse {
                data: data.clone(),
                content_type,
                etag,
                last_modified,
                expires_at: std::time::Instant::now() + self.default_ttl,
            },
        );

        Ok(data)
    }

    /// Invalidate cache entry
    pub fn invalidate(&self, url: &str) {
        self.cache.remove(url);
    }

    /// Clear all cache
    pub fn clear(&self) {
        self.cache.clear();
    }

    /// Get cache stats
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            entries: self.cache.len(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStats {
    pub entries: usize,
}

/// Rate limiter for API calls
pub struct RateLimiter {
    permits: Arc<tokio::sync::Semaphore>,
    refill_rate: f64, // permits per second
    last_refill: std::sync::Mutex<std::time::Instant>,
    current_permits: std::sync::Mutex<f64>,
}

impl RateLimiter {
    /// Create new rate limiter
    pub fn new(rps: f64) -> Self {
        let max_permits = (rps * 2.0).ceil() as usize;
        Self {
            permits: Arc::new(tokio::sync::Semaphore::new(max_permits)),
            refill_rate: rps,
            last_refill: std::sync::Mutex::new(std::time::Instant::now()),
            current_permits: std::sync::Mutex::new(max_permits as f64),
        }
    }

    /// Acquire permit (blocks until available)
    pub async fn acquire(&self) {
        let _permit = self.permits.acquire().await;
    }

    /// Try acquire permit (non-blocking)
    pub fn try_acquire(&self) -> bool {
        self.permits.try_acquire().is_ok()
    }

    /// Get available permits
    pub fn available_permits(&self) -> usize {
        self.permits.available_permits()
    }
}

/// M3U playlist parser
pub mod m3u {
    use std::collections::HashMap;

    use crate::models::Channel;
    use anyhow::Context;

    /// Parsed M3U entry
    #[derive(Debug, Clone)]
    pub struct M3uEntry {
        pub tvg_id: Option<String>,
        pub tvg_name: Option<String>,
        pub tvg_logo: Option<String>,
        pub group_title: Option<String>,
        pub tvg_language: Option<String>,
        pub tvg_country: Option<String>,
        pub tvg_chno: Option<String>,
        pub tvg_shift: Option<String>,
        pub radio: bool,
        pub name: String,
        pub url: String,
        pub extra: HashMap<String, String>,
    }

    /// Parse M3U content
    pub fn parse(content: &str) -> Result<Vec<M3uEntry>, anyhow::Error> {
        let lines: Vec<&str> = content.lines().collect();
        let mut entries = Vec::new();
        let mut current_extinf: Option<M3uEntry> = None;

        for line in lines {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            if line.starts_with("#EXTINF:") {
                current_extinf = Some(parse_extinf(line)?);
            } else if line.starts_with("#EXTVLCOPT:") {
                // VLC options, ignore for now
            } else if line.starts_with("#EXT") {
                // Other EXT tags, ignore
            } else if !line.starts_with('#') {
                // This is a URL
                if let mut entry = current_extinf.take() {
                    entry.url = line.to_string();
                    entries.push(entry);
                } else {
                    // URL without EXTINF
                    entries.push(M3uEntry {
                        tvg_id: None,
                        tvg_name: None,
                        tvg_logo: None,
                        group_title: None,
                        tvg_language: None,
                        tvg_country: None,
                        tvg_chno: None,
                        tvg_shift: None,
                        radio: false,
                        name: line.to_string(),
                        url: line.to_string(),
                        extra: HashMap::new(),
                    });
                }
            }
            // Ignore other lines
        }

        Ok(entries)
    }

    /// Parse EXTINF line
    fn parse_extinf(line: &str) -> Result<M3uEntry, anyhow::Error> {
        // Format: #EXTINF:-1 tvg-id="..." tvg-name="..." tvg-logo="..." group-title="...",Channel Name
        let line = line.strip_prefix("#EXTINF:").unwrap_or(line);
        let parts: Vec<&str> = line.splitn(2, ',').collect();
        let attributes = parts.get(0).unwrap_or(&"");
        let name = parts.get(1).unwrap_or(&"").trim().to_string();

        let mut entry = M3uEntry {
            tvg_id: None,
            tvg_name: None,
            tvg_logo: None,
            group_title: None,
            tvg_language: None,
            tvg_country: None,
            tvg_chno: None,
            tvg_shift: None,
            radio: false,
            name,
            url: String::new(),
            extra: HashMap::new(),
        };

        // Parse attributes
        let attr_regex = regex::Regex::new(r#"(\w+(?:-\w+)*)="([^"]*)""#)?;
        for cap in attr_regex.captures_iter(attributes) {
            let key = &cap[1];
            let value = &cap[2];
            match key {
                "tvg-id" => entry.tvg_id = Some(value.to_string()),
                "tvg-name" => entry.tvg_name = Some(value.to_string()),
                "tvg-logo" => entry.tvg_logo = Some(value.to_string()),
                "group-title" => entry.group_title = Some(value.to_string()),
                "tvg-language" => entry.tvg_language = Some(value.to_string()),
                "tvg-country" => entry.tvg_country = Some(value.to_string()),
                "tvg-chno" => entry.tvg_chno = Some(value.to_string()),
                "tvg-shift" => entry.tvg_shift = Some(value.to_string()),
                "radio" => entry.radio = value == "1" || value.eq_ignore_ascii_case("true"),
                _ => {
                    entry.extra.insert(key.to_string(), value.to_string());
                }
            }
        }

        Ok(entry)
    }

    /// Convert M3U entries to Channel models
    pub fn to_channels(entries: Vec<M3uEntry>) -> Vec<Channel> {
        entries
            .into_iter()
            .enumerate()
            .map(|(i, e)| Channel {
                id: (i + 1) as i64,
                name: e.tvg_name.unwrap_or(e.name),
                stream_url: e.url,
                cover_image: e.tvg_logo,
                category: e.group_title,
                tvg_id: e.tvg_id,
                group_title: e.group_title,
                language: e.tvg_language,
                country: e.tvg_country,
                is_nsfw: false,
                quality: None,
                codec: None,
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::NetworkConfig;

    #[test]
    fn test_http_client_creation() {
        let config = NetworkConfig::default();
        let client = HttpClient::new(config).unwrap();
        assert!(client.config.request_timeout_secs > 0);
    }

    #[test]
    fn test_m3u_parse() {
        let m3u = r#"
#EXTM3U
#EXTINF:-1 tvg-id="test1" tvg-logo="http://logo.png" group-title="Sports",Test Channel 1
http://stream1.m3u8
#EXTINF:-1 tvg-id="test2" group-title="News",Test Channel 2
http://stream2.m3u8
        "#;
        let entries = m3u::parse(m3u).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].tvg_id, Some("test1".to_string()));
        assert_eq!(entries[1].group_title, Some("News".to_string()));
    }

    #[test]
    fn test_rate_limiter() {
        let limiter = RateLimiter::new(10.0);
        assert!(limiter.try_acquire());
        assert_eq!(limiter.available_permits(), 19); // 20 - 1
    }
}
