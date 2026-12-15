//! Quality Selector Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use bit_player::{Quality, QualityManager};

/// Quality selector component
pub struct QualitySelector {
    pub theme: Arc<ThemeManager>,
    pub quality_manager: Arc<QualityManager>,
    pub on_select: Option<String>,
}

impl QualitySelector {
    /// Create new quality selector
    pub fn new(theme: Arc<ThemeManager>, quality_manager: Arc<QualityManager>) -> Self {
        Self {
            theme,
            quality_manager,
            on_select: None,
        }
    }

    /// Set select handler
    pub fn on_select(mut self, action: String) -> Self {
        self.on_select = Some(action);
        self
    }

    /// Get available qualities
    pub fn qualities(&self) -> Vec<Quality> {
        self.quality_manager.qualities()
    }

    /// Get selected quality
    pub fn selected(&self) -> Option<Quality> {
        self.quality_manager.selected_quality_obj()
    }

    /// Check if auto quality
    pub fn is_auto(&self) -> bool {
        self.quality_manager.is_auto_quality()
    }

    /// Select quality
    pub fn select(&self, quality_id: &str) {
        self.quality_manager.select_quality(quality_id);
    }

    /// Toggle auto quality
    pub fn toggle_auto(&self) {
        let current = self.quality_manager.is_auto_quality();
        self.quality_manager.set_auto_quality(!current);
    }

    /// Render
    pub fn render(&self) -> QualitySelectorRenderData {
        QualitySelectorRenderData {
            qualities: self.qualities(),
            selected: self.selected(),
            is_auto: self.is_auto(),
            on_select: self.on_select.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Quality selector render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QualitySelectorRenderData {
    pub qualities: Vec<Quality>,
    pub selected: Option<Quality>,
    pub is_auto: bool,
    pub on_select: Option<String>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quality_selector() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let qm = Arc::new(bit_player::QualityManager::new());
        let selector = QualitySelector::new(theme, qm);
        assert!(selector.qualities().is_empty());
    }
}
