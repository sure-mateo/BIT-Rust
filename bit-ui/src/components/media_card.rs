//! Media Card Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use bit_core::models::MediaInfo;

/// Media card component for displaying movies/series
pub struct MediaCard {
    pub theme: Arc<ThemeManager>,
    pub media: MediaInfo,
    pub variant: MediaCardVariant,
    pub show_rating: bool,
    pub show_year: bool,
    pub show_genre: bool,
    pub on_click: Option<String>,
    pub on_long_press: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaCardVariant {
    Poster,    // Vertical poster (movie)
    Landscape, // Landscape (series banner)
    Square,    // Square (channel)
    Compact,   // Small (list view)
    Hero,      // Large hero banner
}

impl MediaCard {
    /// Create new media card
    pub fn new(theme: Arc<ThemeManager>, media: MediaInfo) -> Self {
        Self {
            theme,
            media,
            variant: MediaCardVariant::Poster,
            show_rating: true,
            show_year: true,
            show_genre: true,
            on_click: None,
            on_long_press: None,
        }
    }

    /// Set variant
    pub fn with_variant(mut self, variant: MediaCardVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Set show rating
    pub fn with_rating(mut self, show: bool) -> Self {
        self.show_rating = show;
        self
    }

    /// Set show year
    pub fn with_year(mut self, show: bool) -> Self {
        self.show_year = show;
        self
    }

    /// Set show genre
    pub fn with_genre(mut self, show: bool) -> Self {
        self.show_genre = show;
        self
    }

    /// Set click handler
    pub fn on_click(mut self, action: String) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Set long press handler
    pub fn on_long_press(mut self, action: String) -> Self {
        self.on_long_press = Some(action);
        self
    }

    /// Get aspect ratio for variant
    pub fn aspect_ratio(&self) -> (u32, u32) {
        match self.variant {
            MediaCardVariant::Poster => (2, 3),
            MediaCardVariant::Landscape => (16, 9),
            MediaCardVariant::Square => (1, 1),
            MediaCardVariant::Compact => (16, 9),
            MediaCardVariant::Hero => (16, 9),
        }
    }

    /// Get image URL
    pub fn image_url(&self, size: &str) -> Option<String> {
        self.media
            .poster
            .as_ref()
            .map(|path| format!("https://image.tmdb.org/t/p/{}{}", size, path))
    }

    /// Get backdrop URL
    pub fn backdrop_url(&self, size: &str) -> Option<String> {
        self.media
            .backdrop
            .as_ref()
            .map(|path| format!("https://image.tmdb.org/t/p/{}{}", size, path))
    }

    /// Render
    pub fn render(&self) -> MediaCardRenderData {
        MediaCardRenderData {
            media: self.media.clone(),
            variant: self.variant,
            show_rating: self.show_rating,
            show_year: self.show_year,
            show_genre: self.show_genre,
            on_click: self.on_click.clone(),
            on_long_press: self.on_long_press.clone(),
            aspect_ratio: self.aspect_ratio(),
            image_url: self.image_url("w300"),
            backdrop_url: self.backdrop_url("w780"),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Media card render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MediaCardRenderData {
    pub media: MediaInfo,
    pub variant: MediaCardVariant,
    pub show_rating: bool,
    pub show_year: bool,
    pub show_genre: bool,
    pub on_click: Option<String>,
    pub on_long_press: Option<String>,
    pub aspect_ratio: (u32, u32),
    pub image_url: Option<String>,
    pub backdrop_url: Option<String>,
    pub theme: crate::theme::SlintTheme,
}

/// Media card grid for displaying multiple cards
pub struct MediaCardGrid {
    pub theme: Arc<ThemeManager>,
    pub items: Vec<MediaCard>,
    pub columns: u32,
    pub gap: u32,
}

impl MediaCardGrid {
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            items: Vec::new(),
            columns: 5,
            gap: 16,
        }
    }

    pub fn with_columns(mut self, columns: u32) -> Self {
        self.columns = columns;
        self
    }

    pub fn with_gap(mut self, gap: u32) -> Self {
        self.gap = gap;
        self
    }

    pub fn add_item(&mut self, card: MediaCard) {
        self.items.push(card);
    }

    pub fn add_items(&mut self, cards: Vec<MediaCard>) {
        self.items.extend(cards);
    }

    pub fn render(&self) -> MediaCardGridRenderData {
        MediaCardGridRenderData {
            items: self.items.iter().map(|c| c.render()).collect(),
            columns: self.columns,
            gap: self.gap,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Media card grid render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MediaCardGridRenderData {
    pub items: Vec<MediaCardRenderData>,
    pub columns: u32,
    pub gap: u32,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_media_card() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let media = bit_core::models::MediaInfo {
            id: "movie_123".to_string(),
            type_: bit_core::models::MediaType::Movie,
            title: "Test Movie".to_string(),
            poster: Some("/poster.jpg".to_string()),
            backdrop: Some("/backdrop.jpg".to_string()),
            year: Some(2023),
            rating: Some(8.5),
            genre: vec!["Action".to_string(), "Sci-Fi".to_string()],
            description: Some("Description".to_string()),
            tmdb_id: Some(123),
            addon_id: None,
            stream_url: None,
        };

        let card = MediaCard::new(theme, media);
        assert_eq!(card.variant, MediaCardVariant::Poster);
        assert!(card.image_url("w300").is_some());
    }

    #[test]
    fn test_media_card_grid() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let grid = MediaCardGrid::new(theme).with_columns(4);
        assert_eq!(grid.columns, 4);
    }
}
