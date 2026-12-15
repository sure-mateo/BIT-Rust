//! Error State Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Error state component
pub struct ErrorState {
    pub theme: Arc<ThemeManager>,
    pub title: String,
    pub message: String,
    pub error_code: Option<String>,
    pub retry_action: Option<String>,
    pub dismissible: bool,
}

impl ErrorState {
    /// Create new error state
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            title: "Error".to_string(),
            message: "An unexpected error occurred".to_string(),
            error_code: None,
            retry_action: None,
            dismissible: true,
        }
    }

    /// Set title
    pub fn with_title(mut self, title: String) -> Self {
        self.title = title;
        self
    }

    /// Set message
    pub fn with_message(mut self, message: String) -> Self {
        self.message = message;
        self
    }

    /// Set error code
    pub fn with_code(mut self, code: String) -> Self {
        self.error_code = Some(code);
        self
    }

    /// Set retry action
    pub fn with_retry(mut self, action: String) -> Self {
        self.retry_action = Some(action);
        self
    }

    /// Set dismissible
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Preset: Network error
    pub fn network_error(theme: Arc<ThemeManager>) -> Self {
        Self::new(theme)
            .with_title("Connection Error".to_string())
            .with_message(
                "Unable to connect to the server. Please check your internet connection."
                    .to_string(),
            )
            .with_code("NETWORK_ERROR".to_string())
            .with_retry("retry".to_string())
    }

    /// Preset: Not found
    pub fn not_found(theme: Arc<ThemeManager>, resource: &str) -> Self {
        Self::new(theme)
            .with_title("Not Found".to_string())
            .with_message(format!("The requested {} could not be found", resource))
            .with_code("NOT_FOUND".to_string())
    }

    /// Preset: Unauthorized
    pub fn unauthorized(theme: Arc<ThemeManager>) -> Self {
        Self::new(theme)
            .with_title("Unauthorized".to_string())
            .with_message("Your session has expired. Please log in again.".to_string())
            .with_code("UNAUTHORIZED".to_string())
            .with_retry("login".to_string())
    }

    /// Preset: Forbidden
    pub fn forbidden(theme: Arc<ThemeManager>) -> Self {
        Self::new(theme)
            .with_title("Access Denied".to_string())
            .with_message("You don't have permission to access this resource.".to_string())
            .with_code("FORBIDDEN".to_string())
    }

    /// Preset: Server error
    pub fn server_error(theme: Arc<ThemeManager>) -> Self {
        Self::new(theme)
            .with_title("Server Error".to_string())
            .with_message("Something went wrong on our end. Please try again later.".to_string())
            .with_code("SERVER_ERROR".to_string())
            .with_retry("retry".to_string())
    }

    /// Preset: Playback error
    pub fn playback_error(theme: Arc<ThemeManager>, message: String) -> Self {
        Self::new(theme)
            .with_title("Playback Error".to_string())
            .with_message(message)
            .with_code("PLAYBACK_ERROR".to_string())
            .with_retry("retry".to_string())
    }

    /// Render
    pub fn render(&self) -> ErrorStateRenderData {
        ErrorStateRenderData {
            title: self.title.clone(),
            message: self.message.clone(),
            error_code: self.error_code.clone(),
            retry_action: self.retry_action.clone(),
            dismissible: self.dismissible,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Error state render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ErrorStateRenderData {
    pub title: String,
    pub message: String,
    pub error_code: Option<String>,
    pub retry_action: Option<String>,
    pub dismissible: bool,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_state_presets() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));

        let error = ErrorState::network_error(theme.clone());
        assert_eq!(error.title, "Connection Error");
        assert!(error.retry_action.is_some());

        let error = ErrorState::unauthorized(theme.clone());
        assert_eq!(error.error_code, Some("UNAUTHORIZED".to_string()));

        let error = ErrorState::playback_error(theme, "Video failed to load".to_string());
        assert_eq!(error.title, "Playback Error");
    }
}
