//! Settings Item Widget Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::screens::settings::{SettingsItem, SettingsItemType};
use crate::theme::ThemeManager;

/// Settings item widget
pub struct SettingsItemWidget {
    pub theme: Arc<ThemeManager>,
    pub item: SettingsItem,
    pub on_change: Option<String>,
}

impl SettingsItemWidget {
    /// Create new settings item widget
    pub fn new(theme: Arc<ThemeManager>, item: SettingsItem) -> Self {
        Self {
            theme,
            item,
            on_change: None,
        }
    }

    /// Set change handler
    pub fn on_change(mut self, action: String) -> Self {
        self.on_change = Some(action);
        self
    }

    /// Get item type
    pub fn item_type(&self) -> SettingsItemType {
        self.item.type_
    }

    /// Get value
    pub fn value(&self) -> &serde_json::Value {
        &self.item.value
    }

    /// Get options
    pub fn options(&self) -> Option<&Vec<serde_json::Value>> {
        self.item.options.as_ref()
    }

    /// Render
    pub fn render(&self) -> SettingsItemRenderData {
        SettingsItemRenderData {
            item: self.item.clone(),
            on_change: self.on_change.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Settings item render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SettingsItemRenderData {
    pub item: SettingsItem,
    pub on_change: Option<String>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_item_widget() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let item = crate::screens::settings::SettingsItem {
            id: "test".to_string(),
            name: "Test".to_string(),
            description: None,
            type_: crate::screens::settings::SettingsItemType::Bool,
            value: serde_json::json!(true),
            options: None,
            min: None,
            max: None,
            step: None,
            requires_restart: false,
        };
        let widget = SettingsItemWidget::new(theme, item);
        assert_eq!(
            widget.item_type(),
            crate::screens::settings::SettingsItemType::Bool
        );
    }
}
