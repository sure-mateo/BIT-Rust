//! Player Controls Widget

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::theme::ThemeManager;
use bit_player::PlayerControls;

/// Player controls widget for custom control layouts
pub struct PlayerControlsWidget {
    pub theme: Arc<ThemeManager>,
    pub player: Arc<PlayerControls>,
    pub layout: ControlsLayout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlsLayout {
    Minimal,
    Standard,
    Full,
    TvRemote,
    Mobile,
}

impl PlayerControlsWidget {
    /// Create new player controls widget
    pub fn new(theme: Arc<ThemeManager>, player: Arc<PlayerControls>) -> Self {
        Self {
            theme,
            player,
            layout: ControlsLayout::Standard,
        }
    }

    /// Set layout
    pub fn with_layout(mut self, layout: ControlsLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Get buttons for current layout
    pub fn buttons(&self) -> Vec<Button> {
        let theme = self.theme.clone();
        match self.layout {
            ControlsLayout::Minimal => vec![
                Button::new(theme.clone(), "⏮".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("rewind30".to_string()),
                Button::new(theme.clone(), "⏯".to_string())
                    .with_size(ButtonSize::Large)
                    .on_click("playpause".to_string()),
                Button::new(theme.clone(), "⏭".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("forward30".to_string()),
            ],
            ControlsLayout::Standard => vec![
                Button::new(theme.clone(), "⏪".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("rewind10".to_string()),
                Button::new(theme.clone(), "⏮".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("rewind30".to_string()),
                Button::new(theme.clone(), "⏯".to_string())
                    .with_size(ButtonSize::Large)
                    .on_click("playpause".to_string()),
                Button::new(theme.clone(), "⏭".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("forward30".to_string()),
                Button::new(theme.clone(), "⏩".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("forward10".to_string()),
            ],
            ControlsLayout::Full => vec![
                Button::new(theme.clone(), "⏪".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("rewind10".to_string()),
                Button::new(theme.clone(), "⏮".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("rewind30".to_string()),
                Button::new(theme.clone(), "⏯".to_string())
                    .with_size(ButtonSize::Large)
                    .on_click("playpause".to_string()),
                Button::new(theme.clone(), "⏭".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("forward30".to_string()),
                Button::new(theme.clone(), "⏩".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("forward10".to_string()),
                Button::new(theme.clone(), "🔊".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("volume".to_string()),
                Button::new(theme.clone(), "⚙".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("settings".to_string()),
                Button::new(theme.clone(), "🖥".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("fullscreen".to_string()),
            ],
            ControlsLayout::TvRemote => vec![
                Button::new(theme.clone(), "⏮".to_string())
                    .with_size(ButtonSize::Large)
                    .on_click("rewind30".to_string()),
                Button::new(theme.clone(), "⏯".to_string())
                    .with_size(ButtonSize::XLarge)
                    .on_click("playpause".to_string()),
                Button::new(theme.clone(), "⏭".to_string())
                    .with_size(ButtonSize::Large)
                    .on_click("forward30".to_string()),
                Button::new(theme.clone(), "🔊".to_string())
                    .with_size(ButtonSize::Medium)
                    .on_click("volume".to_string()),
                Button::new(theme.clone(), "⚙".to_string())
                    .with_size(ButtonSize::Medium)
                    .on_click("settings".to_string()),
            ],
            ControlsLayout::Mobile => vec![
                Button::new(theme.clone(), "⏪".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("rewind10".to_string()),
                Button::new(theme.clone(), "⏯".to_string())
                    .with_size(ButtonSize::Large)
                    .on_click("playpause".to_string()),
                Button::new(theme.clone(), "⏭".to_string())
                    .with_size(ButtonSize::Icon)
                    .on_click("forward10".to_string()),
            ],
        }
    }

    /// Render
    pub fn render(&self) -> PlayerControlsWidgetRenderData {
        PlayerControlsWidgetRenderData {
            layout: self.layout,
            buttons: self.buttons().iter().map(|b| b.render()).collect(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Player controls widget render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlayerControlsWidgetRenderData {
    pub layout: ControlsLayout,
    pub buttons: Vec<crate::components::button::ButtonRenderData>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_controls_widget() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let widget = PlayerControlsWidget::new(
            theme.clone(),
            Arc::new(bit_player::PlayerControls::new(
                bit_player::PlayerConfig::default(),
            )),
        )
        .with_layout(ControlsLayout::Standard);

        assert_eq!(widget.buttons().len(), 5);
    }
}
