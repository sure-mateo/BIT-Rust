//! Toggle Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Toggle switch component
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Toggle {
    pub theme: Arc<ThemeManager>,
    pub id: String,
    pub label: Option<String>,
    pub checked: bool,
    pub disabled: bool,
    pub size: ToggleSize,
    pub on_change: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToggleSize {
    Small,
    Medium,
    Large,
}

impl Toggle {
    /// Create new toggle
    pub fn new(theme: Arc<ThemeManager>, id: String) -> Self {
        Self {
            theme,
            id,
            label: None,
            checked: false,
            disabled: false,
            size: ToggleSize::Medium,
            on_change: None,
        }
    }

    /// Set label
    pub fn with_label(mut self, label: String) -> Self {
        self.label = Some(label);
        self
    }

    /// Set checked
    pub fn with_checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Set disabled
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set size
    pub fn with_size(mut self, size: ToggleSize) -> Self {
        self.size = size;
        self
    }

    /// Set change handler
    pub fn on_change(mut self, action: String) -> Self {
        self.on_change = Some(action);
        self
    }

    /// Toggle value
    pub fn toggle(&mut self) {
        if !self.disabled {
            self.checked = !self.checked;
        }
    }

    /// Get CSS classes
    pub fn classes(&self) -> Vec<String> {
        let mut classes = vec!["toggle".to_string()];
        classes.push(format!(
            "toggle-{}",
            format!("{:?}", self.size).to_lowercase()
        ));
        if self.checked {
            classes.push("toggle-checked".to_string());
        }
        if self.disabled {
            classes.push("toggle-disabled".to_string());
        }
        classes
    }

    /// Render
    pub fn render(&self) -> ToggleRenderData {
        ToggleRenderData {
            id: self.id.clone(),
            label: self.label.clone(),
            checked: self.checked,
            disabled: self.disabled,
            size: self.size,
            on_change: self.on_change.clone(),
            classes: self.classes(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Toggle render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToggleRenderData {
    pub id: String,
    pub label: Option<String>,
    pub checked: bool,
    pub disabled: bool,
    pub size: ToggleSize,
    pub on_change: Option<String>,
    pub classes: Vec<String>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_toggle() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let toggle = Toggle::new(theme, "dark_mode".to_string())
            .with_label("Dark Mode".to_string())
            .with_checked(true);

        assert!(toggle.checked);
        assert!(toggle.classes().contains(&"toggle-checked".to_string()));
    }
}
