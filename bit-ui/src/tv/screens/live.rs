//! TV Live Screen

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// TV live TV screen with channel grid and EPG
pub struct TvLiveScreen {
    pub theme: Arc<ThemeManager>,
    pub categories: Vec<String>,
    pub channels: Vec<LiveChannelItem>,
    pub selected_category: Option<String>,
    pub epg_data: Vec<EpgEvent>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LiveChannelItem {
    pub id: i64,
    pub name: String,
    pub logo: Option<String>,
    pub category: Option<String>,
    pub quality: Option<String>,
    pub is_live: bool,
    pub current_program: Option<String>,
    pub next_program: Option<String>,
    pub number: Option<i32>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EpgEvent {
    pub channel_id: i64,
    pub title: String,
    pub description: Option<String>,
    pub start_time: chrono::DateTime<chrono::Utc>,
    pub end_time: chrono::DateTime<chrono::Utc>,
    pub genre: Option<String>,
    pub rating: Option<String>,
}

impl TvLiveScreen {
    /// Create new TV live screen
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            categories: Vec::new(),
            channels: Vec::new(),
            selected_category: None,
            epg_data: Vec::new(),
        }
    }

    /// Load channels
    pub async fn load(&mut self) -> Result<()> {
        // Build categories
        self.categories = vec![
            "All".to_string(),
            "Sports".to_string(),
            "News".to_string(),
            "Movies".to_string(),
            "Entertainment".to_string(),
            "Kids".to_string(),
            "Documentary".to_string(),
            "Music".to_string(),
        ];

        // Build sample channels
        self.channels = vec![
            LiveChannelItem {
                id: 1,
                name: "Sports HD".to_string(),
                logo: None,
                category: Some("Sports".to_string()),
                quality: Some("1080p".to_string()),
                is_live: true,
                current_program: Some("Football Match".to_string()),
                next_program: Some("Post Match Analysis".to_string()),
                number: Some(1),
            },
            LiveChannelItem {
                id: 2,
                name: "News 24".to_string(),
                logo: None,
                category: Some("News".to_string()),
                quality: Some("720p".to_string()),
                is_live: true,
                current_program: Some("Breaking News".to_string()),
                next_program: Some("Weather Report".to_string()),
                number: Some(2),
            },
        ];

        Ok(())
    }

    /// Filter by category
    pub fn filter_category(&mut self, category: Option<String>) {
        self.selected_category = category;
    }

    /// Get filtered channels
    pub fn filtered_channels(&self) -> Vec<&LiveChannelItem> {
        if let Some(cat) = &self.selected_category {
            if cat != "All" {
                return self
                    .channels
                    .iter()
                    .filter(|c| c.category.as_ref() == Some(cat))
                    .collect();
            }
        }
        self.channels.iter().collect()
    }

    /// Render live screen
    pub fn render(&self) -> TvLiveScreenRenderData {
        TvLiveScreenRenderData {
            categories: self.categories.clone(),
            channels: self.filtered_channels().into_iter().cloned().collect(),
            selected_category: self.selected_category.clone(),
            epg_data: self.epg_data.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// TV live screen render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TvLiveScreenRenderData {
    pub categories: Vec<String>,
    pub channels: Vec<LiveChannelItem>,
    pub selected_category: Option<String>,
    pub epg_data: Vec<EpgEvent>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_tv_live_screen() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let mut screen = TvLiveScreen::new(theme);
        screen.load().await.unwrap();

        assert!(!screen.categories.is_empty());
        assert!(!screen.channels.is_empty());
    }
}
