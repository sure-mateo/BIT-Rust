//! Button Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Button component
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Button {
    pub theme: Arc<ThemeManager>,
    pub label: String,
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub icon: Option<String>,
    pub disabled: bool,
    pub loading: bool,
    pub full_width: bool,
    pub on_click: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Outline,
    Ghost,
    Destructive,
    Success,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonSize {
    Small,
    Medium,
    Large,
    Icon,
}

impl Button {
    /// Create new button
    pub fn new(theme: Arc<ThemeManager>, label: String) -> Self {
        Self {
            theme,
            label,
            variant: ButtonVariant::Primary,
            size: ButtonSize::Medium,
            icon: None,
            disabled: false,
            loading: false,
            full_width: false,
            on_click: None,
        }
    }

    /// Set variant
    pub fn with_variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Set size
    pub fn with_size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Set icon
    pub fn with_icon(mut self, icon: String) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Set disabled
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set loading
    pub fn with_loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Set full width
    pub fn with_full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Set click handler
    pub fn on_click(mut self, action: String) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Get CSS classes
    pub fn classes(&self) -> Vec<String> {
        let mut classes = vec!["btn".to_string()];
        classes.push(format!(
            "btn-{}",
            format!("{:?}", self.variant).to_lowercase()
        ));
        classes.push(format!("btn-{}", format!("{:?}", self.size).to_lowercase()));
        if self.full_width {
            classes.push("btn-full-width".to_string());
        }
        if self.disabled {
            classes.push("btn-disabled".to_string());
        }
        if self.loading {
            classes.push("btn-loading".to_string());
        }
        classes
    }

    /// Render
    pub fn render(&self) -> ButtonRenderData {
        ButtonRenderData {
            label: self.label.clone(),
            variant: self.variant,
            size: self.size,
            icon: self.icon.clone(),
            disabled: self.disabled,
            loading: self.loading,
            full_width: self.full_width,
            on_click: self.on_click.clone(),
            classes: self.classes(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Button render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ButtonRenderData {
    pub label: String,
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub icon: Option<String>,
    pub disabled: bool,
    pub loading: bool,
    pub full_width: bool,
    pub on_click: Option<String>,
    pub classes: Vec<String>,
    pub theme: crate::theme::SlintTheme,
}

/// Button group for multiple buttons
pub struct ButtonGroup {
    pub theme: Arc<ThemeManager>,
    pub buttons: Vec<Button>,
    pub orientation: ButtonGroupOrientation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonGroupOrientation {
    Horizontal,
    Vertical,
}

impl ButtonGroup {
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            buttons: Vec::new(),
            orientation: ButtonGroupOrientation::Horizontal,
        }
    }

    pub fn add_button(&mut self, button: Button) {
        self.buttons.push(button);
    }

    pub fn render(&self) -> ButtonGroupRenderData {
        ButtonGroupRenderData {
            buttons: self.buttons.iter().map(|b| b.render()).collect(),
            orientation: self.orientation,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Button group render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ButtonGroupRenderData {
    pub buttons: Vec<ButtonRenderData>,
    pub orientation: ButtonGroupOrientation,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_button() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let button = Button::new(theme, "Click Me".to_string())
            .with_variant(ButtonVariant::Primary)
            .with_size(ButtonSize::Large);

        assert_eq!(button.variant, ButtonVariant::Primary);
        assert_eq!(button.size, ButtonSize::Large);
        assert!(button.classes().contains(&"btn-primary".to_string()));
    }

    #[test]
    fn test_button_group() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let mut group = ButtonGroup::new(theme);
        group.add_button(Button::new(group.theme.clone(), "OK".to_string()));
        group.add_button(
            Button::new(group.theme.clone(), "Cancel".to_string())
                .with_variant(ButtonVariant::Secondary),
        );
        assert_eq!(group.buttons.len(), 2);
    }
}
