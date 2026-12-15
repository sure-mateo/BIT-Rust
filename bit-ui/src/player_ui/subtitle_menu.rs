//! Subtitle Menu Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::components::subtitle_selector::SubtitleSelector;
use crate::theme::ThemeManager;

/// Subtitle track selection menu
pub struct SubtitleMenu {
    pub theme: Arc<ThemeManager>,
    pub selector: SubtitleSelector,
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

impl SubtitleMenu {
    /// Create new subtitle menu
    pub fn new(theme: Arc<ThemeManager>, selector: SubtitleSelector) -> Self {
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
    pub fn render(&self) -> SubtitleMenuRenderData {
        SubtitleMenuRenderData {
            selector: self.selector.render(),
            anchor: self.anchor,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Subtitle menu render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubtitleMenuRenderData {
    pub selector: crate::components::subtitle_selector::SubtitleSelectorRenderData,
    pub anchor: MenuAnchor,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subtitle_menu() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let selector = crate::components::subtitle_selector::SubtitleSelector::new(
            theme.clone(),
            Arc::new(bit_player::SubtitleManager::new()),
        );
        let menu = SubtitleMenu::new(theme, selector);
        assert_eq!(menu.anchor, MenuAnchor::BottomRight);
    }
}
