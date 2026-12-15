//! Divider Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Divider component
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Divider {
    pub theme: Arc<ThemeManager>,
    pub orientation: DividerOrientation,
    pub variant: DividerVariant,
    pub label: Option<String>,
    pub dashed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DividerOrientation {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DividerVariant {
    Default,
    Light,
    Heavy,
    Glass,
}

impl Divider {
    /// Create new divider
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            orientation: DividerOrientation::Horizontal,
            variant: DividerVariant::Default,
            label: None,
            dashed: false,
        }
    }

    /// Set orientation
    pub fn with_orientation(mut self, orientation: DividerOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Set variant
    pub fn with_variant(mut self, variant: DividerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Set label
    pub fn with_label(mut self, label: String) -> Self {
        self.label = Some(label);
        self
    }

    /// Set dashed
    pub fn with_dashed(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self
    }

    /// Get CSS classes
    pub fn classes(&self) -> Vec<String> {
        let mut classes = vec!["divider".to_string()];
        classes.push(format!(
            "divider-{}",
            format!("{:?}", self.orientation).to_lowercase()
        ));
        classes.push(format!(
            "divider-{}",
            format!("{:?}", self.variant).to_lowercase()
        ));
        if self.dashed {
            classes.push("divider-dashed".to_string());
        }
        if self.label.is_some() {
            classes.push("divider-with-label".to_string());
        }
        classes
    }

    /// Render
    pub fn render(&self) -> DividerRenderData {
        DividerRenderData {
            orientation: self.orientation,
            variant: self.variant,
            label: self.label.clone(),
            dashed: self.dashed,
            classes: self.classes(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Divider render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DividerRenderData {
    pub orientation: DividerOrientation,
    pub variant: DividerVariant,
    pub label: Option<String>,
    pub dashed: bool,
    pub classes: Vec<String>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_divider() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let divider = Divider::new(theme)
            .with_orientation(DividerOrientation::Vertical)
            .with_variant(DividerVariant::Glass)
            .with_label("OR".to_string());

        assert_eq!(divider.orientation, DividerOrientation::Vertical);
        assert_eq!(divider.variant, DividerVariant::Glass);
        assert_eq!(divider.label, Some("OR".to_string()));
    }
}
