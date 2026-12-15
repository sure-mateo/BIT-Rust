//! Subtitle Track Selector Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use bit_player::{SubtitleManager, SubtitleTrack};

/// Subtitle track selector component
pub struct SubtitleSelector {
    pub theme: Arc<ThemeManager>,
    pub subtitle_manager: Arc<SubtitleManager>,
    pub on_select: Option<String>,
    pub on_toggle: Option<String>,
}

impl SubtitleSelector {
    /// Create new subtitle selector
    pub fn new(theme: Arc<ThemeManager>, subtitle_manager: Arc<SubtitleManager>) -> Self {
        Self {
            theme,
            subtitle_manager,
            on_select: None,
            on_toggle: None,
        }
    }

    /// Set select handler
    pub fn on_select(mut self, action: String) -> Self {
        self.on_select = Some(action);
        self
    }

    /// Set toggle handler
    pub fn on_toggle(mut self, action: String) -> Self {
        self.on_toggle = Some(action);
        self
    }

    /// Get available tracks
    pub fn tracks(&self) -> Vec<SubtitleTrack> {
        self.subtitle_manager.tracks()
    }

    /// Get selected track
    pub fn selected(&self) -> Option<SubtitleTrack> {
        self.subtitle_manager.selected_track_obj()
    }

    /// Check if visible
    pub fn is_visible(&self) -> bool {
        self.subtitle_manager.is_visible()
    }

    /// Select track
    pub fn select(&self, track_id: Option<&str>) {
        match track_id {
            Some(id) => self.subtitle_manager.select_track(id),
            None => self.subtitle_manager.set_visible(false),
        }
    }

    /// Toggle visibility
    pub fn toggle(&self) {
        self.subtitle_manager.toggle_visible();
    }

    /// Render
    pub fn render(&self) -> SubtitleSelectorRenderData {
        SubtitleSelectorRenderData {
            tracks: self.tracks(),
            selected: self.selected(),
            visible: self.is_visible(),
            on_select: self.on_select.clone(),
            on_toggle: self.on_toggle.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Subtitle selector render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubtitleSelectorRenderData {
    pub tracks: Vec<bit_core::models::SubtitleTrack>,
    pub selected: Option<bit_core::models::SubtitleTrack>,
    pub visible: bool,
    pub on_select: Option<String>,
    pub on_toggle: Option<String>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subtitle_selector() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let sm = Arc::new(bit_player::SubtitleManager::new());
        let selector = SubtitleSelector::new(theme, sm);
        assert!(!selector.is_visible());
    }
}
