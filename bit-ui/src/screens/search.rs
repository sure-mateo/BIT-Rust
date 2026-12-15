//! Search Screen

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use crate::{AppState, NavigationTarget, callbacks};
use bit_core::{Config, Database, models::*};

/// Search screen
pub struct SearchScreen {
    pub app_state: Arc<tokio::sync::RwLock<AppState>>,
    pub theme: Arc<ThemeManager>,
    pub db: Arc<Database>,
    pub config: Arc<Config>,
    pub tmdb_client: Arc<bit_core::TmdbClient>,
    pub addon_manager: Arc<bit_core::addons::AddonManager>,
}

impl SearchScreen {
    /// Create new search screen
    pub fn new(
        app_state: Arc<tokio::sync::RwLock<AppState>>,
        theme: Arc<ThemeManager>,
        db: Arc<Database>,
        config: Arc<Config>,
        tmdb_client: Arc<bit_core::TmdbClient>,
        addon_manager: Arc<bit_core::addons::AddonManager>,
    ) -> Self {
        Self {
            app_state,
            theme,
            db,
            config,
            tmdb_client,
            addon_manager,
        }
    }

    /// Initialize
    pub async fn initialize(&self) -> Result<()> {
        debug!("Search screen initialized");
        Ok(())
    }

    /// Search all (multi search)
    pub async fn search_all(&self, query: &str, page: u32) -> Result<SearchResult> {
        let tmdb_result = self.tmdb_client.multi_search(query, page, false).await?;

        let mut movies = Vec::new();
        let mut series = Vec::new();
        let mut people = Vec::new();

        for result in tmdb_result.results {
            match result {
                bit_core::tmdb::TmdbMultiResult::Movie(m) => movies.push(MediaInfo::from_movie(&m)),
                bit_core::tmdb::TmdbMultiResult::Tv(s) => series.push(MediaInfo::from_series(&s)),
                bit_core::tmdb::TmdbMultiResult::Person(p) => people.push(PersonResult {
                    id: p.id,
                    name: p.name,
                    profile_path: p.profile_path,
                    known_for: p.known_for.into_iter().map(MediaInfo::from_multi).collect(),
                }),
            }
        }

        // Also search addons
        let addon_streams = self
            .addon_manager
            .get_streams_all("movie", query, None, None)
            .await?;
        let addon_media: Vec<MediaInfo> = addon_streams
            .into_iter()
            .map(|s| MediaInfo {
                id: format!("addon_stream_{}", s.id),
                type_: crate::MediaType::Movie,
                title: s.title.unwrap_or_default(),
                poster: None,
                backdrop: None,
                year: None,
                rating: None,
                genre: vec![],
                description: None,
                tmdb_id: None,
                addon_id: Some(s.addon_id),
                stream_url: Some(s.url),
            })
            .collect();

        Ok(SearchResult {
            query: query.to_string(),
            movies,
            series,
            people,
            addon_results: addon_media,
            channels: vec![], // Would search local channels
            page,
            total_pages: tmdb_result.total_pages,
        })
    }

    /// Search channels
    pub async fn search_channels(&self, query: &str) -> Result<Vec<Channel>> {
        self.db
            .get_channels(None, Some(query), None, None, None, 50, 0)
            .await
    }

    /// Get search suggestions
    pub async fn get_suggestions(&self, query: &str) -> Result<Vec<String>> {
        // Would use TMDB search suggestions or local history
        Ok(vec![])
    }

    /// Handle result click
    pub fn on_result_click(&self, media: MediaInfo) {
        callbacks::navigate(NavigationTarget::Player(media));
    }

    /// Clear search
    pub fn clear_search(&self) {
        let mut state = self.app_state.try_write().unwrap();
        state.search_query.clear();
    }
}

/// Search result
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SearchResult {
    pub query: String,
    pub movies: Vec<MediaInfo>,
    pub series: Vec<MediaInfo>,
    pub people: Vec<PersonResult>,
    pub addon_results: Vec<MediaInfo>,
    pub channels: Vec<Channel>,
    pub page: u32,
    pub total_pages: i32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PersonResult {
    pub id: i32,
    pub name: String,
    pub profile_path: Option<String>,
    pub known_for: Vec<MediaInfo>,
}

/// Search screen data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SearchScreenData {
    pub query: String,
    pub results: Option<SearchResult>,
    pub recent_searches: Vec<String>,
    pub trending_searches: Vec<String>,
    pub loading: bool,
}

impl MediaInfo {
    pub fn from_multi(multi: bit_core::tmdb::TmdbMultiResult) -> Self {
        match multi {
            bit_core::tmdb::TmdbMultiResult::Movie(m) => MediaInfo::from_movie(&m),
            bit_core::tmdb::TmdbMultiResult::Tv(s) => MediaInfo::from_series(&s),
            bit_core::tmdb::TmdbMultiResult::Person(_) => MediaInfo {
                id: String::new(),
                type_: crate::MediaType::Movie,
                title: String::new(),
                poster: None,
                backdrop: None,
                year: None,
                rating: None,
                genre: vec![],
                description: None,
                tmdb_id: None,
                addon_id: None,
                stream_url: None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_screen_data() {
        let data = SearchScreenData {
            query: String::new(),
            results: None,
            recent_searches: vec![],
            trending_searches: vec![],
            loading: false,
        };
        assert!(data.query.is_empty());
    }
}
