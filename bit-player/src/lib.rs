//! BIT Player Library
//!
//! Media player abstraction with libmpv backend, supporting:
//! - Quality selection
//! - Playback speed control
//! - Subtitle/audio track switching
//! - Picture-in-picture
//! - Custom UI integration

#![warn(missing_docs, missing_debug_implementations)]
#![allow(clippy::module_name_repetitions)]

pub mod audio_track;
pub mod controls;
pub mod events;
pub mod player_trait;
pub mod quality;
pub mod subtitle;

#[cfg(feature = "mpv-backend")]
pub mod mpv_player;

#[cfg(feature = "gstreamer-backend")]
pub mod gstreamer_player;

pub use audio_track::{AudioTrack, AudioTrackManager};
pub use controls::PlayerControls;
pub use events::PlayerEventHandler;
pub use player_trait::{PlaybackStatus, Player, PlayerBackend, PlayerEvent, PlayerState};
pub use quality::{Quality, QualityManager};
pub use subtitle::{SubtitleManager, SubtitleTrack};

#[cfg(feature = "mpv-backend")]
pub use mpv_player::MpvPlayer;

#[cfg(feature = "gstreamer-backend")]
pub use gstreamer_player::GStreamerPlayer;

use bit_core::{Config, CryptoService, Database};
use std::sync::Arc;

/// Player factory for creating player instances
pub struct PlayerFactory;

impl PlayerFactory {
    /// Create player based on configuration
    pub async fn create(
        config: &Config,
        db: Arc<Database>,
        crypto: Arc<CryptoService>,
    ) -> anyhow::Result<Box<dyn Player>> {
        match config.player.backend {
            bit_core::config::PlayerBackend::Mpv => {
                #[cfg(feature = "mpv-backend")]
                {
                    let player = MpvPlayer::new(config.player.clone()).await?;
                    Ok(Box::new(player))
                }
                #[cfg(not(feature = "mpv-backend"))]
                {
                    anyhow::bail!("MPV backend not compiled. Enable 'mpv-backend' feature.")
                }
            }
            bit_core::config::PlayerBackend::Gstreamer => {
                #[cfg(feature = "gstreamer-backend")]
                {
                    let player = GStreamerPlayer::new(config.player.clone()).await?;
                    Ok(Box::new(player))
                }
                #[cfg(not(feature = "gstreamer-backend"))]
                {
                    anyhow::bail!(
                        "GStreamer backend not compiled. Enable 'gstreamer-backend' feature."
                    )
                }
            }
            bit_core::config::PlayerBackend::System => {
                #[cfg(feature = "mpv-backend")]
                {
                    let player = MpvPlayer::new(config.player.clone()).await?;
                    Ok(Box::new(player))
                }
                #[cfg(not(feature = "mpv-backend"))]
                {
                    anyhow::bail!("No player backend available")
                }
            }
        }
    }
}

/// Player configuration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlayerConfig {
    pub backend: bit_core::config::PlayerBackend,
    pub hardware_acceleration: bool,
    pub video_codecs: Vec<String>,
    pub audio_codecs: Vec<String>,
    pub default_subtitle_language: String,
    pub default_audio_language: String,
    pub subtitle_font_size: f32,
    pub subtitle_font_family: String,
    pub subtitle_outline_width: f32,
    pub subtitle_shadow_offset: f32,
    pub subtitle_background: bool,
    pub subtitle_background_opacity: f32,
    pub playback_speeds: Vec<f32>,
    pub buffer_size_secs: u32,
    pub max_buffer_size_secs: u32,
    pub deinterlace: bool,
    pub vo_driver: String,
    pub ao_driver: String,
    pub interpolation: bool,
    pub interpolation_algorithm: String,
    pub remember_position: bool,
    pub auto_play_next: bool,
    pub skip_intro_outro: bool,
    pub pip_enabled: bool,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            backend: bit_core::config::PlayerBackend::Mpv,
            hardware_acceleration: true,
            video_codecs: vec![
                "hevc".into(),
                "h265".into(),
                "av1".into(),
                "vp9".into(),
                "h264".into(),
            ],
            audio_codecs: vec![
                "opus".into(),
                "flac".into(),
                "aac".into(),
                "ac3".into(),
                "eac3".into(),
                "mp3".into(),
            ],
            default_subtitle_language: "en".into(),
            default_audio_language: "en".into(),
            subtitle_font_size: 22.0,
            subtitle_font_family: "Noto Sans".into(),
            subtitle_outline_width: 2.0,
            subtitle_shadow_offset: 1.0,
            subtitle_background: true,
            subtitle_background_opacity: 0.7,
            playback_speeds: vec![0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0],
            buffer_size_secs: 10,
            max_buffer_size_secs: 120,
            deinterlace: true,
            vo_driver: "auto".into(),
            ao_driver: "auto".into(),
            interpolation: false,
            interpolation_algorithm: "mitchell".into(),
            remember_position: true,
            auto_play_next: false,
            skip_intro_outro: false,
            pip_enabled: true,
        }
    }
}
