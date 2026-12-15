//! TV Input Handler

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// TV input handler for remote/DPAD/gamepad
pub struct TvInputHandler {
    pub theme: Arc<ThemeManager>,
    pub key_bindings: std::collections::HashMap<String, InputAction>,
    pub repeat_delay: u32, // ms
    pub repeat_rate: u32,  // ms
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InputAction {
    pub action: String,
    pub target: InputTarget,
    pub repeatable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputTarget {
    Navigation,
    Player,
    Global,
    System,
}

impl TvInputHandler {
    /// Create new TV input handler
    pub fn new() -> Self {
        let mut handler = Self {
            theme: Arc::new(ThemeManager::new(crate::theme::Theme::dark())),
            key_bindings: std::collections::HashMap::new(),
            repeat_delay: 500,
            repeat_rate: 100,
        };

        handler.setup_default_bindings();
        handler
    }

    /// Set theme
    pub fn with_theme(mut self, theme: Arc<ThemeManager>) -> Self {
        self.theme = theme;
        self
    }

    /// Setup default key bindings
    fn setup_default_bindings(&mut self) {
        // Navigation
        self.bind("DPAD_UP", "nav_up", InputTarget::Navigation, true);
        self.bind("DPAD_DOWN", "nav_down", InputTarget::Navigation, true);
        self.bind("DPAD_LEFT", "nav_left", InputTarget::Navigation, true);
        self.bind("DPAD_RIGHT", "nav_right", InputTarget::Navigation, true);
        self.bind("DPAD_CENTER", "nav_select", InputTarget::Navigation, false);
        self.bind("DPAD_ENTER", "nav_select", InputTarget::Navigation, false);
        self.bind("BACK", "nav_back", InputTarget::Navigation, false);
        self.bind("ESCAPE", "nav_back", InputTarget::Navigation, false);
        self.bind("HOME", "nav_home", InputTarget::Navigation, false);

        // Player controls
        self.bind("MEDIA_PLAY_PAUSE", "playpause", InputTarget::Player, false);
        self.bind("MEDIA_PLAY", "play", InputTarget::Player, false);
        self.bind("MEDIA_PAUSE", "pause", InputTarget::Player, false);
        self.bind("MEDIA_STOP", "stop", InputTarget::Player, false);
        self.bind("MEDIA_FAST_FORWARD", "forward30", InputTarget::Player, true);
        self.bind("MEDIA_REWIND", "rewind30", InputTarget::Player, true);
        self.bind("MEDIA_NEXT", "next", InputTarget::Player, false);
        self.bind("MEDIA_PREVIOUS", "previous", InputTarget::Player, false);
        self.bind("VOLUME_UP", "volume_up", InputTarget::Player, true);
        self.bind("VOLUME_DOWN", "volume_down", InputTarget::Player, true);
        self.bind("VOLUME_MUTE", "mute", InputTarget::Player, false);
        self.bind("MEDIA_INFO", "info", InputTarget::Player, false);

        // Global actions
        self.bind("SEARCH", "search", InputTarget::Global, false);
        self.bind("VOICE_SEARCH", "voice_search", InputTarget::Global, false);
        self.bind("SETTINGS", "settings", InputTarget::Global, false);
        self.bind("LIVE_TV", "live_tv", InputTarget::Global, false);
        self.bind("APPS", "apps", InputTarget::Global, false);

        // Gamepad
        self.bind("GAMEPAD_A", "nav_select", InputTarget::Navigation, false);
        self.bind("GAMEPAD_B", "nav_back", InputTarget::Navigation, false);
        self.bind("GAMEPAD_X", "options", InputTarget::Player, false);
        self.bind("GAMEPAD_Y", "info", InputTarget::Player, false);
        self.bind("GAMEPAD_DPAD_UP", "nav_up", InputTarget::Navigation, true);
        self.bind(
            "GAMEPAD_DPAD_DOWN",
            "nav_down",
            InputTarget::Navigation,
            true,
        );
        self.bind(
            "GAMEPAD_DPAD_LEFT",
            "nav_left",
            InputTarget::Navigation,
            true,
        );
        self.bind(
            "GAMEPAD_DPAD_RIGHT",
            "nav_right",
            InputTarget::Navigation,
            true,
        );
        self.bind(
            "GAMEPAD_LEFT_SHOULDER",
            "previous",
            InputTarget::Player,
            false,
        );
        self.bind("GAMEPAD_RIGHT_SHOULDER", "next", InputTarget::Player, false);
        self.bind(
            "GAMEPAD_LEFT_TRIGGER",
            "rewind30",
            InputTarget::Player,
            true,
        );
        self.bind(
            "GAMEPAD_RIGHT_TRIGGER",
            "forward30",
            InputTarget::Player,
            true,
        );
        self.bind(
            "GAMEPAD_LEFT_STICK_UP",
            "volume_up",
            InputTarget::Player,
            true,
        );
        self.bind(
            "GAMEPAD_LEFT_STICK_DOWN",
            "volume_down",
            InputTarget::Player,
            true,
        );
        self.bind(
            "GAMEPAD_RIGHT_STICK_LEFT",
            "rewind10",
            InputTarget::Player,
            true,
        );
        self.bind(
            "GAMEPAD_RIGHT_STICK_RIGHT",
            "forward10",
            InputTarget::Player,
            true,
        );
    }

    /// Bind key to action
    pub fn bind(&mut self, key: &str, action: &str, target: InputTarget, repeatable: bool) {
        self.key_bindings.insert(
            key.to_string(),
            InputAction {
                action: action.to_string(),
                target,
                repeatable,
            },
        );
    }

    /// Unbind key
    pub fn unbind(&mut self, key: &str) {
        self.key_bindings.remove(key);
    }

    /// Handle key press
    pub fn handle_key(&self, key: &str) -> Option<InputAction> {
        self.key_bindings.get(key).cloned()
    }

    /// Handle key with repeat
    pub fn handle_key_repeat(&self, key: &str, is_repeat: bool) -> Option<InputAction> {
        if let Some(action) = self.key_bindings.get(key) {
            if is_repeat && !action.repeatable {
                return None;
            }
            Some(action.clone())
        } else {
            None
        }
    }

    /// Get all bindings
    pub fn bindings(&self) -> std::collections::HashMap<String, InputAction> {
        self.key_bindings.clone()
    }

    /// Set repeat delay
    pub fn set_repeat_delay(&mut self, delay: u32) {
        self.repeat_delay = delay;
    }

    /// Set repeat rate
    pub fn set_repeat_rate(&mut self, rate: u32) {
        self.repeat_rate = rate;
    }
}

impl Default for TvInputHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tv_input_handler() {
        let handler = TvInputHandler::new();

        let action = handler.handle_key("DPAD_UP");
        assert!(action.is_some());
        assert_eq!(action.unwrap().action, "nav_up");

        let action = handler.handle_key("MEDIA_PLAY_PAUSE");
        assert!(action.is_some());
        assert_eq!(action.unwrap().target, InputTarget::Player);
    }
}
