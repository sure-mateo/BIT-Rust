//! TV Movies Screen

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// TV movies screen with poster grid
pub struct TvMoviesScreen {
    pub theme: Arc<ThemeManager>,
    pub categories: Vec<MovieCategory>,
    pub selected_category: Option<String>,
    pub movies: Vec<MovieItem>,
    pub loading: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MovieCategory {
    pub id: String,
    pub name: String,
    pub action: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MovieItem {
    pub id: String,
    pub title: String,
    pub poster: Option<String>,
    pub year: Option<i32>,
    pub rating: Option<f32>,
    pub quality: Option<String>,
    pub badges: Vec<String>,
    pub action: String,
}

impl TvMoviesScreen {
    /// Create new TV movies screen
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            categories: Vec::new(),
            selected_category: None,
            movies: Vec::new(),
            loading: false,
        }
    }

    /// Load content
    pub async fn load(&mut self) -> Result<()> {
        self.categories = vec![
            MovieCategory {
                id: "popular".to_string(),
                name: "Popular".to_string(),
                action: "load_popular".to_string(),
            },
            MovieCategory {
                id: "top_rated".to_string(),
                name: "Top Rated".to_string(),
                action: "load_top_rated".to_string(),
            },
            MovieCategory {
                id: "upcoming".to_string(),
                name: "Upcoming".to_string(),
                action: "load_upcoming".to_string(),
            },
            MovieCategory {
                id: "now_playing".to_string(),
                name: "Now Playing".to_string(),
                action: "load_now_playing".to_string(),
            },
        ];

        // Sample movies
        self.movies = vec![MovieItem {
            id: "movie_1".to_string(),
            title: "Sample Movie".to_string(),
            poster: None,
            year: Some(2024),
            rating: Some(8.5),
            quality: Some("4K".to_string()),
            badges: vec!["HDR".to_string(), "Dolby".to_string()],
            action: "play_movie_1".to_string(),
        }];

        Ok(())
    }

    /// Filter by category
    pub fn filter_category(&mut self, category: Option<String>) {
        self.selected_category = category;
    }

    /// Render movies screen
    pub fn render(&self) -> TvMoviesScreenRenderData {
        TvMoviesScreenRenderData {
            categories: self.categories.clone(),
            selected_category: self.selected_category.clone(),
            movies: self.movies.clone(),
            loading: self.loading,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// TV movies screen render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TvMoviesScreenRenderData {
    pub categories: Vec<MovieCategory>,
    pub selected_category: Option<String>,
    pub movies: Vec<MovieItem>,
    pub loading: bool,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_tv_movies_screen() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let mut screen = TvMoviesScreen::new(theme);
        screen.load().await.unwrap();

        assert_eq!(screen.categories.len(), 4);
    }
}
