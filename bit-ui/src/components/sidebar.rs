//! Sidebar Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::{NavigationTarget, LibraryTab, callbacks};
use crate::theme::ThemeManager;
use crate::navigation::NavigationController;

/// Sidebar navigation component
pub struct Sidebar {
    pub navigation: Arc<NavigationController>,
    pub theme: Arc<ThemeManager>,
    pub user_logged_in: bool,
    pub collapsed: bool,
}

impl Sidebar {
    /// Create new sidebar
    pub fn new(
        navigation: Arc<NavigationController>,
        theme: Arc<ThemeManager>,
    ) -> Self {
        Self {
            navigation,
            theme,
            user_logged_in: false,
            collapsed: false,
        }
    }

    /// Set user logged in state
    pub fn set_user_logged_in(&mut self, logged_in: bool) {
        self.user_logged_in = logged_in;
    }

    /// Toggle collapsed state
    pub fn toggle_collapsed(&mut self) {
        self.collapsed = !self.collapsed;
    }

    /// Get sidebar items
    pub fn items(&self) -> Vec<SidebarItem> {
        let mut items = vec![
            SidebarItem {
                id: "home".to_string(),
                label: "Home".to_string(),
                icon: "home".to_string(),
                target: NavigationTarget::Home,
                badge: None,
            },
            SidebarItem {
                id: "live".to_string(),
                label: "Live TV".to_string(),
                icon: "tv".to_string(),
                target: NavigationTarget::Live,
                badge: None,
            },
            SidebarItem {
                id: "movies".to_string(),
                label: "Movies".to_string(),
                icon: "film".to_string(),
                target: NavigationTarget::Movies,
                badge: None,
            },
            SidebarItem {
                id: "series".to_string(),
                label: "Series".to_string(),
                icon: "tv".to_string(),
                target: NavigationTarget::Series,
                badge: None,
            },
        ];

        // Library sub-items
        if self.user_logged_in {
            items.push(SidebarItem {
                id: "library".to_string(),
                label: "Library".to_string(),
                icon: "book-open".to_string(),
                target: NavigationTarget::Library(LibraryTab::Favorites),
                badge: None,
            });

            items.extend(vec![
                SidebarItem {
                    id: "favorites".to_string(),
                    label: "Favorites".to_string(),
                    icon: "heart".to_string(),
                    target: NavigationTarget::Library(LibraryTab::Favorites),
                    badge: None,
                },
                SidebarItem {
                    id: "history".to_string(),
                    label: "Watch History".to_string(),
                    icon: "clock".to_string(),
                    target: NavigationTarget::Library(LibraryTab::WatchHistory),
                    badge: None,
                },
                SidebarItem {
                    id: "watchlist".to_string(),
                    label: "Watchlist".to_string(),
                    icon: "bookmark".to_string(),
                    target: NavigationTarget::Library(LibraryTab::Watchlist),
                    badge: None,
                },
                SidebarItem {
                    id: "continue".to_string(),
                    label: "Continue Watching".to_string(),
                    icon: "play-circle".to_string(),
                    target: NavigationTarget::Library(LibraryTab::ContinueWatching),
                    badge: None,
                },
                SidebarItem {
                    id: "playlists".to_string(),
                    label: "Playlists".to_string(),
                    icon: "list-music".to_string(),
                    target: NavigationTarget::Library(LibraryTab::Playlists),
                    badge: None,
                },
            ]);
        }

        items.push(SidebarItem {
            id: "search".to_string(),
            label: "Search".to_string(),
            icon: "search".to_string(),
            target: NavigationTarget::Search,
            badge: None,
        });

        items.push(SidebarItem {
            id: "settings".to_string(),
            label: "Settings".to_string(),
            icon: "settings".to_string(),
            target: NavigationTarget::Settings,
            badge: None,
        });

        if self.user_logged_in {
            items.push(SidebarItem {
                id: "account".to_string(),
                label: "Account".to_string(),
                icon: "user".to_string(),
                target: NavigationTarget::Account,
                badge: None,
            });
        }

        items
    }

    /// Handle item click
    pub fn on_item_click(&self, item: &SidebarItem) {
        callbacks::navigate(item.target.clone());
    }

    /// Render sidebar (for Slint)
    pub fn render(&self) -> SidebarRenderData {
        SidebarRenderData {
            items: self.items(),
            collapsed: self.collapsed,
            user_logged_in: self.user_logged_in,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Sidebar item
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SidebarItem {
    pub id: String,
    pub label: String,
    pub icon: String,
    pub target: NavigationTarget,
    pub badge: Option<String>,
}

/// Sidebar render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SidebarRenderData {
    pub items: Vec<SidebarItem>,
    pub collapsed: bool,
    pub user_logged_in: bool,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sidebar_items() {
        let nav = Arc::new(crate::navigation::NavigationController::new());
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let sidebar = Sidebar::new(nav, theme);

        let items = sidebar.items();
        assert!(!items.is_empty());
        assert!(items.iter().any(|i| i.id == "home"));
        assert!(items.iter().any(|i| i.id == "settings"));
    }
}