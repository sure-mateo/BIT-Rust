//! Toast Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Toast notification component
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Toast {
    pub theme: Arc<ThemeManager>,
    pub id: String,
    pub message: String,
    pub toast_type: ToastType,
    pub duration: u32, // milliseconds
    pub dismissible: bool,
    pub action: Option<ToastAction>,
    pub on_dismiss: Option<String>,
    pub on_action: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToastType {
    Info,
    Success,
    Warning,
    Error,
    Loading,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToastAction {
    pub label: String,
    pub action: String,
}

impl Toast {
    /// Create new toast
    pub fn new(theme: Arc<ThemeManager>, id: String, message: String) -> Self {
        Self {
            theme,
            id,
            message,
            toast_type: ToastType::Info,
            duration: 4000,
            dismissible: true,
            action: None,
            on_dismiss: None,
            on_action: None,
        }
    }

    /// Set type
    pub fn with_type(mut self, toast_type: ToastType) -> Self {
        self.toast_type = toast_type;
        self
    }

    /// Set duration
    pub fn with_duration(mut self, duration: u32) -> Self {
        self.duration = duration;
        self
    }

    /// Set dismissible
    pub fn with_dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Add action
    pub fn with_action(mut self, label: String, action: String) -> Self {
        self.action = Some(ToastAction { label, action });
        self
    }

    /// Set dismiss handler
    pub fn on_dismiss(mut self, action: String) -> Self {
        self.on_dismiss = Some(action);
        self
    }

    /// Set action handler
    pub fn on_action(mut self, action: String) -> Self {
        self.on_action = Some(action);
        self
    }

    /// Get CSS classes
    pub fn classes(&self) -> Vec<String> {
        let mut classes = vec!["toast".to_string()];
        classes.push(format!(
            "toast-{}",
            format!("{:?}", self.toast_type).to_lowercase()
        ));
        if self.dismissible {
            classes.push("toast-dismissible".to_string());
        }
        classes
    }

    /// Get icon for type
    pub fn icon(&self) -> &'static str {
        match self.toast_type {
            ToastType::Info => "info",
            ToastType::Success => "check-circle",
            ToastType::Warning => "alert-triangle",
            ToastType::Error => "x-circle",
            ToastType::Loading => "loader",
        }
    }

    /// Render
    pub fn render(&self) -> ToastRenderData {
        ToastRenderData {
            id: self.id.clone(),
            message: self.message.clone(),
            toast_type: self.toast_type,
            duration: self.duration,
            dismissible: self.dismissible,
            action: self.action.clone(),
            on_dismiss: self.on_dismiss.clone(),
            on_action: self.on_action.clone(),
            icon: self.icon().to_string(),
            classes: self.classes(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Toast render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToastRenderData {
    pub id: String,
    pub message: String,
    pub toast_type: ToastType,
    pub duration: u32,
    pub dismissible: bool,
    pub action: Option<ToastAction>,
    pub on_dismiss: Option<String>,
    pub on_action: Option<String>,
    pub icon: String,
    pub classes: Vec<String>,
    pub theme: crate::theme::SlintTheme,
}

/// Toast manager for handling multiple toasts
pub struct ToastManager {
    pub theme: Arc<ThemeManager>,
    pub toasts: Vec<Toast>,
    pub max_toasts: usize,
    pub position: ToastPosition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToastPosition {
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
    TopCenter,
    BottomCenter,
}

impl ToastManager {
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            toasts: Vec::new(),
            max_toasts: 5,
            position: ToastPosition::BottomRight,
        }
    }

    pub fn show(&mut self, toast: Toast) {
        if self.toasts.len() >= self.max_toasts {
            self.toasts.remove(0);
        }
        self.toasts.push(toast);
    }

    pub fn show_info(&mut self, id: String, message: String) {
        self.show(Toast::new(self.theme.clone(), id, message).with_type(ToastType::Info));
    }

    pub fn show_success(&mut self, id: String, message: String) {
        self.show(Toast::new(self.theme.clone(), id, message).with_type(ToastType::Success));
    }

    pub fn show_warning(&mut self, id: String, message: String) {
        self.show(Toast::new(self.theme.clone(), id, message).with_type(ToastType::Warning));
    }

    pub fn show_error(&mut self, id: String, message: String) {
        self.show(
            Toast::new(self.theme.clone(), id, message)
                .with_type(ToastType::Error)
                .with_duration(6000),
        );
    }

    pub fn show_loading(&mut self, id: String, message: String) {
        self.show(
            Toast::new(self.theme.clone(), id, message)
                .with_type(ToastType::Loading)
                .with_dismissible(false)
                .with_duration(0),
        );
    }

    pub fn dismiss(&mut self, id: &str) {
        self.toasts.retain(|t| t.id != id);
    }

    pub fn dismiss_all(&mut self) {
        self.toasts.clear();
    }

    pub fn render_all(&self) -> Vec<ToastRenderData> {
        self.toasts.iter().map(|t| t.render()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_toast() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let toast = Toast::new(theme, "test".to_string(), "Test message".to_string())
            .with_type(ToastType::Success)
            .with_duration(3000);

        assert_eq!(toast.toast_type, ToastType::Success);
        assert_eq!(toast.duration, 3000);
        assert_eq!(toast.icon(), "check-circle");
    }

    #[test]
    fn test_toast_manager() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let mut manager = ToastManager::new(theme);
        manager.show_info("1".to_string(), "Info".to_string());
        manager.show_success("2".to_string(), "Success".to_string());
        assert_eq!(manager.toasts.len(), 2);
    }
}
