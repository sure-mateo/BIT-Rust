//! TMDB (The Movie Database) API Client
//!
//! Provides typed access to TMDB API for movies, series, search, and configuration.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tracing::{debug, warn};

use crate::config::TmdbConfig;
use crate::error::{Error, Result};
use crate::models::*;
use crate::networking::{CachedHttpClient, HttpClient, RateLimiter};

/// TMDB API Client
pub struct TmdbClient {
    http: HttpClient,
    cached: CachedHttpClient,
    rate_limiter: RateLimiter,
    config: Arc<TmdbConfig>,
    configuration: Arc<RwLock<Option<TmdbConfiguration>>>,
}

impl TmdbClient {
    /// Create new TMDB client
    pub fn new(config: TmdbConfig, http: HttpClient) -> Result<Self> {
        if config.api_key.is_empty() {
            return Err(Error::Tmdb("TMDB API key not configured".to_string()));
        }

        let rate_limiter = RateLimiter::new(config.rate_limit_rps);
        let cached = CachedHttpClient::new(http.clone(), config.cache_ttl_secs);

        Ok(Self {
            http,
            cached,
            rate_limiter,
            config: Arc::new(config),
            configuration: Arc::new(RwLock::new(None)),
        })
    }

    /// Get configuration (cached)
    pub async fn get_configuration(&self) -> Result<TmdbConfiguration> {
        // Check cache first
        if let Some(cfg) = self.configuration.read().await.as_ref() {
            return Ok(cfg.clone());
        }

        let url = format!(
            "{}/configuration?api_key={}",
            self.config.base_url, self.config.api_key
        );
        let config: TmdbConfiguration = self
            .cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch TMDB configuration")?;

        *self.configuration.write().await = Some(config.clone());
        Ok(config)
    }

    /// Get image base URL
    pub async fn image_base_url(&self, size: &str) -> Result<String> {
        let config = self.get_configuration().await?;
        Ok(format!("{}{}{}", config.images.secure_base_url, size, ""))
    }

    /// Get poster URL
    pub async fn poster_url(&self, path: &str, size: Option<&str>) -> Result<String> {
        let size = size.unwrap_or("w500");
        let base = self.image_base_url(size).await?;
        Ok(format!("{}{}", base, path))
    }

    /// Get backdrop URL
    pub async fn backdrop_url(&self, path: &str, size: Option<&str>) -> Result<String> {
        let size = size.unwrap_or("w1280");
        let base = self.image_base_url(size).await?;
        Ok(format!("{}{}", base, path))
    }

    /// Build URL with API key and language
    fn build_url(&self, endpoint: &str, params: &[(&str, String)]) -> String {
        let mut url = format!(
            "{}{}?api_key={}",
            self.config.base_url, endpoint, self.config.api_key
        );
        url.push_str(&format!("&language={}", self.config.default_language));
        for (key, value) in params {
            url.push_str(&format!("&{}={}", key, urlencoding::encode(value)));
        }
        url
    }

    // ========================================================================
    // Movies
    // ========================================================================

    /// Get popular movies
    pub async fn popular_movies(&self, page: u32) -> Result<TmdbSearchResult<TmdbMovie>> {
        let url = self.build_url("/movie/popular", &[("page", page.to_string())]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch popular movies")
    }

    /// Get top rated movies
    pub async fn top_rated_movies(&self, page: u32) -> Result<TmdbSearchResult<TmdbMovie>> {
        let url = self.build_url("/movie/top_rated", &[("page", page.to_string())]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch top rated movies")
    }

    /// Get upcoming movies
    pub async fn upcoming_movies(&self, page: u32) -> Result<TmdbSearchResult<TmdbMovie>> {
        let url = self.build_url("/movie/upcoming", &[("page", page.to_string())]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch upcoming movies")
    }

    /// Get now playing movies
    pub async fn now_playing_movies(&self, page: u32) -> Result<TmdbSearchResult<TmdbMovie>> {
        let url = self.build_url("/movie/now_playing", &[("page", page.to_string())]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch now playing movies")
    }

    /// Get movie details
    pub async fn movie_details(
        &self,
        id: i32,
        append_to_response: Option<&str>,
    ) -> Result<TmdbMovieDetail> {
        let mut params = vec![];
        if let Some(append) = append_to_response {
            params.push(("append_to_response", append.to_string()));
        }
        let url = self.build_url(&format!("/movie/{}", id), &params);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch movie details")
    }

    /// Get movie credits
    pub async fn movie_credits(&self, id: i32) -> Result<TmdbCredits> {
        let url = self.build_url(&format!("/movie/{}/credits", id), &[]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch movie credits")
    }

    /// Get movie videos (trailers, teasers)
    pub async fn movie_videos(&self, id: i32) -> Result<TmdbVideos> {
        let url = self.build_url(&format!("/movie/{}/videos", id), &[]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch movie videos")
    }

    /// Get movie recommendations
    pub async fn movie_recommendations(
        &self,
        id: i32,
        page: u32,
    ) -> Result<TmdbSearchResult<TmdbMovie>> {
        let url = self.build_url(
            &format!("/movie/{}/recommendations", id),
            &[("page", page.to_string())],
        );
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch movie recommendations")
    }

    /// Get similar movies
    pub async fn movie_similar(&self, id: i32, page: u32) -> Result<TmdbSearchResult<TmdbMovie>> {
        let url = self.build_url(
            &format!("/movie/{}/similar", id),
            &[("page", page.to_string())],
        );
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch similar movies")
    }

    /// Get movie watch providers
    pub async fn movie_watch_providers(&self, id: i32) -> Result<TmdbWatchProviders> {
        let url = self.build_url(&format!("/movie/{}/watch/providers", id), &[]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch movie watch providers")
    }

    // ========================================================================
    // TV Series
    // ========================================================================

    /// Get popular series
    pub async fn popular_series(&self, page: u32) -> Result<TmdbSearchResult<TmdbSeries>> {
        let url = self.build_url("/tv/popular", &[("page", page.to_string())]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch popular series")
    }

    /// Get top rated series
    pub async fn top_rated_series(&self, page: u32) -> Result<TmdbSearchResult<TmdbSeries>> {
        let url = self.build_url("/tv/top_rated", &[("page", page.to_string())]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch top rated series")
    }

    /// Get on the air series
    pub async fn on_the_air_series(&self, page: u32) -> Result<TmdbSearchResult<TmdbSeries>> {
        let url = self.build_url("/tv/on_the_air", &[("page", page.to_string())]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch on the air series")
    }

    /// Get airing today series
    pub async fn airing_today_series(&self, page: u32) -> Result<TmdbSearchResult<TmdbSeries>> {
        let url = self.build_url("/tv/airing_today", &[("page", page.to_string())]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch airing today series")
    }

    /// Get series details
    pub async fn series_details(
        &self,
        id: i32,
        append_to_response: Option<&str>,
    ) -> Result<TmdbSeriesDetail> {
        let mut params = vec![];
        if let Some(append) = append_to_response {
            params.push(("append_to_response", append.to_string()));
        }
        let url = self.build_url(&format!("/tv/{}", id), &params);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch series details")
    }

    /// Get series credits
    pub async fn series_credits(&self, id: i32) -> Result<TmdbCredits> {
        let url = self.build_url(&format!("/tv/{}/credits", id), &[]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch series credits")
    }

    /// Get series videos
    pub async fn series_videos(&self, id: i32) -> Result<TmdbVideos> {
        let url = self.build_url(&format!("/tv/{}/videos", id), &[]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch series videos")
    }

    /// Get series recommendations
    pub async fn series_recommendations(
        &self,
        id: i32,
        page: u32,
    ) -> Result<TmdbSearchResult<TmdbSeries>> {
        let url = self.build_url(
            &format!("/tv/{}/recommendations", id),
            &[("page", page.to_string())],
        );
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch series recommendations")
    }

    /// Get similar series
    pub async fn series_similar(&self, id: i32, page: u32) -> Result<TmdbSearchResult<TmdbSeries>> {
        let url = self.build_url(
            &format!("/tv/{}/similar", id),
            &[("page", page.to_string())],
        );
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch similar series")
    }

    /// Get series watch providers
    pub async fn series_watch_providers(&self, id: i32) -> Result<TmdbWatchProviders> {
        let url = self.build_url(&format!("/tv/{}/watch/providers", id), &[]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch series watch providers")
    }

    /// Get season details
    pub async fn season_details(
        &self,
        series_id: i32,
        season_number: i32,
    ) -> Result<TmdbSeasonDetail> {
        let url = self.build_url(&format!("/tv/{}/season/{}", series_id, season_number), &[]);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch season details")
    }

    /// Get episode details
    pub async fn episode_details(
        &self,
        series_id: i32,
        season_number: i32,
        episode_number: i32,
    ) -> Result<TmdbEpisodeDetail> {
        let url = self.build_url(
            &format!(
                "/tv/{}/season/{}/episode/{}",
                series_id, season_number, episode_number
            ),
            &[],
        );
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch episode details")
    }

    // ========================================================================
    // Search
    // ========================================================================

    /// Multi search (movies, series, people)
    pub async fn multi_search(
        &self,
        query: &str,
        page: u32,
        include_adult: bool,
    ) -> Result<TmdbMultiSearchResult> {
        let url = self.build_url(
            "/search/multi",
            &[
                ("query", query.to_string()),
                ("page", page.to_string()),
                ("include_adult", include_adult.to_string()),
            ],
        );
        self.rate_limiter.acquire().await;
        // Don't cache search results
        let response = self.http.execute_with_retry(self.http.get(&url)).await?;
        let text = response.text().await?;
        serde_json::from_str(&text).map_err(|e| Error::Serialization(e))
    }

    /// Search movies
    pub async fn search_movies(
        &self,
        query: &str,
        page: u32,
        include_adult: bool,
    ) -> Result<TmdbSearchResult<TmdbMovie>> {
        let url = self.build_url(
            "/search/movie",
            &[
                ("query", query.to_string()),
                ("page", page.to_string()),
                ("include_adult", include_adult.to_string()),
            ],
        );
        self.rate_limiter.acquire().await;
        let response = self.http.execute_with_retry(self.http.get(&url)).await?;
        let text = response.text().await?;
        serde_json::from_str(&text).map_err(|e| Error::Serialization(e))
    }

    /// Search series
    pub async fn search_series(
        &self,
        query: &str,
        page: u32,
        include_adult: bool,
    ) -> Result<TmdbSearchResult<TmdbSeries>> {
        let url = self.build_url(
            "/search/tv",
            &[
                ("query", query.to_string()),
                ("page", page.to_string()),
                ("include_adult", include_adult.to_string()),
            ],
        );
        self.rate_limiter.acquire().await;
        let response = self.http.execute_with_retry(self.http.get(&url)).await?;
        let text = response.text().await?;
        serde_json::from_str(&text).map_err(|e| Error::Serialization(e))
    }

    // ========================================================================
    // Genres
    // ========================================================================

    /// Get movie genres
    pub async fn movie_genres(&self) -> Result<Vec<TmdbGenre>> {
        let url = self.build_url("/genre/movie/list", &[]);
        self.rate_limiter.acquire().await;
        let response: TmdbGenreList = self
            .cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch movie genres")?;
        Ok(response.genres)
    }

    /// Get TV genres
    pub async fn tv_genres(&self) -> Result<Vec<TmdbGenre>> {
        let url = self.build_url("/genre/tv/list", &[]);
        self.rate_limiter.acquire().await;
        let response: TmdbGenreList = self
            .cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch TV genres")?;
        Ok(response.genres)
    }

    // ========================================================================
    // Discover
    // ========================================================================

    /// Discover movies with filters
    pub async fn discover_movies(
        &self,
        params: &[(&str, String)],
    ) -> Result<TmdbSearchResult<TmdbMovie>> {
        let mut all_params = vec![("sort_by", "popularity.desc".to_string())];
        all_params.extend_from_slice(params);
        let url = self.build_url("/discover/movie", &all_params);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to discover movies")
    }

    /// Discover series with filters
    pub async fn discover_series(
        &self,
        params: &[(&str, String)],
    ) -> Result<TmdbSearchResult<TmdbSeries>> {
        let mut all_params = vec![("sort_by", "popularity.desc".to_string())];
        all_params.extend_from_slice(params);
        let url = self.build_url("/discover/tv", &all_params);
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to discover series")
    }

    // ========================================================================
    // Trending
    // ========================================================================

    /// Get trending (day/week)
    pub async fn trending(
        &self,
        media_type: &str,
        time_window: &str,
        page: u32,
    ) -> Result<TmdbSearchResult<TmdbMultiResult>> {
        let url = self.build_url(
            &format!("/trending/{}/{}", media_type, time_window),
            &[("page", page.to_string())],
        );
        self.rate_limiter.acquire().await;
        self.cached
            .get_cached(&url)
            .await
            .and_then(|data| serde_json::from_slice(&data).ok())
            .context("Failed to fetch trending")
    }

    // ========================================================================
    // Utilities
    // ========================================================================

    /// Clear cache
    pub fn clear_cache(&self) {
        self.cached.clear();
    }

    /// Invalidate specific URL
    pub fn invalidate(&self, url: &str) {
        self.cached.invalidate(url);
    }
}

/// TMDB credits response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbCredits {
    pub id: i32,
    pub cast: Vec<TmdbCast>,
    pub crew: Vec<TmdbCrew>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbCast {
    pub id: i32,
    pub name: String,
    pub character: String,
    pub profile_path: Option<String>,
    pub order: i32,
    pub credit_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbCrew {
    pub id: i32,
    pub name: String,
    pub job: String,
    pub department: String,
    pub profile_path: Option<String>,
    pub credit_id: String,
}

/// TMDB videos response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbVideos {
    pub id: i32,
    pub results: Vec<TmdbVideo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbVideo {
    pub id: String,
    pub key: String,
    pub name: String,
    pub site: String,
    pub size: i32,
    pub type_: String,
    pub official: bool,
    pub published_at: String,

    #[serde(rename = "type")]
    pub type_field: String,
}

/// TMDB watch providers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbWatchProviders {
    pub id: i32,
    pub results: HashMap<String, TmdbProviderRegion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbProviderRegion {
    pub link: String,
    pub flatrate: Option<Vec<TmdbProvider>>,
    pub rent: Option<Vec<TmdbProvider>>,
    pub buy: Option<Vec<TmdbProvider>>,
    pub free: Option<Vec<TmdbProvider>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbProvider {
    pub provider_id: i32,
    pub provider_name: String,
    pub logo_path: String,
    pub display_priority: i32,
}

/// TMDB season detail
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbSeasonDetail {
    pub id: i32,
    pub air_date: Option<String>,
    pub episodes: Vec<TmdbEpisode>,
    pub name: String,
    pub overview: String,
    pub poster_path: Option<String>,
    pub season_number: i32,
    pub vote_average: f64,
}

/// TMDB episode detail
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbEpisodeDetail {
    pub id: i32,
    pub air_date: Option<String>,
    pub episode_number: i32,
    pub name: String,
    pub overview: String,
    pub production_code: String,
    pub runtime: Option<i32>,
    pub season_number: i32,
    pub show_id: i32,
    pub still_path: Option<String>,
    pub vote_average: f64,
    pub vote_count: i32,
}

/// TMDB genre list response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbGenreList {
    pub genres: Vec<TmdbGenre>,
}

/// TMDB multi search result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbMultiSearchResult {
    pub page: i32,
    pub results: Vec<TmdbMultiResult>,
    pub total_pages: i32,
    pub total_results: i32,
}

/// TMDB multi result (movie, tv, person)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "media_type")]
pub enum TmdbMultiResult {
    #[serde(rename = "movie")]
    Movie(TmdbMovie),
    #[serde(rename = "tv")]
    Tv(TmdbSeries),
    #[serde(rename = "person")]
    Person(TmdbPerson),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbPerson {
    pub id: i32,
    pub name: String,
    pub profile_path: Option<String>,
    pub known_for_department: String,
    pub popularity: f64,
    pub known_for: Vec<TmdbMultiResult>,
}

use std::collections::HashMap;
use urlencoding;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TmdbConfig;

    #[test]
    fn test_build_url() {
        let config = TmdbConfig {
            api_key: "test_key".to_string(),
            base_url: "https://api.themoviedb.org/3".to_string(),
            ..Default::default()
        };
        let http =
            crate::networking::HttpClient::new(crate::config::NetworkConfig::default()).unwrap();
        let client = TmdbClient::new(config, http).unwrap();

        let url = client.build_url("/movie/popular", &[("page", "1".to_string())]);
        assert!(url.contains("api_key=test_key"));
        assert!(url.contains("page=1"));
        assert!(url.contains("language="));
    }
}
