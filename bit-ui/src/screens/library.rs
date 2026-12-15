//! Library Screen

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use crate::{AppState, LibraryTab, NavigationTarget, callbacks};
use bit_core::{Config, Database, models::*};

/// Library screen
pub struct LibraryScreen {
    pub app_state: Arc<tokio::sync::RwLock<AppState>>,
    pub theme: Arc<ThemeManager>,
    pub db: Arc<Database>,
    pub config: Arc<Config>,
    pub current_tab: Arc<tokio::sync::RwLock<LibraryTab>>,
}

impl LibraryScreen {
    /// Create new library screen
    pub fn new(
        app_state: Arc<tokio::sync::RwLock<AppState>>,
        theme: Arc<ThemeManager>,
        db: Arc<Database>,
        config: Arc<Config>,
    ) -> Self {
        Self {
            app_state,
            theme,
            db,
            config,
            current_tab: Arc::new(tokio::sync::RwLock::new(LibraryTab::Favorites)),
        }
    }

    /// Initialize
    pub async fn initialize(&self) -> Result<()> {
        debug!("Library screen initialized");
        Ok(())
    }

    /// Set current tab
    pub async fn set_tab(&self, tab: LibraryTab) {
        *self.current_tab.write().await = tab;
    }

    /// Get current tab
    pub async fn current_tab(&self) -> LibraryTab {
        self.current_tab.read().await.clone()
    }

    /// Load favorites
    pub async fn load_favorites(&self, user_id: uuid::Uuid) -> Result<Vec<MediaInfo>> {
        let favorites = self.db.get_user_favorites(user_id).await?;
        let mut media = Vec::new();

        for fav in favorites {
            if let Ok(channel) = self.db.get_channel(fav.channel_id).await {
                media.push(MediaInfo::from_channel(&channel));
            }
        }

        Ok(media)
    }

    /// Load watch history
    pub async fn load_watch_history(
        &self,
        user_id: uuid::Uuid,
        limit: Option<i64>,
    ) -> Result<Vec<MediaInfo>> {
        let history = self.db.get_user_watch_history(user_id, limit).await?;
        let mut media = Vec::new();

        for entry in history {
            if let Ok(channel) = self.db.get_channel(entry.channel_id).await {
                let mut m = MediaInfo::from_channel(&channel);
                m.description = Some(format!(
                    "Watched {}",
                    entry.watched_at.format("%Y-%m-%d %H:%M")
                ));
                media.push(m);
            }
        }

        Ok(media)
    }

    /// Load watch progress (continue watching)
    pub async fn load_continue_watching(&self, user_id: uuid::Uuid) -> Result<Vec<MediaInfo>> {
        let progress = self.db.get_user_watch_progress(user_id).await?;
        let mut media = Vec::new();

        for p in progress {
            let mut m = MediaInfo {
                id: format!("{}_{}_{}_{}", p.media_type, p.tmdb_id, p.season, p.episode),
                type_: match p.media_type.as_str() {
                    "movie" => crate::MediaType::Movie,
                    "series" => crate::MediaType::Series,
                    _ => crate::MediaType::Movie,
                },
                title: p.title,
                poster: p.poster,
                backdrop: None,
                year: None,
                rating: None,
                genre: vec![],
                description: Some(format!(
                    "Episode {} • {:.0}%",
                    p.episode,
                    (p.current_time / p.duration.max(1.0)) * 100.0
                )),
                tmdb_id: Some(p.tmdb_id),
                addon_id: None,
                stream_url: None,
            };
            media.push(m);
        }

        // Sort by most recent
        media.sort_by(|a, b| b.description.cmp(&a.description));
        Ok(media)
    }

    /// Load watchlist
    pub async fn load_watchlist(
        &self,
        user_id: uuid::Uuid,
        media_type: Option<&str>,
    ) -> Result<Vec<MediaInfo>> {
        let watchlist = self.db.get_user_watchlist(user_id, media_type).await?;
        Ok(watchlist
            .into_iter()
            .map(|item| MediaInfo {
                id: format!("{}_{}", item.media_type, item.tmdb_id),
                type_: match item.media_type.as_str() {
                    "movie" => crate::MediaType::Movie,
                    "series" => crate::MediaType::Series,
                    _ => crate::MediaType::Movie,
                },
                title: item.title,
                poster: item.poster,
                backdrop: None,
                year: None,
                rating: Some(item.rating),
                genre: vec![],
                description: None,
                tmdb_id: Some(item.tmdb_id),
                addon_id: None,
                stream_url: None,
            })
            .collect())
    }

    /// Load playlists
    pub async fn load_playlists(&self, user_id: uuid::Uuid) -> Result<Vec<PlaylistData>> {
        let playlists = self.db.get_user_playlists(user_id).await?;
        let mut result = Vec::new();

        for pl in playlists {
            let channels = self.db.get_playlist_channels(pl.id).await?;
            result.push(PlaylistData {
                id: pl.id,
                name: pl.name,
                channel_count: channels.len() as i32,
                created_at: pl.created_at,
                updated_at: pl.updated_at,
            });
        }

        Ok(result)
    }

    /// Load playlist channels
    pub async fn load_playlist_channels(&self, playlist_id: uuid::Uuid) -> Result<Vec<MediaInfo>> {
        let channels = self.db.get_playlist_channels(playlist_id).await?;
        let mut media = Vec::new();

        for pc in channels {
            if let Ok(channel) = self.db.get_channel(pc.channel_id).await {
                media.push(MediaInfo::from_channel(&channel));
            }
        }

        Ok(media)
    }

    /// Handle item click
    pub fn on_item_click(&self, media: MediaInfo) {
        callbacks::navigate(NavigationTarget::Player(media));
    }

    /// Handle remove from favorites
    pub async fn remove_favorite(&self, user_id: uuid::Uuid, channel_id: i64) -> Result<()> {
        self.db.remove_favorite(user_id, channel_id).await?;
    }

    /// Handle remove from watchlist
    pub async fn remove_watchlist(
        &self,
        user_id: uuid::Uuid,
        media_type: &str,
        tmdb_id: i32,
    ) -> Result<()> {
        self.db
            .remove_from_watchlist(user_id, media_type, tmdb_id)
            .await?;
    }

    /// Handle clear watch history
    pub async fn clear_watch_history(&self, user_id: uuid::Uuid) -> Result<()> {
        self.db.clear_watch_history(user_id).await?;
    }

    /// Handle delete watch progress
    pub async fn delete_watch_progress(
        &self,
        user_id: uuid::Uuid,
        media_type: &str,
        tmdb_id: i32,
        season: i32,
        episode: i32,
    ) -> Result<()> {
        self.db
            .delete_watch_progress(user_id, media_type, tmdb_id, season, episode)
            .await?;
    }
}

/// Playlist data for UI
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlaylistData {
    pub id: uuid::Uuid,
    pub name: String,
    pub channel_count: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Library screen data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LibraryScreenData {
    pub current_tab: LibraryTab,
    pub favorites: Vec<MediaInfo>,
    pub watch_history: Vec<MediaInfo>,
    pub watchlist: Vec<MediaInfo>,
    pub continue_watching: Vec<MediaInfo>,
    pub playlists: Vec<PlaylistData>,
    pub loading: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_library_screen_data() {
        let data = LibraryScreenData {
            current_tab: LibraryTab::Favorites,
            favorites: vec![],
            watch_history: vec![],
            watchlist: vec![],
            continue_watching: vec![],
            playlists: vec![],
            loading: false,
        };
        assert_eq!(data.current_tab, LibraryTab::Favorites);
    }
}
