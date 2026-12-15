//! Audio Menu Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::components::audio_selector::AudioSelector;
use crate::theme::ThemeManager;

/// Audio track selection menu
pub struct AudioMenu {
    pub theme: Arc<ThemeManager>,
    pub selector: AudioSelector,
    pub anchor: MenuAnchor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MenuAnchor {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Left,
    Right,
}

impl AudioMenu {
    /// Create new audio menu
    pub fn new(theme: Arc<ThemeManager>, selector: AudioSelector) -> Self {
        Self {
            theme,
            selector,
            anchor: MenuAnchor::BottomRight,
        }
    }

    /// Set anchor
    pub fn with_anchor(mut self, anchor: MenuAnchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Render
    pub fn render(&self) -> AudioMenuRenderData {
        AudioMenuRenderData {
            selector: self.selector.render(),
            anchor: self.anchor,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Audio menu render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AudioMenuRenderData {
    pub selector: crate::components::audio_selector::AudioSelectorRenderData,
    pub anchor: MenuAnchor,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_menu() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let selector = crate::components::audio_selector::AudioSelector::new(
            theme.clone(),
            Arc::new(bit_player::AudioTrackManager::new()),
        );
        let menu = AudioMenu::new(theme, selector);
        assert_eq!(menu.anchor, MenuAnchor::BottomRight);
    }
}
