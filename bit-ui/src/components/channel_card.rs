//! Channel Card Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use bit_core::models::Channel;

/// Channel card component for Live TV
pub struct ChannelCard {
    pub theme: Arc<ThemeManager>,
    pub channel: Channel,
    pub variant: ChannelCardVariant,
    pub show_category: bool,
    pub show_quality: bool,
    pub show_favorite: bool,
    pub is_favorite: bool,
    pub on_click: Option<String>,
    pub on_favorite_toggle: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelCardVariant {
    Grid,     // Grid view with logo
    List,     // List view with details
    Compact,  // Compact for EPG
    Featured, // Large featured channel
}

impl ChannelCard {
    /// Create new channel card
    pub fn new(theme: Arc<ThemeManager>, channel: Channel) -> Self {
        Self {
            theme,
            channel,
            variant: ChannelCardVariant::Grid,
            show_category: true,
            show_quality: true,
            show_favorite: true,
            is_favorite: false,
            on_click: None,
            on_favorite_toggle: None,
        }
    }

    /// Set variant
    pub fn with_variant(mut self, variant: ChannelCardVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Set favorite state
    pub fn with_favorite(mut self, is_favorite: bool) -> Self {
        self.is_favorite = is_favorite;
        self
    }

    /// Set click handler
    pub fn on_click(mut self, action: String) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Set favorite toggle handler
    pub fn on_favorite_toggle(mut self, action: String) -> Self {
        self.on_favorite_toggle = Some(action);
        self
    }

    /// Get logo URL
    pub fn logo_url(&self) -> Option<String> {
        self.channel.cover_image.clone()
    }

    /// Get quality label
    pub fn quality_label(&self) -> String {
        self.channel
            .quality
            .clone()
            .unwrap_or_else(|| "Auto".to_string())
    }

    /// Get category label
    pub fn category_label(&self) -> String {
        self.channel
            .category
            .clone()
            .unwrap_or_else(|| "General".to_string())
    }

    /// Check if NSFW
    pub fn is_nsfw(&self) -> bool {
        self.channel.is_nsfw
    }

    /// Render
    pub fn render(&self) -> ChannelCardRenderData {
        ChannelCardRenderData {
            channel: self.channel.clone(),
            variant: self.variant,
            show_category: self.show_category,
            show_quality: self.show_quality,
            show_favorite: self.show_favorite,
            is_favorite: self.is_favorite,
            on_click: self.on_click.clone(),
            on_favorite_toggle: self.on_favorite_toggle.clone(),
            logo_url: self.logo_url(),
            quality_label: self.quality_label(),
            category_label: self.category_label(),
            is_nsfw: self.is_nsfw(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Channel card render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ChannelCardRenderData {
    pub channel: Channel,
    pub variant: ChannelCardVariant,
    pub show_category: bool,
    pub show_quality: bool,
    pub show_favorite: bool,
    pub is_favorite: bool,
    pub on_click: Option<String>,
    pub on_favorite_toggle: Option<String>,
    pub logo_url: Option<String>,
    pub quality_label: String,
    pub category_label: String,
    pub is_nsfw: bool,
    pub theme: crate::theme::SlintTheme,
}

/// Channel grid for displaying multiple channels
pub struct ChannelGrid {
    pub theme: Arc<ThemeManager>,
    pub items: Vec<ChannelCard>,
    pub columns: u32,
    pub gap: u32,
}

impl ChannelGrid {
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            items: Vec::new(),
            columns: 4,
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

    pub fn add_item(&mut self, card: ChannelCard) {
        self.items.push(card);
    }

    pub fn add_items(&mut self, cards: Vec<ChannelCard>) {
        self.items.extend(cards);
    }

    pub fn render(&self) -> ChannelGridRenderData {
        ChannelGridRenderData {
            items: self.items.iter().map(|c| c.render()).collect(),
            columns: self.columns,
            gap: self.gap,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Channel grid render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ChannelGridRenderData {
    pub items: Vec<ChannelCardRenderData>,
    pub columns: u32,
    pub gap: u32,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_channel_card() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let channel = bit_core::models::Channel {
            id: 1,
            name: "Test Channel".to_string(),
            stream_url: "http://stream.m3u8".to_string(),
            cover_image: Some("http://logo.png".to_string()),
            category: Some("Sports".to_string()),
            tvg_id: Some("test.sports".to_string()),
            group_title: Some("Sports".to_string()),
            language: Some("en".to_string()),
            country: Some("US".to_string()),
            is_nsfw: false,
            quality: Some("1080p".to_string()),
            codec: Some("h264".to_string()),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        let card = ChannelCard::new(theme, channel);
        assert_eq!(card.variant, ChannelCardVariant::Grid);
        assert_eq!(card.category_label(), "Sports");
        assert_eq!(card.quality_label(), "1080p");
    }

    #[test]
    fn test_channel_grid() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let grid = ChannelGrid::new(theme).with_columns(3);
        assert_eq!(grid.columns, 3);
    }
}
