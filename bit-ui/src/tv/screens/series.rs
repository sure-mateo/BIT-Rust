//! TV Series Screen

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// TV series screen with poster grid
pub struct TvSeriesScreen {
    pub theme: Arc<ThemeManager>,
    pub categories: Vec<SeriesCategory>,
    pub selected_category: Option<String>,
    pub series: Vec<SeriesItem>,
    pub loading: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SeriesCategory {
    pub id: String,
    pub name: String,
    pub action: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SeriesItem {
    pub id: String,
    pub title: String,
    pub poster: Option<String>,
    pub year: Option<i32>,
    pub rating: Option<f32>,
    pub seasons: i32,
    pub episodes: i32,
    pub quality: Option<String>,
    pub badges: Vec<String>,
    pub action: String,
}

impl TvSeriesScreen {
    /// Create new TV series screen
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            categories: Vec::new(),
            selected_category: None,
            series: Vec::new(),
            loading: false,
        }
    }

    /// Load content
    pub async fn load(&mut self) -> Result<()> {
        self.categories = vec![
            SeriesCategory {
                id: "popular".to_string(),
                name: "Popular".to_string(),
                action: "load_popular".to_string(),
            },
            SeriesCategory {
                id: "top_rated".to_string(),
                name: "Top Rated".to_string(),
                action: "load_top_rated".to_string(),
            },
            SeriesCategory {
                id: "on_the_air".to_string(),
                name: "On The Air".to_string(),
                action: "load_on_the_air".to_string(),
            },
            SeriesCategory {
                id: "airing_today".to_string(),
                name: "Airing Today".to_string(),
                action: "load_airing_today".to_string(),
            },
        ];

        self.series = vec![SeriesItem {
            id: "series_1".to_string(),
            title: "Sample Series".to_string(),
            poster: None,
            year: Some(2024),
            rating: Some(8.8),
            seasons: 3,
            episodes: 30,
            quality: Some("4K".to_string()),
            badges: vec!["HDR".to_string()],
            action: "play_series_1".to_string(),
        }];

        Ok(())
    }

    /// Filter by category
    pub fn filter_category(&mut self, category: Option<String>) {
        self.selected_category = category;
    }

    /// Render series screen
    pub fn render(&self) -> TvSeriesScreenRenderData {
        TvSeriesScreenRenderData {
            categories: self.categories.clone(),
            selected_category: self.selected_category.clone(),
            series: self.series.clone(),
            loading: self.loading,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// TV series screen render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TvSeriesScreenRenderData {
    pub categories: Vec<SeriesCategory>,
    pub selected_category: Option<String>,
    pub series: Vec<SeriesItem>,
    pub loading: bool,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_tv_series_screen() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let mut screen = TvSeriesScreen::new(theme);
        screen.load().await.unwrap();

        assert_eq!(screen.categories.len(), 4);
    }
}
