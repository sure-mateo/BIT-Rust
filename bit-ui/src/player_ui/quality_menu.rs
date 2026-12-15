//! Quality Menu Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::components::quality_selector::QualitySelector;
use crate::theme::ThemeManager;

/// Quality selection menu
pub struct QualityMenu {
    pub theme: Arc<ThemeManager>,
    pub selector: QualitySelector,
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

impl QualityMenu {
    /// Create new quality menu
    pub fn new(theme: Arc<ThemeManager>, selector: QualitySelector) -> Self {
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
    pub fn render(&self) -> QualityMenuRenderData {
        QualityMenuRenderData {
            selector: self.selector.render(),
            anchor: self.anchor,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Quality menu render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QualityMenuRenderData {
    pub selector: crate::components::quality_selector::QualitySelectorRenderData,
    pub anchor: MenuAnchor,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quality_menu() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let selector = crate::components::quality_selector::QualitySelector::new(
            theme.clone(),
            Arc::new(bit_player::QualityManager::new()),
        );
        let menu = QualityMenu::new(theme, selector);
        assert_eq!(menu.anchor, MenuAnchor::BottomRight);
    }
}
