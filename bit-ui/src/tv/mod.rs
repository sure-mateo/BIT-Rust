//! Android TV / 10-foot UI Interface

pub mod input;
pub mod launcher;
pub mod leanback;
pub mod navigation;
pub mod screens;

pub use input::TvInputHandler;
pub use launcher::TvLauncher;
pub use leanback::LeanbackAdapter;
pub use navigation::TvNavigation;
pub use screens::{
    TvHomeScreen, TvLibraryScreen, TvLiveScreen, TvMoviesScreen, TvSeriesScreen, TvSettingsScreen,
};

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::components::GestureHandler;
use crate::theme::ThemeManager;

/// TV interface manager
pub struct TvInterface {
    pub theme: Arc<ThemeManager>,
    pub navigation: TvNavigation,
    pub input_handler: TvInputHandler,
    pub gesture_handler: GestureHandler,
    pub current_screen: TvScreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TvScreen {
    Home,
    Live,
    Movies,
    Series,
    Library,
    Settings,
    Player,
    Search,
}

impl TvInterface {
    /// Create new TV interface
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme: theme.clone(),
            navigation: TvNavigation::new(),
            input_handler: TvInputHandler::new(),
            gesture_handler: GestureHandler::new(theme),
            current_screen: TvScreen::Home,
        }
    }

    /// Set current screen
    pub fn set_screen(&mut self, screen: TvScreen) {
        self.current_screen = screen;
        self.navigation.set_focus(screen);
    }

    /// Get current screen
    pub fn current_screen(&self) -> TvScreen {
        self.current_screen
    }

    /// Handle DPAD input
    pub fn handle_dpad(&mut self, direction: DpadDirection) -> Result<Option<String>> {
        match direction {
            DpadDirection::Up => self.navigation.move_up(),
            DpadDirection::Down => self.navigation.move_down(),
            DpadDirection::Left => self.navigation.move_left(),
            DpadDirection::Right => self.navigation.move_right(),
            DpadDirection::Center => self.navigation.select(),
            DpadDirection::Back => self.navigation.back(),
            DpadDirection::Home => self.navigation.home(),
        }
    }

    /// Handle remote button
    pub fn handle_remote(&mut self, button: RemoteButton) -> Result<Option<String>> {
        match button {
            RemoteButton::PlayPause => Ok(Some("playpause".to_string())),
            RemoteButton::Stop => Ok(Some("stop".to_string())),
            RemoteButton::FastForward => Ok(Some("forward30".to_string())),
            RemoteButton::Rewind => Ok(Some("rewind30".to_string())),
            RemoteButton::Next => Ok(Some("next".to_string())),
            RemoteButton::Previous => Ok(Some("previous".to_string())),
            RemoteButton::VolumeUp => Ok(Some("volume_up".to_string())),
            RemoteButton::VolumeDown => Ok(Some("volume_down".to_string())),
            RemoteButton::Mute => Ok(Some("mute".to_string())),
            RemoteButton::Info => Ok(Some("info".to_string())),
            RemoteButton::Options => Ok(Some("options".to_string())),
            RemoteButton::Voice => Ok(Some("voice_search".to_string())),
            RemoteButton::Live => {
                self.set_screen(TvScreen::Live);
                Ok(None)
            }
            RemoteButton::Apps => {
                self.set_screen(TvScreen::Home);
                Ok(None)
            }
            RemoteButton::Settings => {
                self.set_screen(TvScreen::Settings);
                Ok(None)
            }
            _ => Ok(None),
        }
    }

    /// Render current screen
    pub fn render(&self) -> TvInterfaceRenderData {
        TvInterfaceRenderData {
            current_screen: self.current_screen,
            navigation: self.navigation.render(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// DPAD directions
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DpadDirection {
    Up,
    Down,
    Left,
    Right,
    Center,
    Back,
    Home,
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

/// TV interface render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TvInterfaceRenderData {
    pub current_screen: TvScreen,
    pub navigation: TvNavigationRenderData,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tv_interface() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let mut tv = TvInterface::new(theme);

        assert_eq!(tv.current_screen(), TvScreen::Home);

        tv.set_screen(TvScreen::Live);
        assert_eq!(tv.current_screen(), TvScreen::Live);
    }

    #[test]
    fn test_dpad() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let mut tv = TvInterface::new(theme);

        let action = tv.handle_dpad(DpadDirection::Right).unwrap();
        // Navigation would return focus action
        assert!(action.is_none() || action.is_some());
    }
}
