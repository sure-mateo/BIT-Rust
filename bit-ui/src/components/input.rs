//! Input Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Input component
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Input {
    pub theme: Arc<ThemeManager>,
    pub id: String,
    pub label: Option<String>,
    pub placeholder: Option<String>,
    pub value: String,
    pub input_type: InputType,
    pub disabled: bool,
    pub required: bool,
    pub error: Option<String>,
    pub helper_text: Option<String>,
    pub left_icon: Option<String>,
    pub right_icon: Option<String>,
    pub on_change: Option<String>,
    pub on_blur: Option<String>,
    pub on_focus: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputType {
    Text,
    Password,
    Email,
    Number,
    Tel,
    Url,
    Search,
    Date,
    Time,
    DateTimeLocal,
    Month,
    Week,
    Color,
    File,
    Hidden,
}

impl Input {
    /// Create new input
    pub fn new(theme: Arc<ThemeManager>, id: String) -> Self {
        Self {
            theme,
            id,
            label: None,
            placeholder: None,
            value: String::new(),
            input_type: InputType::Text,
            disabled: false,
            required: false,
            error: None,
            helper_text: None,
            left_icon: None,
            right_icon: None,
            on_change: None,
            on_blur: None,
            on_focus: None,
        }
    }

    /// Set label
    pub fn with_label(mut self, label: String) -> Self {
        self.label = Some(label);
        self
    }

    /// Set placeholder
    pub fn with_placeholder(mut self, placeholder: String) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    /// Set value
    pub fn with_value(mut self, value: String) -> Self {
        self.value = value;
        self
    }

    /// Set input type
    pub fn with_type(mut self, input_type: InputType) -> Self {
        self.input_type = input_type;
        self
    }

    /// Set disabled
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set required
    pub fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Set error
    pub fn with_error(mut self, error: String) -> Self {
        self.error = Some(error);
        self
    }

    /// Set helper text
    pub fn with_helper(mut self, helper: String) -> Self {
        self.helper_text = Some(helper);
        self
    }

    /// Set left icon
    pub fn with_left_icon(mut self, icon: String) -> Self {
        self.left_icon = Some(icon);
        self
    }

    /// Set right icon
    pub fn with_right_icon(mut self, icon: String) -> Self {
        self.right_icon = Some(icon);
        self
    }

    /// Set change handler
    pub fn on_change(mut self, action: String) -> Self {
        self.on_change = Some(action);
        self
    }

    /// Set blur handler
    pub fn on_blur(mut self, action: String) -> Self {
        self.on_blur = Some(action);
        self
    }

    /// Set focus handler
    pub fn on_focus(mut self, action: String) -> Self {
        self.on_focus = Some(action);
        self
    }

    /// Get CSS classes
    pub fn classes(&self) -> Vec<String> {
        let mut classes = vec!["input".to_string()];
        if self.disabled {
            classes.push("input-disabled".to_string());
        }
        if self.error.is_some() {
            classes.push("input-error".to_string());
        }
        if self.left_icon.is_some() {
            classes.push("input-has-left-icon".to_string());
        }
        if self.right_icon.is_some() {
            classes.push("input-has-right-icon".to_string());
        }
        classes
    }

    /// Render
    pub fn render(&self) -> InputRenderData {
        InputRenderData {
            id: self.id.clone(),
            label: self.label.clone(),
            placeholder: self.placeholder.clone(),
            value: self.value.clone(),
            input_type: self.input_type,
            disabled: self.disabled,
            required: self.required,
            error: self.error.clone(),
            helper_text: self.helper_text.clone(),
            left_icon: self.left_icon.clone(),
            right_icon: self.right_icon.clone(),
            on_change: self.on_change.clone(),
            on_blur: self.on_blur.clone(),
            on_focus: self.on_focus.clone(),
            classes: self.classes(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Input render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InputRenderData {
    pub id: String,
    pub label: Option<String>,
    pub placeholder: Option<String>,
    pub value: String,
    pub input_type: InputType,
    pub disabled: bool,
    pub required: bool,
    pub error: Option<String>,
    pub helper_text: Option<String>,
    pub left_icon: Option<String>,
    pub right_icon: Option<String>,
    pub on_change: Option<String>,
    pub on_blur: Option<String>,
    pub on_focus: Option<String>,
    pub classes: Vec<String>,
    pub theme: crate::theme::SlintTheme,
}

/// Textarea component
pub struct Textarea {
    pub theme: Arc<ThemeManager>,
    pub id: String,
    pub label: Option<String>,
    pub placeholder: Option<String>,
    pub value: String,
    pub rows: u32,
    pub cols: u32,
    pub disabled: bool,
    pub required: bool,
    pub error: Option<String>,
    pub helper_text: Option<String>,
    pub resize: TextareaResize,
    pub on_change: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextareaResize {
    None,
    Vertical,
    Horizontal,
    Both,
}

impl Textarea {
    pub fn new(theme: Arc<ThemeManager>, id: String) -> Self {
        Self {
            theme,
            id,
            label: None,
            placeholder: None,
            value: String::new(),
            rows: 4,
            cols: 50,
            disabled: false,
            required: false,
            error: None,
            helper_text: None,
            resize: TextareaResize::Vertical,
            on_change: None,
        }
    }

    pub fn with_label(mut self, label: String) -> Self {
        self.label = Some(label);
        self
    }

    pub fn with_placeholder(mut self, placeholder: String) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    pub fn with_value(mut self, value: String) -> Self {
        self.value = value;
        self
    }

    pub fn with_rows(mut self, rows: u32) -> Self {
        self.rows = rows;
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn with_error(mut self, error: String) -> Self {
        self.error = Some(error);
        self
    }

    pub fn on_change(mut self, action: String) -> Self {
        self.on_change = Some(action);
        self
    }

    pub fn render(&self) -> TextareaRenderData {
        TextareaRenderData {
            id: self.id.clone(),
            label: self.label.clone(),
            placeholder: self.placeholder.clone(),
            value: self.value.clone(),
            rows: self.rows,
            cols: self.cols,
            disabled: self.disabled,
            required: self.required,
            error: self.error.clone(),
            helper_text: self.helper_text.clone(),
            resize: self.resize,
            on_change: self.on_change.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Textarea render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TextareaRenderData {
    pub id: String,
    pub label: Option<String>,
    pub placeholder: Option<String>,
    pub value: String,
    pub rows: u32,
    pub cols: u32,
    pub disabled: bool,
    pub required: bool,
    pub error: Option<String>,
    pub helper_text: Option<String>,
    pub resize: TextareaResize,
    pub on_change: Option<String>,
    pub theme: crate::theme::SlintTheme,
}

/// Select component
pub struct Select {
    pub theme: Arc<ThemeManager>,
    pub id: String,
    pub label: Option<String>,
    pub value: Option<String>,
    pub options: Vec<SelectOption>,
    pub placeholder: Option<String>,
    pub disabled: bool,
    pub required: bool,
    pub error: Option<String>,
    pub helper_text: Option<String>,
    pub multiple: bool,
    pub searchable: bool,
    pub on_change: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub icon: Option<String>,
}

impl Select {
    pub fn new(theme: Arc<ThemeManager>, id: String) -> Self {
        Self {
            theme,
            id,
            label: None,
            value: None,
            options: Vec::new(),
            placeholder: None,
            disabled: false,
            required: false,
            error: None,
            helper_text: None,
            multiple: false,
            searchable: false,
            on_change: None,
        }
    }

    pub fn with_label(mut self, label: String) -> Self {
        self.label = Some(label);
        self
    }

    pub fn with_value(mut self, value: String) -> Self {
        self.value = Some(value);
        self
    }

    pub fn with_options(mut self, options: Vec<SelectOption>) -> Self {
        self.options = options;
        self
    }

    pub fn with_placeholder(mut self, placeholder: String) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn with_error(mut self, error: String) -> Self {
        self.error = Some(error);
        self
    }

    pub fn with_multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn with_searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    pub fn on_change(mut self, action: String) -> Self {
        self.on_change = Some(action);
        self
    }

    pub fn render(&self) -> SelectRenderData {
        SelectRenderData {
            id: self.id.clone(),
            label: self.label.clone(),
            value: self.value.clone(),
            options: self.options.clone(),
            placeholder: self.placeholder.clone(),
            disabled: self.disabled,
            required: self.required,
            error: self.error.clone(),
            helper_text: self.helper_text.clone(),
            multiple: self.multiple,
            searchable: self.searchable,
            on_change: self.on_change.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Select render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SelectRenderData {
    pub id: String,
    pub label: Option<String>,
    pub value: Option<String>,
    pub options: Vec<SelectOption>,
    pub placeholder: Option<String>,
    pub disabled: bool,
    pub required: bool,
    pub error: Option<String>,
    pub helper_text: Option<String>,
    pub multiple: bool,
    pub searchable: bool,
    pub on_change: Option<String>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let input = Input::new(theme, "email".to_string())
            .with_label("Email".to_string())
            .with_placeholder("Enter email".to_string())
            .with_type(InputType::Email);

        assert_eq!(input.input_type, InputType::Email);
    }

    #[test]
    fn test_select() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let select = Select::new(theme, "language".to_string()).with_options(vec![
            SelectOption {
                value: "en".to_string(),
                label: "English".to_string(),
                disabled: false,
                icon: None,
            },
            SelectOption {
                value: "ar".to_string(),
                label: "Arabic".to_string(),
                disabled: false,
                icon: None,
            },
        ]);

        assert_eq!(select.options.len(), 2);
    }
}
