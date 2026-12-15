//! TV Input Handler

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

/// TV input handler for remote/DPAD/gamepad
pub struct TvInputHandler {
    key_bindings: HashMap<String, InputAction>,
    repeat_delay: u32,
    repeat_rate: u32,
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
            key_bindings: HashMap::new(),
            repeat_delay: 500,
            repeat_rate: 100,
        };

        handler.setup_default_bindings();
        handler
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
    pub fn bindings(&self) -> HashMap<String, InputAction> {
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

/// Remote control buttons
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteButton {
    PlayPause,
    Stop,
    FastForward,
    Rewind,
    Next,
    Previous,
    VolumeUp,
    VolumeDown,
    Mute,
    Info,
    Options,
    Voice,
    Live,
    Apps,
    Settings,
    Power,
    Input,
    Guide,
    Dvr,
    ChannelUp,
    ChannelDown,
    Number0,
    Number1,
    Number2,
    Number3,
    Number4,
    Number5,
    Number6,
    Number7,
    Number8,
    Number9,
}

impl RemoteButton {
    /// Get action for button
    pub fn action(&self) -> &'static str {
        match self {
            RemoteButton::PlayPause => "playpause",
            RemoteButton::Stop => "stop",
            RemoteButton::FastForward => "forward30",
            RemoteButton::Rewind => "rewind30",
            RemoteButton::Next => "next",
            RemoteButton::Previous => "previous",
            RemoteButton::VolumeUp => "volume_up",
            RemoteButton::VolumeDown => "volume_down",
            RemoteButton::Mute => "mute",
            RemoteButton::Info => "info",
            RemoteButton::Options => "options",
            RemoteButton::Voice => "voice_search",
            RemoteButton::Live => "live_tv",
            RemoteButton::Apps => "apps",
            RemoteButton::Settings => "settings",
            RemoteButton::Power => "power",
            RemoteButton::Input => "input",
            RemoteButton::Guide => "guide",
            RemoteButton::Dvr => "dvr",
            RemoteButton::ChannelUp => "channel_up",
            RemoteButton::ChannelDown => "channel_down",
            RemoteButton::Number0 => "number_0",
            RemoteButton::Number1 => "number_1",
            RemoteButton::Number2 => "number_2",
            RemoteButton::Number3 => "number_3",
            RemoteButton::Number4 => "number_4",
            RemoteButton::Number5 => "number_5",
            RemoteButton::Number6 => "number_6",
            RemoteButton::Number7 => "number_7",
            RemoteButton::Number8 => "number_8",
            RemoteButton::Number9 => "number_9",
        }
    }

    /// Get target for button
    pub fn target(&self) -> InputTarget {
        match self {
            RemoteButton::PlayPause
            | RemoteButton::Stop
            | RemoteButton::FastForward
            | RemoteButton::Rewind
            | RemoteButton::Next
            | RemoteButton::Previous
            | RemoteButton::VolumeUp
            | RemoteButton::VolumeDown
            | RemoteButton::Mute
            | RemoteButton::Info => InputTarget::Player,

            RemoteButton::Voice | RemoteButton::Settings | RemoteButton::Search => {
                InputTarget::Global
            }

            RemoteButton::Live
            | RemoteButton::Apps
            | RemoteButton::Guide
            | RemoteButton::Dvr
            | RemoteButton::ChannelUp
            | RemoteButton::ChannelDown
            | RemoteButton::Number0
            | RemoteButton::Number1
            | RemoteButton::Number2
            | RemoteButton::Number3
            | RemoteButton::Number4
            | RemoteButton::Number5
            | RemoteButton::Number6
            | RemoteButton::Number7
            | RemoteButton::Number8
            | RemoteButton::Number9 => InputTarget::Navigation,

            RemoteButton::Power | RemoteButton::Input => InputTarget::System,

            RemoteButton::Options => InputTarget::Player,
        }
    }

    /// Check if button is repeatable
    pub fn repeatable(&self) -> bool {
        matches!(
            self,
            RemoteButton::VolumeUp
                | RemoteButton::VolumeDown
                | RemoteButton::ChannelUp
                | RemoteButton::ChannelDown
                | RemoteButton::FastForward
                | RemoteButton::Rewind
        )
    }
}

impl Default for TvInputHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for RemoteButton {
    fn default() -> Self {
        Self::PlayPause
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

    #[test]
    fn test_remote_button() {
        assert_eq!(RemoteButton::PlayPause.action(), "playpause");
        assert_eq!(RemoteButton::VolumeUp.target(), InputTarget::Player);
        assert!(RemoteButton::VolumeUp.repeatable());
        assert!(!RemoteButton::PlayPause.repeatable());
    }
}
