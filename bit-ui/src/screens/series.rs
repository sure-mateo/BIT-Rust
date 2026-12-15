//! Series Screen

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use crate::{AppState, NavigationTarget, callbacks};
use bit_core::{Config, Database, models::*};

/// Series screen
pub struct SeriesScreen {
    pub app_state: Arc<tokio::sync::RwLock<AppState>>,
    pub theme: Arc<ThemeManager>,
    pub db: Arc<Database>,
    pub config: Arc<Config>,
    pub tmdb_client: Arc<bit_core::TmdbClient>,
}

impl SeriesScreen {
    /// Create new series screen
    pub fn new(
        app_state: Arc<tokio::sync::RwLock<AppState>>,
        theme: Arc<ThemeManager>,
        db: Arc<Database>,
        config: Arc<Config>,
        tmdb_client: Arc<bit_core::TmdbClient>,
    ) -> Self {
        Self {
            app_state,
            theme,
            db,
            config,
            tmdb_client,
        }
    }

    /// Initialize
    pub async fn initialize(&self) -> Result<()> {
        debug!("Series screen initialized");
        Ok(())
    }

    /// Load popular series
    pub async fn load_popular(&self, page: u32) -> Result<Vec<MediaInfo>> {
        let result = self.tmdb_client.popular_series(page).await?;
        Ok(result
            .results
            .into_iter()
            .map(MediaInfo::from_series)
            .collect())
    }

    /// Load top rated series
    pub async fn load_top_rated(&self, page: u32) -> Result<Vec<MediaInfo>> {
        let result = self.tmdb_client.top_rated_series(page).await?;
        Ok(result
            .results
            .into_iter()
            .map(MediaInfo::from_series)
            .collect())
    }

    /// Load on the air series
    pub async fn load_on_the_air(&self, page: u32) -> Result<Vec<MediaInfo>> {
        let result = self.tmdb_client.on_the_air_series(page).await?;
        Ok(result
            .results
            .into_iter()
            .map(MediaInfo::from_series)
            .collect())
    }

    /// Load airing today series
    pub async fn load_airing_today(&self, page: u32) -> Result<Vec<MediaInfo>> {
        let result = self.tmdb_client.airing_today_series(page).await?;
        Ok(result
            .results
            .into_iter()
            .map(MediaInfo::from_series)
            .collect())
    }

    /// Search series
    pub async fn search(&self, query: &str, page: u32) -> Result<Vec<MediaInfo>> {
        let result = self.tmdb_client.search_series(query, page, false).await?;
        Ok(result
            .results
            .into_iter()
            .map(MediaInfo::from_series)
            .collect())
    }

    /// Get series details
    pub async fn get_details(&self, id: i32) -> Result<MediaInfo> {
        let series = self
            .tmdb_client
            .series_details(id, Some("credits,videos,recommendations,watch/providers"))
            .await?;
        Ok(MediaInfo::from_series(&series))
    }

    /// Get season details
    pub async fn get_season(&self, series_id: i32, season_number: i32) -> Result<Vec<MediaInfo>> {
        let season = self
            .tmdb_client
            .season_details(series_id, season_number)
            .await?;
        Ok(season
            .episodes
            .into_iter()
            .map(|e| MediaInfo {
                id: format!(
                    "episode_{}_{}_{}",
                    series_id, season_number, e.episode_number
                ),
                type_: crate::MediaType::Series,
                title: e.name,
                poster: e.still_path,
                backdrop: None,
                year: e
                    .air_date
                    .as_ref()
                    .and_then(|d| d.split('-').next())
                    .and_then(|y| y.parse().ok()),
                rating: Some(e.vote_average),
                genre: vec![],
                description: Some(e.overview),
                tmdb_id: Some(e.id),
                addon_id: None,
                stream_url: None,
            })
            .collect())
    }

    /// Get episode details
    pub async fn get_episode(
        &self,
        series_id: i32,
        season_number: i32,
        episode_number: i32,
    ) -> Result<MediaInfo> {
        let episode = self
            .tmdb_client
            .episode_details(series_id, season_number, episode_number)
            .await?;
        Ok(MediaInfo {
            id: format!("episode_{}_{}_{}", series_id, season_number, episode_number),
            type_: crate::MediaType::Series,
            title: episode.name,
            poster: episode.still_path,
            backdrop: None,
            year: episode
                .air_date
                .as_ref()
                .and_then(|d| d.split('-').next())
                .and_then(|y| y.parse().ok()),
            rating: Some(episode.vote_average),
            genre: vec![],
            description: Some(episode.overview),
            tmdb_id: Some(episode.id),
            addon_id: None,
            stream_url: None,
        })
    }

    /// Get genres
    pub async fn get_genres(&self) -> Result<Vec<bit_core::models::TmdbGenre>> {
        self.tmdb_client.tv_genres().await
    }

    /// Handle series click
    pub fn on_series_click(&self, media: MediaInfo) {
        callbacks::navigate(NavigationTarget::Player(media));
    }

    /// Handle add to watchlist
    pub async fn toggle_watchlist(&self, media: &MediaInfo) -> Result<bool> {
        if let Some(user) = self.app_state.read().await.user.as_ref() {
            if let Some(tmdb_id) = media.tmdb_id {
                let in_list = self.db.is_in_watchlist(user.id, "series", tmdb_id).await?;
                if in_list {
                    self.db
                        .remove_from_watchlist(user.id, "series", tmdb_id)
                        .await?;
                    Ok(false)
                } else {
                    let item = bit_core::models::WatchlistItem {
                        id: uuid::Uuid::now_v7(),
                        user_id: user.id,
                        media_type: "series".to_string(),
                        tmdb_id,
                        title: media.title.clone(),
                        poster: media.poster.clone(),
                        rating: 0.0,
                        created_at: chrono::Utc::now(),
                    };
                    self.db.add_to_watchlist(&item).await?;
                    Ok(true)
                }
            } else {
                Ok(false)
            }
        } else {
            Ok(false)
        }
    }
}

/// Series screen data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SeriesScreenData {
    pub popular: Vec<MediaInfo>,
    pub top_rated: Vec<MediaInfo>,
    pub on_the_air: Vec<MediaInfo>,
    pub airing_today: Vec<MediaInfo>,
    pub genres: Vec<bit_core::models::TmdbGenre>,
    pub selected_genre: Option<i32>,
    pub search_query: String,
    pub page: u32,
    pub loading: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_series_screen_data() {
        let data = SeriesScreenData {
            popular: vec![],
            top_rated: vec![],
            on_the_air: vec![],
            airing_today: vec![],
            genres: vec![],
            selected_genre: None,
            search_query: String::new(),
            page: 1,
            loading: false,
        };
        assert!(data.popular.is_empty());
    }
}
