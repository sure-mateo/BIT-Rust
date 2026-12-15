//! Player Controls Overlay Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use bit_player::PlayerControls;

/// Player controls overlay
pub struct PlayerControlsOverlay {
    pub theme: Arc<ThemeManager>,
    pub player: Arc<PlayerControls>,
    pub visible: bool,
    pub auto_hide: bool,
    pub hide_delay: u32, // milliseconds
}

impl PlayerControlsOverlay {
    /// Create new player controls overlay
    pub fn new(theme: Arc<ThemeManager>, player: Arc<PlayerControls>) -> Self {
        Self {
            theme,
            player,
            visible: true,
            auto_hide: true,
            hide_delay: 3000,
        }
    }

    /// Show controls
    pub fn show(&mut self) {
        self.visible = true;
    }

    /// Hide controls
    pub fn hide(&mut self) {
        self.visible = false;
    }

    /// Toggle visibility
    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    /// Set auto-hide
    pub fn set_auto_hide(&mut self, enabled: bool) {
        self.auto_hide = enabled;
    }

    /// Render
    pub async fn render(&self) -> PlayerControlsRenderData {
        let state = self.player.state().await;
        PlayerControlsRenderData {
            visible: self.visible,
            auto_hide: self.auto_hide,
            hide_delay: self.hide_delay,
            playing: state.status == bit_core::models::PlaybackStatus::Playing,
            position: state.position,
            duration: state.duration,
            progress: if state.duration > 0.0 {
                state.position / state.duration
            } else {
                0.0
            },
            volume: state.volume,
            muted: state.muted,
            speed: state.speed,
            quality: state.quality,
            available_qualities: state
                .available_qualities
                .iter()
                .map(|q| q.id.clone())
                .collect(),
            selected_audio: state.selected_audio,
            available_audio: state.available_audio.clone(),
            selected_subtitle: state.selected_subtitle,
            available_subtitles: state.available_subtitles.clone(),
            fullscreen: state.fullscreen,
            pip: state.pip,
            aspect_ratio: state.aspect_ratio,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Player controls render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlayerControlsRenderData {
    pub visible: bool,
    pub auto_hide: bool,
    pub hide_delay: u32,
    pub playing: bool,
    pub position: f64,
    pub duration: f64,
    pub progress: f64,
    pub volume: f32,
    pub muted: bool,
    pub speed: f32,
    pub quality: Option<String>,
    pub available_qualities: Vec<String>,
    pub selected_audio: Option<String>,
    pub available_audio: Vec<bit_core::models::AudioTrack>,
    pub selected_subtitle: Option<String>,
    pub available_subtitles: Vec<bit_core::models::SubtitleTrack>,
    pub fullscreen: bool,
    pub pip: bool,
    pub aspect_ratio: Option<String>,
    pub theme: crate::theme::SlintTheme,
}

/// Control button types
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlButton {
    PlayPause,
    Stop,
    Rewind10,
    Forward10,
    Rewind30,
    Forward30,
    Previous,
    Next,
    Volume,
    Mute,
    Speed,
    Quality,
    AudioTrack,
    SubtitleTrack,
    Fullscreen,
    Pip,
    AspectRatio,
    Settings,
    Cast,
}

impl ControlButton {
    pub fn icon(&self) -> &'static str {
        match self {
            ControlButton::PlayPause => "play-pause",
            ControlButton::Stop => "stop",
            ControlButton::Rewind10 => "rewind-10",
            ControlButton::Forward10 => "forward-10",
            ControlButton::Rewind30 => "rewind-30",
            ControlButton::Forward30 => "forward-30",
            ControlButton::Previous => "skip-back",
            ControlButton::Next => "skip-forward",
            ControlButton::Volume => "volume-2",
            ControlButton::Mute => "volume-x",
            ControlButton::Speed => "speed",
            ControlButton::Quality => "quality",
            ControlButton::AudioTrack => "music",
            ControlButton::SubtitleTrack => "subtitles",
            ControlButton::Fullscreen => "maximize",
            ControlButton::Pip => "pip",
            ControlButton::AspectRatio => "aspect-ratio",
            ControlButton::Settings => "settings",
            ControlButton::Cast => "cast",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ControlButton::PlayPause => "Play/Pause",
            ControlButton::Stop => "Stop",
            ControlButton::Rewind10 => "Rewind 10s",
            ControlButton::Forward10 => "Forward 10s",
            ControlButton::Rewind30 => "Rewind 30s",
            ControlButton::Forward30 => "Forward 30s",
            ControlButton::Previous => "Previous",
            ControlButton::Next => "Next",
            ControlButton::Volume => "Volume",
            ControlButton::Mute => "Mute",
            ControlButton::Speed => "Speed",
            ControlButton::Quality => "Quality",
            ControlButton::AudioTrack => "Audio",
            ControlButton::SubtitleTrack => "Subtitles",
            ControlButton::Fullscreen => "Fullscreen",
            ControlButton::Pip => "Picture-in-Picture",
            ControlButton::AspectRatio => "Aspect Ratio",
            ControlButton::Settings => "Settings",
            ControlButton::Cast => "Cast",
        }
    }
}

/// Default control layout for different modes
pub fn default_control_layout(fullscreen: bool) -> Vec<ControlButton> {
    if fullscreen {
        vec![
            ControlButton::Rewind30,
            ControlButton::PlayPause,
            ControlButton::Forward30,
            ControlButton::Volume,
            ControlButton::Speed,
            ControlButton::Quality,
            ControlButton::AudioTrack,
            ControlButton::SubtitleTrack,
            ControlButton::Fullscreen,
            ControlButton::Pip,
            ControlButton::Settings,
        ]
    } else {
        vec![
            ControlButton::Rewind10,
            ControlButton::PlayPause,
            ControlButton::Forward10,
            ControlButton::Volume,
            ControlButton::Fullscreen,
        ]
    }
}

/// TV remote control layout
pub fn tv_remote_layout() -> Vec<ControlButton> {
    vec![
        ControlButton::PlayPause,
        ControlButton::Stop,
        ControlButton::Rewind30,
        ControlButton::Forward30,
        ControlButton::Previous,
        ControlButton::Next,
        ControlButton::Volume,
        ControlButton::Mute,
        ControlButton::Speed,
        ControlButton::Quality,
        ControlButton::AudioTrack,
        ControlButton::SubtitleTrack,
        ControlButton::Pip,
        ControlButton::Settings,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_control_buttons() {
        assert_eq!(ControlButton::PlayPause.icon(), "play-pause");
        assert_eq!(ControlButton::PlayPause.label(), "Play/Pause");
    }

    #[test]
    fn test_default_layouts() {
        let fullscreen = default_control_layout(true);
        assert!(fullscreen.contains(&ControlButton::Quality));
        assert!(fullscreen.contains(&ControlButton::AudioTrack));

        let windowed = default_control_layout(false);
        assert!(!windowed.contains(&ControlButton::Quality));
        assert!(windowed.contains(&ControlButton::PlayPause));
    }
}
