//! Live TV Screen

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use crate::{AppState, NavigationTarget, callbacks};
use bit_core::{Config, Database, models::*};

/// Live TV screen
pub struct LiveScreen {
    pub app_state: Arc<tokio::sync::RwLock<AppState>>,
    pub theme: Arc<ThemeManager>,
    pub db: Arc<Database>,
    pub config: Arc<Config>,
}

impl LiveScreen {
    /// Create new live screen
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
        }
    }

    /// Initialize and load channels
    pub async fn initialize(&self) -> Result<()> {
        debug!("Live screen initialized");
        Ok(())
    }

    /// Load channels with filters
    pub async fn load_channels(
        &self,
        category: Option<String>,
        search: Option<String>,
        page: u32,
    ) -> Result<Vec<Channel>> {
        let limit = 50;
        let offset = (page as i64 - 1) * limit as i64;

        self.db
            .get_channels(
                category.as_deref(),
                search.as_deref(),
                None, // language
                None, // country
                None, // nsfw
                limit,
                offset,
            )
            .await
    }

    /// Get categories
    pub async fn get_categories(&self) -> Result<Vec<String>> {
        self.db.get_categories().await
    }

    /// Get languages
    pub async fn get_languages(&self) -> Result<Vec<String>> {
        self.db.get_languages().await
    }

    /// Get countries
    pub async fn get_countries(&self) -> Result<Vec<String>> {
        self.db.get_countries().await
    }

    /// Handle channel click
    pub fn on_channel_click(&self, channel: Channel) {
        let media = MediaInfo::from_channel(&channel);
        callbacks::navigate(NavigationTarget::Player(media));
    }

    /// Handle favorite toggle
    pub async fn toggle_favorite(&self, channel_id: i64) -> Result<bool> {
        if let Some(user) = self.app_state.read().await.user.as_ref() {
            let is_fav = self.db.is_favorite(user.id, channel_id).await?;
            if is_fav {
                self.db.remove_favorite(user.id, channel_id).await?;
                Ok(false)
            } else {
                self.db.add_favorite(user.id, channel_id).await?;
                Ok(true)
            }
        } else {
            Ok(false)
        }
    }

    /// Handle category filter
    pub fn on_category_filter(&self, category: Option<String>) {
        debug!("Category filter: {:?}", category);
        // Update app state and reload
    }

    /// Handle search
    pub fn on_search(&self, query: String) {
        let mut state = self.app_state.try_write().unwrap();
        state.search_query = query.clone();
        // Trigger reload
    }
}

/// Live screen data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LiveScreenData {
    pub channels: Vec<Channel>,
    pub categories: Vec<String>,
    pub languages: Vec<String>,
    pub countries: Vec<String>,
    pub selected_category: Option<String>,
    pub selected_language: Option<String>,
    pub selected_country: Option<String>,
    pub search_query: String,
    pub page: u32,
    pub has_more: bool,
    pub loading: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_live_screen_data() {
        let data = LiveScreenData {
            channels: vec![],
            categories: vec![],
            languages: vec![],
            countries: vec![],
            selected_category: None,
            selected_language: None,
            selected_country: None,
            search_query: String::new(),
            page: 1,
            has_more: true,
            loading: false,
        };
        assert_eq!(data.page, 1);
    }
}
