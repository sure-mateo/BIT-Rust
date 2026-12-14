//! Header Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::{NavigationTarget, callbacks};
use crate::theme::ThemeManager;
use crate::navigation::NavigationController;

/// Header/Toolbar component
pub struct Header {
    pub navigation: Arc<NavigationController>,
    pub theme: Arc<ThemeManager>,
    pub title: String,
    pub show_search: bool,
    pub show_profile: bool,
    pub user_name: Option<String>,
    pub user_avatar: Option<String>,
}

impl Header {
    /// Create new header
    pub fn new(
        navigation: Arc<NavigationController>,
        theme: Arc<ThemeManager>,
    ) -> Self {
        Self {
            navigation,
            theme,
            title: "BIT Live".to_string(),
            show_search: true,
            show_profile: true,
            user_name: None,
            user_avatar: None,
        }
    }

    /// Set title
    pub fn set_title(&mut self, title: String) {
        self.title = title;
    }

    /// Set user info
    pub fn set_user(&mut self, name: Option<String>, avatar: Option<String>) {
        self.user_name = name;
        self.user_avatar = avatar;
    }

    /// Get header actions
    pub fn actions(&self) -> Vec<HeaderAction> {
        let mut actions = vec![];

        if self.show_search {
            actions.push(HeaderAction {
                id: "search".to_string(),
                icon: "search".to_string(),
                label: "Search".to_string(),
                action: HeaderActionType::Search,
            });
        }

        if self.show_profile {
            actions.push(HeaderAction {
                id: "profile".to_string(),
                icon: "user".to_string(),
                label: "Profile".to_string(),
                action: HeaderActionType::Profile,
            });
        }

        actions.push(HeaderAction {
            id: "settings".to_string(),
            icon: "settings".to_string(),
            label: "Settings".to_string(),
            action: HeaderActionType::Settings,
        });

        actions
    }

    /// Handle action click
    pub fn on_action_click(&self, action: &HeaderAction) {
        match action.action {
            HeaderActionType::Search => {
                // Focus search input
            }
            HeaderActionType::Profile => {
                callbacks::navigate(NavigationTarget::Account);
            }
            HeaderActionType::Settings => {
                callbacks::navigate(NavigationTarget::Settings);
            }
        }
    }

    /// Render header
    pub fn render(&self) -> HeaderRenderData {
        HeaderRenderData {
            title: self.title.clone(),
            actions: self.actions(),
            user_name: self.user_name.clone(),
            user_avatar: self.user_avatar.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Header action
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HeaderAction {
    pub id: String,
    pub icon: String,
    pub label: String,
    pub action: HeaderActionType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeaderActionType {
    Search,
    Profile,
    Settings,
    Notifications,
    Cast,
}

/// Header render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HeaderRenderData {
    pub title: String,
    pub actions: Vec<HeaderAction>,
    pub user_name: Option<String>,
    pub user_avatar: Option<String>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_actions() {
        let nav = Arc::new(crate::navigation::NavigationController::new());
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let header = Header::new(nav, theme);

        let actions = header.actions();
        assert!(actions.iter().any(|a| a.id == "search"));
        assert!(actions.iter().any(|a| a.id == "settings"));
    }
}