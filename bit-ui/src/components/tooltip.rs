//! Tooltip Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Tooltip component
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Tooltip {
    pub theme: Arc<ThemeManager>,
    pub id: String,
    pub content: String,
    pub position: TooltipPosition,
    pub delay: u32, // milliseconds
    pub disabled: bool,
    pub interactive: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TooltipPosition {
    Top,
    Bottom,
    Left,
    Right,
    TopStart,
    TopEnd,
    BottomStart,
    BottomEnd,
    LeftStart,
    LeftEnd,
    RightStart,
    RightEnd,
}

impl Tooltip {
    /// Create new tooltip
    pub fn new(theme: Arc<ThemeManager>, id: String, content: String) -> Self {
        Self {
            theme,
            id,
            content,
            position: TooltipPosition::Top,
            delay: 200,
            disabled: false,
            interactive: false,
        }
    }

    /// Set position
    pub fn with_position(mut self, position: TooltipPosition) -> Self {
        self.position = position;
        self
    }

    /// Set delay
    pub fn with_delay(mut self, delay: u32) -> Self {
        self.delay = delay;
        self
    }

    /// Set disabled
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set interactive
    pub fn with_interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Get CSS classes
    pub fn classes(&self) -> Vec<String> {
        let mut classes = vec!["tooltip".to_string()];
        classes.push(format!(
            "tooltip-{}",
            format!("{:?}", self.position).to_lowercase()
        ));
        if self.disabled {
            classes.push("tooltip-disabled".to_string());
        }
        if self.interactive {
            classes.push("tooltip-interactive".to_string());
        }
        classes
    }

    /// Render
    pub fn render(&self) -> TooltipRenderData {
        TooltipRenderData {
            id: self.id.clone(),
            content: self.content.clone(),
            position: self.position,
            delay: self.delay,
            disabled: self.disabled,
            interactive: self.interactive,
            classes: self.classes(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Tooltip render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TooltipRenderData {
    pub id: String,
    pub content: String,
    pub position: TooltipPosition,
    pub delay: u32,
    pub disabled: bool,
    pub interactive: bool,
    pub classes: Vec<String>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tooltip() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let tooltip = Tooltip::new(theme, "tooltip1".to_string(), "Tooltip content".to_string())
            .with_position(TooltipPosition::Bottom);

        assert_eq!(tooltip.position, TooltipPosition::Bottom);
    }
}
