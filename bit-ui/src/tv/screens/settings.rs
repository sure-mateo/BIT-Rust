//! TV Settings Screen

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// TV settings screen with large UI elements
pub struct TvSettingsScreen {
    pub theme: Arc<ThemeManager>,
    pub categories: Vec<SettingsCategory>,
    pub selected_category: usize,
    pub selected_item: Option<usize>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SettingsCategory {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub items: Vec<SettingsItem>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SettingsItem {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub value: String,
    pub type_: SettingsItemType,
    pub options: Vec<String>,
    pub action: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingsItemType {
    Toggle,
    Select,
    Action,
    Text,
    Number,
}

impl TvSettingsScreen {
    /// Create new TV settings screen
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            categories: Vec::new(),
            selected_category: 0,
            selected_item: None,
        }
    }

    /// Load settings
    pub async fn load(&mut self) -> Result<()> {
        self.categories = vec![
            SettingsCategory {
                id: "general".to_string(),
                name: "General".to_string(),
                icon: "gear".to_string(),
                items: vec![
                    SettingsItem {
                        id: "language".to_string(),
                        name: "Language".to_string(),
                        description: Some("App language".to_string()),
                        value: "English".to_string(),
                        type_: SettingsItemType::Select,
                        options: vec![
                            "English".to_string(),
                            "العربية".to_string(),
                            "Français".to_string(),
                            "Español".to_string(),
                        ],
                        action: Some("change_language".to_string()),
                    },
                    SettingsItem {
                        id: "theme".to_string(),
                        name: "Theme".to_string(),
                        description: Some("Color theme".to_string()),
                        value: "Dark".to_string(),
                        type_: SettingsItemType::Select,
                        options: vec![
                            "Dark".to_string(),
                            "Light".to_string(),
                            "System".to_string(),
                        ],
                        action: Some("change_theme".to_string()),
                    },
                    SettingsItem {
                        id: "density".to_string(),
                        name: "UI Density".to_string(),
                        description: Some("Full or Lite mode".to_string()),
                        value: "Full".to_string(),
                        type_: SettingsItemType::Select,
                        options: vec!["Full".to_string(), "Lite".to_string()],
                        action: Some("change_density".to_string()),
                    },
                ],
            },
            SettingsCategory {
                id: "player".to_string(),
                name: "Player".to_string(),
                icon: "play-circle".to_string(),
                items: vec![
                    SettingsItem {
                        id: "hw_accel".to_string(),
                        name: "Hardware Acceleration".to_string(),
                        description: Some("GPU video decoding".to_string()),
                        value: "On".to_string(),
                        type_: SettingsItemType::Toggle,
                        options: vec![],
                        action: Some("toggle_hw_accel".to_string()),
                    },
                    SettingsItem {
                        id: "auto_quality".to_string(),
                        name: "Auto Quality".to_string(),
                        description: Some("Automatic quality selection".to_string()),
                        value: "On".to_string(),
                        type_: SettingsItemType::Toggle,
                        options: vec![],
                        action: Some("toggle_auto_quality".to_string()),
                    },
                    SettingsItem {
                        id: "subtitles".to_string(),
                        name: "Default Subtitles".to_string(),
                        description: Some("Preferred subtitle language".to_string()),
                        value: "English".to_string(),
                        type_: SettingsItemType::Select,
                        options: vec![
                            "Off".to_string(),
                            "English".to_string(),
                            "Arabic".to_string(),
                            "Auto".to_string(),
                        ],
                        action: Some("change_subtitles".to_string()),
                    },
                ],
            },
            SettingsCategory {
                id: "network".to_string(),
                name: "Network".to_string(),
                icon: "wifi".to_string(),
                items: vec![
                    SettingsItem {
                        id: "clear_cache".to_string(),
                        name: "Clear Cache".to_string(),
                        description: Some("Free up storage space".to_string()),
                        value: "".to_string(),
                        type_: SettingsItemType::Action,
                        options: vec![],
                        action: Some("clear_cache".to_string()),
                    },
                    SettingsItem {
                        id: "proxy".to_string(),
                        name: "Proxy Settings".to_string(),
                        description: Some("Configure proxy".to_string()),
                        value: "".to_string(),
                        type_: SettingsItemType::Action,
                        options: vec![],
                        action: Some("configure_proxy".to_string()),
                    },
                ],
            },
            SettingsCategory {
                id: "account".to_string(),
                name: "Account".to_string(),
                icon: "user".to_string(),
                items: vec![
                    SettingsItem {
                        id: "sync".to_string(),
                        name: "Sync Data".to_string(),
                        description: Some("Sync across devices".to_string()),
                        value: "Off".to_string(),
                        type_: SettingsItemType::Toggle,
                        options: vec![],
                        action: Some("toggle_sync".to_string()),
                    },
                    SettingsItem {
                        id: "logout".to_string(),
                        name: "Sign Out".to_string(),
                        description: Some("Log out of your account".to_string()),
                        value: "".to_string(),
                        type_: SettingsItemType::Action,
                        options: vec![],
                        action: Some("logout".to_string()),
                    },
                ],
            },
            SettingsCategory {
                id: "advanced".to_string(),
                name: "Advanced".to_string(),
                icon: "terminal".to_string(),
                items: vec![
                    SettingsItem {
                        id: "updates".to_string(),
                        name: "Check for Updates".to_string(),
                        description: Some("Check for app updates".to_string()),
                        value: "".to_string(),
                        type_: SettingsItemType::Action,
                        options: vec![],
                        action: Some("check_updates".to_string()),
                    },
                    SettingsItem {
                        id: "debug".to_string(),
                        name: "Debug Info".to_string(),
                        description: Some("View debug information".to_string()),
                        value: "".to_string(),
                        type_: SettingsItemType::Action,
                        options: vec![],
                        action: Some("show_debug".to_string()),
                    },
                    SettingsItem {
                        id: "reset".to_string(),
                        name: "Reset App".to_string(),
                        description: Some("Reset to factory defaults".to_string()),
                        value: "".to_string(),
                        type_: SettingsItemType::Action,
                        options: vec![],
                        action: Some("reset_app".to_string()),
                    },
                ],
            },
        ];

        Ok(())
    }

    /// Navigate categories
    pub fn move_category(&mut self, direction: i32) {
        let new = (self.selected_category as i32 + direction)
            .clamp(0, self.categories.len() as i32 - 1) as usize;
        self.selected_category = new;
        self.selected_item = None;
    }

    /// Navigate items
    pub fn move_item(&mut self, direction: i32) {
        let cat = &self.categories[self.selected_category];
        if cat.items.is_empty() {
            return;
        }

        let current = self.selected_item.unwrap_or(0);
        let new = (current as i32 + direction).clamp(0, cat.items.len() as i32 - 1) as usize;
        self.selected_item = Some(new);
    }

    /// Select current item
    pub fn select_item(&self) -> Option<String> {
        if let Some(item_idx) = self.selected_item {
            self.categories[self.selected_category].items[item_idx]
                .action
                .clone()
        } else {
            None
        }
    }

    /// Toggle boolean setting
    pub fn toggle_setting(&mut self) -> Option<String> {
        if let Some(item_idx) = self.selected_item {
            let item = &mut self.categories[self.selected_category].items[item_idx];
            if item.type_ == SettingsItemType::Toggle {
                item.value = if item.value == "On" {
                    "Off".to_string()
                } else {
                    "On".to_string()
                };
                return item.action.clone();
            }
        }
        None
    }

    /// Change select setting
    pub fn change_select(&mut self, direction: i32) -> Option<String> {
        if let Some(item_idx) = self.selected_item {
            let item = &mut self.categories[self.selected_category].items[item_idx];
            if item.type_ == SettingsItemType::Select && !item.options.is_empty() {
                let current_idx = item
                    .options
                    .iter()
                    .position(|o| o == &item.value)
                    .unwrap_or(0);
                let new_idx = (current_idx as i32 + direction)
                    .clamp(0, item.options.len() as i32 - 1) as usize;
                item.value = item.options[new_idx].clone();
                return item.action.clone();
            }
        }
        None
    }

    /// Render settings screen
    pub fn render(&self) -> TvSettingsScreenRenderData {
        TvSettingsScreenRenderData {
            categories: self.categories.clone(),
            selected_category: self.selected_category,
            selected_item: self.selected_item,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// TV settings screen render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TvSettingsScreenRenderData {
    pub categories: Vec<SettingsCategory>,
    pub selected_category: usize,
    pub selected_item: Option<usize>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_tv_settings_screen() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let mut screen = TvSettingsScreen::new(theme);
        screen.load().await.unwrap();

        assert_eq!(screen.categories.len(), 5);
        assert_eq!(screen.selected_category, 0);
    }
}
