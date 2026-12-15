//! Empty State Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Empty state component
pub struct EmptyState {
    pub theme: Arc<ThemeManager>,
    pub icon: String,
    pub title: String,
    pub description: String,
    pub action: Option<EmptyStateAction>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EmptyStateAction {
    pub label: String,
    pub action: String, // Action identifier
}

impl EmptyState {
    /// Create new empty state
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            icon: "inbox".to_string(),
            title: "Nothing here".to_string(),
            description: "No content to display".to_string(),
            action: None,
        }
    }

    /// Set icon
    pub fn with_icon(mut self, icon: String) -> Self {
        self.icon = icon;
        self
    }

    /// Set title
    pub fn with_title(mut self, title: String) -> Self {
        self.title = title;
        self
    }

    /// Set description
    pub fn with_description(mut self, description: String) -> Self {
        self.description = description;
        self
    }

    /// Set action
    pub fn with_action(mut self, label: String, action: String) -> Self {
        self.action = Some(EmptyStateAction { label, action });
        self
    }

    /// Preset: No favorites
    pub fn no_favorites(theme: Arc<ThemeManager>) -> Self {
        Self::new(theme)
            .with_icon("heart".to_string())
            .with_title("No Favorites Yet".to_string())
            .with_description(
                "Add channels to your favorites by clicking the heart icon".to_string(),
            )
    }

    /// Preset: No watch history
    pub fn no_history(theme: Arc<ThemeManager>) -> Self {
        Self::new(theme)
            .with_icon("clock".to_string())
            .with_title("No Watch History".to_string())
            .with_description("Your watch history will appear here".to_string())
    }

    /// Preset: No watchlist
    pub fn no_watchlist(theme: Arc<ThemeManager>) -> Self {
        Self::new(theme)
            .with_icon("bookmark".to_string())
            .with_title("Watchlist Empty".to_string())
            .with_description("Add movies and series to watch later".to_string())
    }

    /// Preset: No search results
    pub fn no_search_results(theme: Arc<ThemeManager>, query: &str) -> Self {
        Self::new(theme)
            .with_icon("search".to_string())
            .with_title("No Results".to_string())
            .with_description(format!("No results found for \"{}\"", query))
    }

    /// Preset: No internet
    pub fn no_internet(theme: Arc<ThemeManager>) -> Self {
        Self::new(theme)
            .with_icon("wifi-off".to_string())
            .with_title("No Internet Connection".to_string())
            .with_description("Please check your connection and try again".to_string())
            .with_action("Retry".to_string(), "retry".to_string())
    }

    /// Preset: Error
    pub fn error(theme: Arc<ThemeManager>, message: String) -> Self {
        Self::new(theme)
            .with_icon("alert-triangle".to_string())
            .with_title("Something Went Wrong".to_string())
            .with_description(message)
            .with_action("Retry".to_string(), "retry".to_string())
    }

    /// Render
    pub fn render(&self) -> EmptyStateRenderData {
        EmptyStateRenderData {
            icon: self.icon.clone(),
            title: self.title.clone(),
            description: self.description.clone(),
            action: self.action.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Empty state render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EmptyStateRenderData {
    pub icon: String,
    pub title: String,
    pub description: String,
    pub action: Option<EmptyStateAction>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_state_presets() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));

        let empty = EmptyState::no_favorites(theme.clone());
        assert_eq!(empty.title, "No Favorites Yet");

        let empty = EmptyState::no_history(theme.clone());
        assert_eq!(empty.title, "No Watch History");

        let empty = EmptyState::no_internet(theme);
        assert_eq!(empty.title, "No Internet Connection");
        assert!(empty.action.is_some());
    }
}
