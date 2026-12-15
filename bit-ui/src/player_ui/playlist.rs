//! Playlist Widget Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use bit_core::models::{MediaInfo, Playlist};

/// Playlist widget for displaying and managing playlists
pub struct PlaylistWidget {
    pub theme: Arc<ThemeManager>,
    pub playlists: Vec<PlaylistData>,
    pub current_playlist: Option<PlaylistData>,
    pub on_select: Option<String>,
    pub on_play: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlaylistData {
    pub id: uuid::Uuid,
    pub name: String,
    pub item_count: usize,
    pub items: Vec<MediaInfo>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl PlaylistWidget {
    /// Create new playlist widget
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            playlists: Vec::new(),
            current_playlist: None,
            on_select: None,
            on_play: None,
        }
    }

    /// Set playlists
    pub fn with_playlists(mut self, playlists: Vec<PlaylistData>) -> Self {
        self.playlists = playlists;
        self
    }

    /// Set current playlist
    pub fn with_current(mut self, playlist: PlaylistData) -> Self {
        self.current_playlist = Some(playlist);
        self
    }

    /// Set select handler
    pub fn on_select(mut self, action: String) -> Self {
        self.on_select = Some(action);
        self
    }

    /// Set play handler
    pub fn on_play(mut self, action: String) -> Self {
        self.on_play = Some(action);
        self
    }

    /// Add playlist
    pub fn add_playlist(&mut self, playlist: PlaylistData) {
        self.playlists.push(playlist);
    }

    /// Remove playlist
    pub fn remove_playlist(&mut self, id: uuid::Uuid) {
        self.playlists.retain(|p| p.id != id);
    }

    /// Render
    pub fn render(&self) -> PlaylistWidgetRenderData {
        PlaylistWidgetRenderData {
            playlists: self.playlists.clone(),
            current_playlist: self.current_playlist.clone(),
            on_select: self.on_select.clone(),
            on_play: self.on_play.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Playlist widget render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlaylistWidgetRenderData {
    pub playlists: Vec<PlaylistData>,
    pub current_playlist: Option<PlaylistData>,
    pub on_select: Option<String>,
    pub on_play: Option<String>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_playlist_widget() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let widget = PlaylistWidget::new(theme);
        assert!(widget.playlists.is_empty());
    }
}
