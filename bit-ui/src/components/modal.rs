//! Modal Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Modal dialog component
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Modal {
    pub theme: Arc<ThemeManager>,
    pub id: String,
    pub title: Option<String>,
    pub content: String,
    pub size: ModalSize,
    pub open: bool,
    pub close_on_overlay_click: bool,
    pub close_on_escape: bool,
    pub show_close_button: bool,
    pub actions: Vec<ModalAction>,
    pub on_close: Option<String>,
    pub on_confirm: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModalSize {
    Small,
    Medium,
    Large,
    Fullscreen,
    Auto,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ModalAction {
    pub id: String,
    pub label: String,
    pub variant: crate::components::button::ButtonVariant,
    pub action: String,
    pub close_on_click: bool,
}

impl Modal {
    /// Create new modal
    pub fn new(theme: Arc<ThemeManager>, id: String) -> Self {
        Self {
            theme,
            id,
            title: None,
            content: String::new(),
            size: ModalSize::Medium,
            open: false,
            close_on_overlay_click: true,
            close_on_escape: true,
            show_close_button: true,
            actions: Vec::new(),
            on_close: None,
            on_confirm: None,
        }
    }

    /// Set title
    pub fn with_title(mut self, title: String) -> Self {
        self.title = Some(title);
        self
    }

    /// Set content
    pub fn with_content(mut self, content: String) -> Self {
        self.content = content;
        self
    }

    /// Set size
    pub fn with_size(mut self, size: ModalSize) -> Self {
        self.size = size;
        self
    }

    /// Set open state
    pub fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Set close on overlay click
    pub fn with_close_on_overlay(mut self, close: bool) -> Self {
        self.close_on_overlay_click = close;
        self
    }

    /// Set close on escape
    pub fn with_close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    /// Set show close button
    pub fn with_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    /// Add action
    pub fn add_action(mut self, action: ModalAction) -> Self {
        self.actions.push(action);
        self
    }

    /// Set actions
    pub fn with_actions(mut self, actions: Vec<ModalAction>) -> Self {
        self.actions = actions;
        self
    }

    /// Set close handler
    pub fn on_close(mut self, action: String) -> Self {
        self.on_close = Some(action);
        self
    }

    /// Set confirm handler
    pub fn on_confirm(mut self, action: String) -> Self {
        self.on_confirm = Some(action);
        self
    }

    /// Open modal
    pub fn open(&mut self) {
        self.open = true;
    }

    /// Close modal
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Toggle modal
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    /// Get CSS classes
    pub fn classes(&self) -> Vec<String> {
        let mut classes = vec!["modal".to_string()];
        classes.push(format!(
            "modal-{}",
            format!("{:?}", self.size).to_lowercase()
        ));
        if self.open {
            classes.push("modal-open".to_string());
        }
        classes
    }

    /// Render
    pub fn render(&self) -> ModalRenderData {
        ModalRenderData {
            id: self.id.clone(),
            title: self.title.clone(),
            content: self.content.clone(),
            size: self.size,
            open: self.open,
            close_on_overlay_click: self.close_on_overlay_click,
            close_on_escape: self.close_on_escape,
            show_close_button: self.show_close_button,
            actions: self.actions.clone(),
            on_close: self.on_close.clone(),
            on_confirm: self.on_confirm.clone(),
            classes: self.classes(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Modal render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ModalRenderData {
    pub id: String,
    pub title: Option<String>,
    pub content: String,
    pub size: ModalSize,
    pub open: bool,
    pub close_on_overlay_click: bool,
    pub close_on_escape: bool,
    pub show_close_button: bool,
    pub actions: Vec<ModalAction>,
    pub on_close: Option<String>,
    pub on_confirm: Option<String>,
    pub classes: Vec<String>,
    pub theme: crate::theme::SlintTheme,
}

/// Confirmation modal preset
pub fn confirmation_modal(
    theme: Arc<ThemeManager>,
    id: String,
    title: String,
    message: String,
    confirm_label: String,
    cancel_label: String,
    on_confirm: String,
    on_cancel: String,
) -> Modal {
    Modal::new(theme, id)
        .with_title(title)
        .with_content(message)
        .with_size(ModalSize::Small)
        .add_action(ModalAction {
            id: "cancel".to_string(),
            label: cancel_label,
            variant: crate::components::button::ButtonVariant::Secondary,
            action: on_cancel,
            close_on_click: true,
        })
        .add_action(ModalAction {
            id: "confirm".to_string(),
            label: confirm_label,
            variant: crate::components::button::ButtonVariant::Destructive,
            action: on_confirm,
            close_on_click: true,
        })
}

/// Info modal preset
pub fn info_modal(
    theme: Arc<ThemeManager>,
    id: String,
    title: String,
    message: String,
    ok_label: String,
    on_ok: String,
) -> Modal {
    Modal::new(theme, id)
        .with_title(title)
        .with_content(message)
        .with_size(ModalSize::Small)
        .add_action(ModalAction {
            id: "ok".to_string(),
            label: ok_label,
            variant: crate::components::button::ButtonVariant::Primary,
            action: on_ok,
            close_on_click: true,
        })
}

/// Form modal preset
pub fn form_modal(
    theme: Arc<ThemeManager>,
    id: String,
    title: String,
    content: String,
    submit_label: String,
    cancel_label: String,
    on_submit: String,
    on_cancel: String,
) -> Modal {
    Modal::new(theme, id)
        .with_title(title)
        .with_content(content)
        .with_size(ModalSize::Medium)
        .add_action(ModalAction {
            id: "cancel".to_string(),
            label: cancel_label,
            variant: crate::components::button::ButtonVariant::Secondary,
            action: on_cancel,
            close_on_click: true,
        })
        .add_action(ModalAction {
            id: "submit".to_string(),
            label: submit_label,
            variant: crate::components::button::ButtonVariant::Primary,
            action: on_submit,
            close_on_click: false,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modal() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let modal = Modal::new(theme, "test".to_string())
            .with_title("Test Modal".to_string())
            .with_content("Content".to_string())
            .with_size(ModalSize::Large);

        assert_eq!(modal.size, ModalSize::Large);
        assert!(modal.open == false);
    }

    #[test]
    fn test_confirmation_modal() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let modal = confirmation_modal(
            theme,
            "confirm".to_string(),
            "Delete?".to_string(),
            "Are you sure?".to_string(),
            "Delete".to_string(),
            "Cancel".to_string(),
            "delete".to_string(),
            "cancel".to_string(),
        );

        assert_eq!(modal.actions.len(), 2);
        assert_eq!(modal.actions[0].id, "cancel");
        assert_eq!(modal.actions[1].id, "confirm");
    }
}
