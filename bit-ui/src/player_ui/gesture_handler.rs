//! Gesture Handler for Mobile/TV

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Gesture types
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GestureType {
    Tap,
    DoubleTap,
    LongPress,
    SwipeLeft,
    SwipeRight,
    SwipeUp,
    SwipeDown,
    PinchIn,
    PinchOut,
    Pan,
}

/// Gesture handler for touch/remote interactions
pub struct GestureHandler {
    pub theme: Arc<ThemeManager>,
    pub enabled: bool,
    pub gestures: Vec<GestureBinding>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GestureBinding {
    pub gesture: GestureType,
    pub action: String,
    pub target: GestureTarget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GestureTarget {
    Player,
    Playlist,
    Fullscreen,
    Volume,
    Seek,
    Speed,
    Quality,
    Audio,
    Subtitle,
}

impl GestureHandler {
    /// Create new gesture handler
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        let mut handler = Self {
            theme,
            enabled: true,
            gestures: Vec::new(),
        };

        // Default mobile gestures
        handler.add_default_mobile_gestures();
        handler
    }

    /// Add default mobile gestures
    fn add_default_mobile_gestures(&mut self) {
        self.gestures = vec![
            GestureBinding {
                gesture: GestureType::Tap,
                action: "playpause".to_string(),
                target: GestureTarget::Player,
            },
            GestureBinding {
                gesture: GestureType::DoubleTap,
                action: "fullscreen".to_string(),
                target: GestureTarget::Fullscreen,
            },
            GestureBinding {
                gesture: GestureType::LongPress,
                action: "speed_menu".to_string(),
                target: GestureTarget::Speed,
            },
            GestureBinding {
                gesture: GestureType::SwipeLeft,
                action: "forward10".to_string(),
                target: GestureTarget::Seek,
            },
            GestureBinding {
                gesture: GestureType::SwipeRight,
                action: "rewind10".to_string(),
                target: GestureTarget::Seek,
            },
            GestureBinding {
                gesture: GestureType::SwipeUp,
                action: "volume_up".to_string(),
                target: GestureTarget::Volume,
            },
            GestureBinding {
                gesture: GestureType::SwipeDown,
                action: "volume_down".to_string(),
                target: GestureTarget::Volume,
            },
            GestureBinding {
                gesture: GestureType::PinchIn,
                action: "pip".to_string(),
                target: GestureTarget::Player,
            },
            GestureBinding {
                gesture: GestureType::PinchOut,
                action: "fullscreen".to_string(),
                target: GestureTarget::Fullscreen,
            },
        ];
    }

    /// Default TV remote gestures
    pub fn default_tv_gestures() -> Vec<GestureBinding> {
        vec![
            GestureBinding {
                gesture: GestureType::Tap,
                action: "playpause".to_string(),
                target: GestureTarget::Player,
            },
            GestureBinding {
                gesture: GestureType::LongPress,
                action: "context_menu".to_string(),
                target: GestureTarget::Player,
            },
            GestureBinding {
                gesture: GestureType::SwipeLeft,
                action: "next".to_string(),
                target: GestureTarget::Playlist,
            },
            GestureBinding {
                gesture: GestureType::SwipeRight,
                action: "previous".to_string(),
                target: GestureTarget::Playlist,
            },
            GestureBinding {
                gesture: GestureType::SwipeUp,
                action: "volume_up".to_string(),
                target: GestureTarget::Volume,
            },
            GestureBinding {
                gesture: GestureType::SwipeDown,
                action: "volume_down".to_string(),
                target: GestureTarget::Volume,
            },
        ]
    }

    /// Add custom gesture
    pub fn add_gesture(&mut self, binding: GestureBinding) {
        self.gestures.push(binding);
    }

    /// Remove gesture
    pub fn remove_gesture(&mut self, gesture: GestureType) {
        self.gestures.retain(|g| g.gesture != gesture);
    }

    /// Handle gesture
    pub fn handle(&self, gesture: GestureType) -> Option<String> {
        if !self.enabled {
            return None;
        }

        self.gestures
            .iter()
            .find(|g| g.gesture == gesture)
            .map(|g| g.action.clone())
    }

    /// Enable/disable
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Render
    pub fn render(&self) -> GestureHandlerRenderData {
        GestureHandlerRenderData {
            enabled: self.enabled,
            gestures: self.gestures.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Gesture handler render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GestureHandlerRenderData {
    pub enabled: bool,
    pub gestures: Vec<GestureBinding>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gesture_handler() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let handler = GestureHandler::new(theme);

        assert!(handler.enabled);
        assert!(!handler.gestures.is_empty());

        let action = handler.handle(GestureType::Tap);
        assert_eq!(action, Some("playpause".to_string()));
    }

    #[test]
    fn test_tv_gestures() {
        let gestures = GestureHandler::default_tv_gestures();
        assert!(!gestures.is_empty());
    }
}
