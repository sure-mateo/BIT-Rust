//! TV Library Screen

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// TV library screen
pub struct TvLibraryScreen {
    pub theme: Arc<ThemeManager>,
    pub tabs: Vec<LibraryTab>,
    pub selected_tab: usize,
    pub favorites: Vec<LibraryItem>,
    pub watch_history: Vec<LibraryItem>,
    pub watchlist: Vec<LibraryItem>,
    pub playlists: Vec<PlaylistItem>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LibraryTab {
    pub id: String,
    pub name: String,
    pub icon: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LibraryItem {
    pub id: String,
    pub title: String,
    pub poster: Option<String>,
    pub subtitle: Option<String>,
    pub action: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlaylistItem {
    pub id: String,
    pub name: String,
    pub item_count: usize,
    pub poster: Option<String>,
    pub action: String,
}

impl TvLibraryScreen {
    /// Create new TV library screen
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            tabs: vec![
                LibraryTab {
                    id: "favorites".to_string(),
                    name: "Favorites".to_string(),
                    icon: "heart".to_string(),
                },
                LibraryTab {
                    id: "history".to_string(),
                    name: "Watch History".to_string(),
                    icon: "clock".to_string(),
                },
                LibraryTab {
                    id: "watchlist".to_string(),
                    name: "Watchlist".to_string(),
                    icon: "bookmark".to_string(),
                },
                LibraryTab {
                    id: "playlists".to_string(),
                    name: "Playlists".to_string(),
                    icon: "list-music".to_string(),
                },
            ],
            selected_tab: 0,
            favorites: Vec::new(),
            watch_history: Vec::new(),
            watchlist: Vec::new(),
            playlists: Vec::new(),
        }
    }

    /// Load content
    pub async fn load(&mut self) -> Result<()> {
        // Sample data
        self.favorites = vec![LibraryItem {
            id: "fav_1".to_string(),
            title: "Favorite Channel".to_string(),
            poster: None,
            subtitle: Some("Sports".to_string()),
            action: "play_fav_1".to_string(),
        }];
        self.watch_history = vec![LibraryItem {
            id: "hist_1".to_string(),
            title: "Watched Movie".to_string(),
            poster: None,
            subtitle: Some("2 hours ago".to_string()),
            action: "play_hist_1".to_string(),
        }];
        self.watchlist = vec![LibraryItem {
            id: "wl_1".to_string(),
            title: "To Watch".to_string(),
            poster: None,
            subtitle: Some("Added yesterday".to_string()),
            action: "play_wl_1".to_string(),
        }];
        self.playlists = vec![PlaylistItem {
            id: "pl_1".to_string(),
            name: "My Playlist".to_string(),
            item_count: 10,
            poster: None,
            action: "open_pl_1".to_string(),
        }];

        Ok(())
    }

    /// Select tab
    pub fn select_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.selected_tab = index;
        }
    }

    /// Get current items
    pub fn current_items(&self) -> Vec<LibraryItem> {
        match self.selected_tab {
            0 => self.favorites.clone(),
            1 => self.watch_history.clone(),
            2 => self.watchlist.clone(),
            _ => vec![],
        }
    }

    /// Render library screen
    pub fn render(&self) -> TvLibraryScreenRenderData {
        TvLibraryScreenRenderData {
            tabs: self.tabs.clone(),
            selected_tab: self.selected_tab,
            items: self.current_items(),
            playlists: self.playlists.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// TV library screen render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TvLibraryScreenRenderData {
    pub tabs: Vec<LibraryTab>,
    pub selected_tab: usize,
    pub items: Vec<LibraryItem>,
    pub playlists: Vec<PlaylistItem>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_tv_library_screen() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let mut screen = TvLibraryScreen::new(theme);
        screen.load().await.unwrap();

        assert_eq!(screen.tabs.len(), 4);
        assert_eq!(screen.selected_tab, 0);
    }
}
