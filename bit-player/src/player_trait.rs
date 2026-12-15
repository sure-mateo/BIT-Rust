//! Player trait and common types

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

/// Player backend type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlayerBackend {
    Mpv,
    Gstreamer,
    System,
}

/// Playback status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaybackStatus {
    Stopped,
    Playing,
    Paused,
    Buffering,
    Error,
}

/// Player event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PlayerEvent {
    /// Playback started
    Started { media_id: String },
    /// Playback paused
    Paused { position: f64 },
    /// Playback resumed
    Resumed { position: f64 },
    /// Playback stopped
    Stopped { position: f64 },
    /// Position changed (periodic)
    PositionChanged { position: f64, duration: f64 },
    /// Duration changed
    DurationChanged { duration: f64 },
    /// Volume changed
    VolumeChanged { volume: f32, muted: bool },
    /// Speed changed
    SpeedChanged { speed: f32 },
    /// Quality changed
    QualityChanged { quality: String },
    /// Audio track changed
    AudioTrackChanged { track_id: String },
    /// Subtitle track changed
    SubtitleTrackChanged { track_id: Option<String> },
    /// Fullscreen changed
    FullscreenChanged { fullscreen: bool },
    /// Picture-in-picture changed
    PipChanged { pip: bool },
    /// Error occurred
    Error { message: String },
    /// Media ended
    Ended,
    /// Chapter changed
    ChapterChanged { chapter: i32 },
    /// Subtitle visibility changed
    SubtitleVisibilityChanged { visible: bool },
}

/// Player state snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    pub media_id: Option<String>,
    pub media_type: String,
    pub title: String,
    pub stream_url: String,
    pub status: PlaybackStatus,
    pub position: f64,
    pub duration: f64,
    pub volume: f32,
    pub muted: bool,
    pub speed: f32,
    pub quality: Option<String>,
    pub selected_audio: Option<String>,
    pub selected_subtitle: Option<String>,
    pub available_qualities: Vec<String>,
    pub available_audio: Vec<AudioTrack>,
    pub available_subtitles: Vec<SubtitleTrack>,
    pub aspect_ratio: Option<String>,
    pub fullscreen: bool,
    pub pip: bool,
    pub error: Option<String>,
}

/// Audio track info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioTrack {
    pub id: String,
    pub name: String,
    pub language: String,
    pub codec: String,
    pub channels: i32,
    pub sample_rate: i32,
    pub bitrate: Option<i32>,
    pub selected: bool,
    pub external: bool,
}

/// Subtitle track info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleTrack {
    pub id: String,
    pub name: String,
    pub language: String,
    pub codec: String,
    pub hearing_impaired: bool,
    pub selected: bool,
    pub external: bool,
    pub url: Option<String>,
}

/// Quality option
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quality {
    pub id: String,
    pub label: String,
    pub width: i32,
    pub height: i32,
    pub bitrate: Option<i32>,
    pub codec: Option<String>,
    pub selected: bool,
}

/// Chapter info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chapter {
    pub index: i32,
    pub title: String,
    pub start_time: f64,
    pub end_time: f64,
}

/// Media info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaInfo {
    pub id: String,
    pub media_type: String,
    pub title: String,
    pub stream_url: String,
    pub duration: f64,
    pub width: i32,
    pub height: i32,
    pub video_codec: String,
    pub audio_codec: String,
    pub bitrate: i64,
    pub framerate: f64,
    pub aspect_ratio: String,
    pub audio_tracks: Vec<AudioTrack>,
    pub subtitle_tracks: Vec<SubtitleTrack>,
    pub chapters: Vec<Chapter>,
    pub qualities: Vec<Quality>,
}

/// Player trait - all backends must implement this
#[async_trait]
pub trait Player: Send + Sync {
    /// Initialize player
    async fn initialize(&mut self) -> anyhow::Result<()>;

    /// Load media
    async fn load(&mut self, media: MediaInfo) -> anyhow::Result<()>;

    /// Play
    async fn play(&mut self) -> anyhow::Result<()>;

    /// Pause
    async fn pause(&mut self) -> anyhow::Result<()>;

    /// Stop
    async fn stop(&mut self) -> anyhow::Result<()>;

    /// Seek to position (seconds)
    async fn seek(&mut self, position: f64) -> anyhow::Result<()>;

    /// Set volume (0.0 - 1.0)
    async fn set_volume(&mut self, volume: f32) -> anyhow::Result<()>;

    /// Get volume
    async fn volume(&self) -> f32;

    /// Set mute
    async fn set_muted(&mut self, muted: bool) -> anyhow::Result<()>;

    /// Check if muted
    async fn is_muted(&self) -> bool;

    /// Set playback speed
    async fn set_speed(&mut self, speed: f32) -> anyhow::Result<()>;

    /// Get playback speed
    async fn speed(&self) -> f32;

    /// Set quality
    async fn set_quality(&mut self, quality_id: &str) -> anyhow::Result<()>;

    /// Get current quality
    async fn current_quality(&self) -> Option<String>;

    /// Get available qualities
    async fn available_qualities(&self) -> Vec<Quality>;

    /// Set audio track
    async fn set_audio_track(&mut self, track_id: &str) -> anyhow::Result<()>;

    /// Get current audio track
    async fn current_audio_track(&self) -> Option<String>;

    /// Get available audio tracks
    async fn available_audio_tracks(&self) -> Vec<AudioTrack>;

    /// Set subtitle track
    async fn set_subtitle_track(&mut self, track_id: Option<&str>) -> anyhow::Result<()>;

    /// Get current subtitle track
    async fn current_subtitle_track(&self) -> Option<String>;

    /// Get available subtitle tracks
    async fn available_subtitle_tracks(&self) -> Vec<SubtitleTrack>;

    /// Toggle subtitle visibility
    async fn toggle_subtitles(&mut self) -> anyhow::Result<()>;

    /// Set subtitle visibility
    async fn set_subtitles_visible(&mut self, visible: bool) -> anyhow::Result<()>;

    /// Check if subtitles visible
    async fn are_subtitles_visible(&self) -> bool;

    /// Set fullscreen
    async fn set_fullscreen(&mut self, fullscreen: bool) -> anyhow::Result<()>;

    /// Check if fullscreen
    async fn is_fullscreen(&self) -> bool;

    /// Set picture-in-picture
    async fn set_pip(&mut self, pip: bool) -> anyhow::Result<()>;

    /// Check if PiP
    async fn is_pip(&self) -> bool;

    /// Set aspect ratio
    async fn set_aspect_ratio(&mut self, ratio: Option<&str>) -> anyhow::Result<()>;

    /// Get current aspect ratio
    async fn aspect_ratio(&self) -> Option<String>;

    /// Get current state
    async fn state(&self) -> PlayerState;

    /// Get current position
    async fn position(&self) -> f64;

    /// Get duration
    async fn duration(&self) -> f64;

    /// Get playback status
    async fn status(&self) -> PlaybackStatus;

    /// Add external subtitle
    async fn add_subtitle(&mut self, url: &str, language: &str, name: &str) -> anyhow::Result<()>;

    /// Remove external subtitle
    async fn remove_subtitle(&mut self, track_id: &str) -> anyhow::Result<()>;

    /// Take screenshot
    async fn screenshot(&mut self, path: &std::path::Path) -> anyhow::Result<()>;

    /// Get video dimensions
    async fn video_dimensions(&self) -> (i32, i32);

    /// Set video output driver
    async fn set_vo_driver(&mut self, driver: &str) -> anyhow::Result<()>;

    /// Set audio output driver
    async fn set_ao_driver(&mut self, driver: &str) -> anyhow::Result<()>;

    /// Enable/disable hardware acceleration
    async fn set_hwaccel(&mut self, enabled: bool) -> anyhow::Result<()>;

    /// Enable/disable deinterlacing
    async fn set_deinterlace(&mut self, enabled: bool) -> anyhow::Result<()>;

    /// Enable/disable interpolation
    async fn set_interpolation(&mut self, enabled: bool) -> anyhow::Result<()>;

    /// Set interpolation algorithm
    async fn set_interpolation_algorithm(&mut self, algorithm: &str) -> anyhow::Result<()>;

    /// Add event listener
    fn add_event_listener(&self, listener: Box<dyn PlayerEventListener>);

    /// Remove event listener
    fn remove_event_listener(&self, listener_id: Uuid);

    /// Shutdown player
    async fn shutdown(&mut self) -> anyhow::Result<()>;
}

/// Event listener trait
#[async_trait]
pub trait PlayerEventListener: Send + Sync {
    /// Handle player event
    async fn on_event(&self, event: PlayerEvent);

    /// Get listener ID
    fn id(&self) -> Uuid;
}

/// Player error
#[derive(Debug, thiserror::Error)]
pub enum PlayerError {
    #[error("Player not initialized")]
    NotInitialized,
    #[error("Failed to load media: {0}")]
    LoadFailed(String),
    #[error("Playback error: {0}")]
    PlaybackError(String),
    #[error("Seek failed: {0}")]
    SeekFailed(String),
    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),
    #[error("Backend error: {0}")]
    BackendError(String),
    #[error("No media loaded")]
    NoMediaLoaded,
    #[error("Invalid quality: {0}")]
    InvalidQuality(String),
    #[error("Invalid track: {0}")]
    InvalidTrack(String),
    #[error("Fullscreen not supported")]
    FullscreenNotSupported,
    #[error("PiP not supported")]
    PipNotSupported,
}

impl fmt::Display for PlayerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_state_default() {
        let state = PlayerState {
            media_id: None,
            media_type: "movie".to_string(),
            title: "Test".to_string(),
            stream_url: "".to_string(),
            status: PlaybackStatus::Stopped,
            position: 0.0,
            duration: 0.0,
            volume: 1.0,
            muted: false,
            speed: 1.0,
            quality: None,
            selected_audio: None,
            selected_subtitle: None,
            available_qualities: vec![],
            available_audio: vec![],
            available_subtitles: vec![],
            aspect_ratio: None,
            fullscreen: false,
            pip: false,
            error: None,
        };
        assert_eq!(state.status, PlaybackStatus::Stopped);
    }
}
