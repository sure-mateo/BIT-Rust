//! Home Screen

use std::sync::Arc;

use anyhow::Result;
use slint::{ComponentHandle, Model, ModelRc, VecModel, Weak};
use tracing::debug;

use crate::components::{
    CategoryRow, ContinueWatchingRow, EmptyState, Header, HeroBanner, LoadingIndicator, Sidebar,
    TabBar, TrendingRow,
};
use crate::theme::ThemeManager;
use crate::{AppState, NavigationTarget, callbacks};
use bit_core::{Config, Database, models::*};

/// Home screen
pub struct HomeScreen {
    pub app_state: Arc<tokio::sync::RwLock<AppState>>,
    pub theme: Arc<ThemeManager>,
    pub db: Arc<Database>,
    pub config: Arc<Config>,
    pub window: Weak<slint::Window>,
}

impl HomeScreen {
    /// Create new home screen
    pub fn new(
        app_state: Arc<tokio::sync::RwLock<AppState>>,
        theme: Arc<ThemeManager>,
        db: Arc<Database>,
        config: Arc<Config>,
        window: Weak<slint::Window>,
    ) -> Self {
        Self {
            app_state,
            theme,
            db,
            config,
            window,
        }
    }

    /// Initialize and load data
    pub async fn initialize(&self) -> Result<()> {
        // Load continue watching
        // Load trending
        // Load categories
        debug!("Home screen initialized");
        Ok(())
    }

    /// Handle navigation to live
    pub fn on_live_clicked(&self) {
        callbacks::navigate(NavigationTarget::Live);
    }

    /// Handle navigation to movies
    pub fn on_movies_clicked(&self) {
        callbacks::navigate(NavigationTarget::Movies);
    }

    /// Handle navigation to series
    pub fn on_series_clicked(&self) {
        callbacks::navigate(NavigationTarget::Series);
    }

    /// Handle navigation to library
    pub fn on_library_clicked(&self, tab: crate::LibraryTab) {
        callbacks::navigate(NavigationTarget::Library(tab));
    }

    /// Handle search
    pub fn on_search(&self, query: String) {
        let mut state = self.app_state.try_write().unwrap();
        state.search_query = query;
        callbacks::navigate(NavigationTarget::Search);
    }

    /// Handle hero item click
    pub fn on_hero_click(&self, media: MediaInfo) {
        callbacks::navigate(NavigationTarget::Player(media));
    }

    /// Handle continue watching click
    pub fn on_continue_watching_click(&self, media: MediaInfo) {
        callbacks::navigate(NavigationTarget::Player(media));
    }

    /// Handle trending click
    pub fn on_trending_click(&self, media: MediaInfo) {
        callbacks::navigate(NavigationTarget::Player(media));
    }

    /// Handle category click
    pub fn on_category_click(&self, category: String) {
        // Navigate to filtered view
        debug!("Category clicked: {}", category);
    }
}

/// Home screen data model for Slint
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HomeScreenData {
    pub hero: Option<HeroData>,
    pub continue_watching: Vec<MediaInfo>,
    pub trending_movies: Vec<MediaInfo>,
    pub trending_series: Vec<MediaInfo>,
    pub categories: Vec<CategoryData>,
    pub live_channels: Vec<Channel>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HeroData {
    pub media: MediaInfo,
    pub background: String,
    pub title: String,
    pub description: String,
    pub cta_text: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CategoryData {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub count: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_home_screen_data() {
        let data = HomeScreenData {
            hero: None,
            continue_watching: vec![],
            trending_movies: vec![],
            trending_series: vec![],
            categories: vec![],
            live_channels: vec![],
        };
        assert!(data.continue_watching.is_empty());
    }
}
