//! TV Home Screen

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use crate::tv::TvScreen;

/// TV home screen with large featured content
pub struct TvHomeScreen {
    pub theme: Arc<ThemeManager>,
    pub featured: Vec<FeaturedItem>,
    pub rows: Vec<ContentRow>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FeaturedItem {
    pub id: String,
    pub title: String,
    pub description: String,
    pub poster: Option<String>,
    pub backdrop: Option<String>,
    pub media_type: String,
    pub action: String,
    pub badges: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ContentRow {
    pub id: String,
    pub title: String,
    pub items: Vec<RowItem>,
    pub action: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RowItem {
    pub id: String,
    pub title: String,
    pub poster: Option<String>,
    pub badge: Option<String>,
    pub action: String,
    pub progress: Option<f32>, // 0.0 - 1.0 for continue watching
}

impl TvHomeScreen {
    /// Create new TV home screen
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            featured: Vec::new(),
            rows: Vec::new(),
        }
    }

    /// Load content
    pub async fn load(&mut self) -> Result<()> {
        // Build featured content
        self.featured = vec![
            FeaturedItem {
                id: "featured_1".to_string(),
                title: "Featured Movie".to_string(),
                description: "Action • 2024 • 2h 15m".to_string(),
                poster: None,
                backdrop: None,
                media_type: "movie".to_string(),
                action: "play_featured_1".to_string(),
                badges: vec!["4K".to_string(), "HDR".to_string()],
            },
        ];

        // Build content rows
        self.rows = vec![
            ContentRow {
                id: "continue_watching".to_string(),
                title: "Continue Watching".to_string(),
                items: vec![],
                action: Some("show_all_continue".to_string()),
            },
            ContentRow {
                id: "trending_movies".to_string(),
                title: "Trending Movies".to_string(),
                items: vec![],
                action: Some("show_all_movies".to_string()),
            },
            ContentRow {
                id: "trending_series".to_string(),
                title: "Trending Series".to_string(),
                items: vec![],
                action: Some("show_all_series".to_string()),
            },
            ContentRow {
                id: "live_tv".to_string(),
                title: "Live TV".to_string(),
                items: vec![],
                action: Some("show_all_live".to_string()),
            },
        ];

        Ok(())
    }

    /// Set featured items
    pub fn set_featured(&mut self, items: Vec<FeaturedItem>) {
        self.featured = items;
    }

    /// Set rows
    pub fn set_rows(&mut self, rows: Vec<ContentRow>) {
        self.rows = rows;
    }

    /// Handle focus
    pub fn on_focus(&self, item_id: &str) -> Option<String> {
        // Return action for focused item
        for row in &self.rows {
            for item in &row.items {
                if item.id == item_id {
                    return Some(item.action.clone());
                }
            }
        }
        None
    }

    /// Render home screen
    pub fn render(&self) -> TvHomeScreenRenderData {
        TvHomeScreenRenderData {
            featured: self.featured.clone(),
            rows: self.rows.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// TV home screen render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TvHomeScreenRenderData {
    pub featured: Vec<FeaturedItem>,
    pub rows: Vec<ContentRow>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_tv_home_screen() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let mut screen = TvHomeScreen::new(theme);
        screen.load().await.unwrap();

        assert!(!screen.rows.is_empty());
        assert_eq!(screen.rows[0].title, "Continue Watching");
    }
}