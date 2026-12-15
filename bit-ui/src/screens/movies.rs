//! Movies Screen

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use crate::{AppState, NavigationTarget, callbacks};
use bit_core::{Config, Database, models::*};

/// Movies screen
pub struct MoviesScreen {
    pub app_state: Arc<tokio::sync::RwLock<AppState>>,
    pub theme: Arc<ThemeManager>,
    pub db: Arc<Database>,
    pub config: Arc<Config>,
    pub tmdb_client: Arc<bit_core::TmdbClient>,
}

impl MoviesScreen {
    /// Create new movies screen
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
        debug!("Movies screen initialized");
        Ok(())
    }

    /// Load popular movies
    pub async fn load_popular(&self, page: u32) -> Result<Vec<MediaInfo>> {
        let result = self.tmdb_client.popular_movies(page).await?;
        Ok(result
            .results
            .into_iter()
            .map(MediaInfo::from_movie)
            .collect())
    }

    /// Load top rated movies
    pub async fn load_top_rated(&self, page: u32) -> Result<Vec<MediaInfo>> {
        let result = self.tmdb_client.top_rated_movies(page).await?;
        Ok(result
            .results
            .into_iter()
            .map(MediaInfo::from_movie)
            .collect())
    }

    /// Load upcoming movies
    pub async fn load_upcoming(&self, page: u32) -> Result<Vec<MediaInfo>> {
        let result = self.tmdb_client.upcoming_movies(page).await?;
        Ok(result
            .results
            .into_iter()
            .map(MediaInfo::from_movie)
            .collect())
    }

    /// Search movies
    pub async fn search(&self, query: &str, page: u32) -> Result<Vec<MediaInfo>> {
        let result = self.tmdb_client.search_movies(query, page, false).await?;
        Ok(result
            .results
            .into_iter()
            .map(MediaInfo::from_movie)
            .collect())
    }

    /// Get movie details
    pub async fn get_details(&self, id: i32) -> Result<MediaInfo> {
        let movie = self
            .tmdb_client
            .movie_details(id, Some("credits,videos,recommendations,watch/providers"))
            .await?;
        Ok(MediaInfo::from_movie(&movie))
    }

    /// Get genres
    pub async fn get_genres(&self) -> Result<Vec<bit_core::models::TmdbGenre>> {
        self.tmdb_client.movie_genres().await
    }

    /// Handle movie click
    pub fn on_movie_click(&self, media: MediaInfo) {
        callbacks::navigate(NavigationTarget::Player(media));
    }

    /// Handle add to watchlist
    pub async fn toggle_watchlist(&self, media: &MediaInfo) -> Result<bool> {
        if let Some(user) = self.app_state.read().await.user.as_ref() {
            if let Some(tmdb_id) = media.tmdb_id {
                let in_list = self.db.is_in_watchlist(user.id, "movie", tmdb_id).await?;
                if in_list {
                    self.db
                        .remove_from_watchlist(user.id, "movie", tmdb_id)
                        .await?;
                    Ok(false)
                } else {
                    let item = bit_core::models::WatchlistItem {
                        id: uuid::Uuid::now_v7(),
                        user_id: user.id,
                        media_type: "movie".to_string(),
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

/// Movies screen data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MoviesScreenData {
    pub popular: Vec<MediaInfo>,
    pub top_rated: Vec<MediaInfo>,
    pub upcoming: Vec<MediaInfo>,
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
    fn test_movies_screen_data() {
        let data = MoviesScreenData {
            popular: vec![],
            top_rated: vec![],
            upcoming: vec![],
            genres: vec![],
            selected_genre: None,
            search_query: String::new(),
            page: 1,
            loading: false,
        };
        assert!(data.popular.is_empty());
    }
}
