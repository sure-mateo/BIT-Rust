//! Tab Bar Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use crate::{NavigationTarget, callbacks};

/// Tab bar for top-level navigation
pub struct TabBar {
    pub theme: Arc<ThemeManager>,
    pub tabs: Vec<TabItem>,
    pub active_tab: String,
}

impl TabBar {
    /// Create new tab bar
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            tabs: Self::default_tabs(),
            active_tab: "home".to_string(),
        }
    }

    /// Default tabs
    fn default_tabs() -> Vec<TabItem> {
        vec![
            TabItem {
                id: "home".to_string(),
                label: "Home".to_string(),
                icon: "home".to_string(),
                target: NavigationTarget::Home,
            },
            TabItem {
                id: "live".to_string(),
                label: "Live TV".to_string(),
                icon: "tv".to_string(),
                target: NavigationTarget::Live,
            },
            TabItem {
                id: "movies".to_string(),
                label: "Movies".to_string(),
                icon: "film".to_string(),
                target: NavigationTarget::Movies,
            },
            TabItem {
                id: "series".to_string(),
                label: "Series".to_string(),
                icon: "tv".to_string(),
                target: NavigationTarget::Series,
            },
            TabItem {
                id: "library".to_string(),
                label: "Library".to_string(),
                icon: "book-open".to_string(),
                target: NavigationTarget::Library(crate::LibraryTab::Favorites),
            },
        ]
    }

    /// Set tabs
    pub fn set_tabs(&mut self, tabs: Vec<TabItem>) {
        self.tabs = tabs;
    }

    /// Set active tab
    pub fn set_active(&mut self, tab_id: &str) {
        self.active_tab = tab_id.to_string();
    }

    /// Get active tab
    pub fn active(&self) -> Option<&TabItem> {
        self.tabs.iter().find(|t| t.id == self.active_tab)
    }

    /// Handle tab click
    pub fn on_tab_click(&self, tab: &TabItem) {
        callbacks::navigate(tab.target.clone());
    }

    /// Render tab bar
    pub fn render(&self) -> TabBarRenderData {
        TabBarRenderData {
            tabs: self.tabs.clone(),
            active_tab: self.active_tab.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Tab item
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TabItem {
    pub id: String,
    pub label: String,
    pub icon: String,
    pub target: NavigationTarget,
}

/// Tab bar render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TabBarRenderData {
    pub tabs: Vec<TabItem>,
    pub active_tab: String,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tab_bar() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let tab_bar = TabBar::new(theme);

        assert_eq!(tab_bar.tabs.len(), 5);
        assert_eq!(tab_bar.active_tab, "home");
    }
}
