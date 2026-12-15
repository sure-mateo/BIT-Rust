//! GStreamer Player Backend
//!
//! Alternative media player using GStreamer pipeline.

#[cfg(feature = "gstreamer-backend")]
use std::sync::Arc;
#[cfg(feature = "gstreamer-backend")]
use std::time::Duration;

#[cfg(feature = "gstreamer-backend")]
use anyhow::{Context, Result};
#[cfg(feature = "gstreamer-backend")]
use gstreamer as gst;
#[cfg(feature = "gstreamer-backend")]
use gstreamer_app as gst_app;
#[cfg(feature = "gstreamer-backend")]
use gstreamer_player as gst_player;
#[cfg(feature = "gstreamer-backend")]
use parking_lot::RwLock;
#[cfg(feature = "gstreamer-backend")]
use tokio::sync::mpsc;
#[cfg(feature = "gstreamer-backend")]
use tracing::{debug, info, warn};

#[cfg(feature = "gstreamer-backend")]
use super::events::PlayerEventHandler;
#[cfg(feature = "gstreamer-backend")]
use super::player_trait::*;
#[cfg(feature = "gstreamer-backend")]
use crate::PlayerConfig;

#[cfg(feature = "gstreamer-backend")]
/// GStreamer Player implementation
pub struct GStreamerPlayer {
    player: Option<gst_player::Player>,
    pipeline: Option<gst::Pipeline>,
    config: PlayerConfig,
    state: Arc<RwLock<PlayerState>>,
    event_handler: Arc<PlayerEventHandler>,
    event_senders: Vec<mpsc::UnboundedSender<PlayerEvent>>,
    current_media: Arc<RwLock<Option<MediaInfo>>>,
    initialized: bool,
}

#[cfg(feature = "gstreamer-backend")]
impl GStreamerPlayer {
    /// Create new GStreamer player
    pub async fn new(config: PlayerConfig) -> Result<Self> {
        // Initialize GStreamer
        gst::init().context("Failed to initialize GStreamer")?;

        let event_handler = Arc::new(PlayerEventHandler::new());

        Ok(Self {
            player: None,
            pipeline: None,
            config,
            state: Arc::new(RwLock::new(PlayerState::default())),
            event_handler,
            event_senders: Vec::new(),
            current_media: Arc::new(RwLock::new(None)),
            initialized: false,
        })
    }

    /// Initialize GStreamer player
    async fn init_player(&mut self) -> Result<()> {
        if self.initialized {
            return Ok(());
        }

        // Create GStreamer player
        let player = gst_player::Player::new().context("Failed to create GStreamer player")?;

        // Set up message handling
        let bus = player
            .pipeline()
            .bus()
            .context("Failed to get pipeline bus")?;
        let state = self.state.clone();
        let event_senders = Arc::new(RwLock::new(self.event_senders.clone()));

        bus.add_watch(move |_, msg| {
            use gst::MessageView;
            match msg.view() {
                MessageView::Eos(_) => {
                    let mut s = state.write();
                    s.status = PlaybackStatus::Stopped;
                    s.position = 0.0;
                }
                MessageView::Error(err) => {
                    let mut s = state.write();
                    s.status = PlaybackStatus::Error;
                    s.error = Some(format!(
                        "{}: {}",
                        err.error(),
                        err.debug().unwrap_or_default()
                    ));
                }
                MessageView::StateChanged(sc) => {
                    let mut s = state.write();
                    s.status = match sc.current() {
                        gst::State::Playing => PlaybackStatus::Playing,
                        gst::State::Paused => PlaybackStatus::Paused,
                        gst::State::Ready => PlaybackStatus::Stopped,
                        _ => PlaybackStatus::Buffering,
                    };
                }
                MessageView::Buffering(buf) => {
                    let mut s = state.write();
                    s.status = PlaybackStatus::Buffering;
                }
                _ => {}
            }
            glib::ControlFlow::Continue
        })?;

        self.player = Some(player);
        self.initialized = true;
        info!("GStreamer player initialized");
        Ok(())
    }
}

#[cfg(feature = "gstreamer-backend")]
#[async_trait::async_trait]
impl Player for GStreamerPlayer {
    async fn initialize(&mut self) -> Result<()> {
        self.init_player().await
    }

    async fn load(&mut self, media: MediaInfo) -> Result<()> {
        let player = self.player.as_ref().ok_or(PlayerError::NotInitialized)?;

        // Set URI
        player.set_uri(Some(&media.stream_url));

        // Update state
        {
            let mut state = self.state.write();
            state.media_id = Some(media.id.clone());
            state.media_type = media.media_type.clone();
            state.title = media.title.clone();
            state.stream_url = media.stream_url.clone();
            state.status = PlaybackStatus::Buffering;
            state.duration = media.duration;
        }

        *self.current_media.write() = Some(media);

        // Start playback
        self.play().await?;

        self.emit_event(PlayerEvent::Started {
            media_id: self.state.read().media_id.clone().unwrap_or_default(),
        })
        .await;

        Ok(())
    }

    async fn play(&mut self) -> Result<()> {
        let player = self.player.as_ref().ok_or(PlayerError::NotInitialized)?;
        player.play().context("Failed to play")?;
        Ok(())
    }

    async fn pause(&mut self) -> Result<()> {
        let player = self.player.as_ref().ok_or(PlayerError::NotInitialized)?;
        player.pause().context("Failed to pause")?;
        Ok(())
    }

    async fn stop(&mut self) -> Result<()> {
        let player = self.player.as_ref().ok_or(PlayerError::NotInitialized)?;
        player.stop().context("Failed to stop")?;
        {
            let mut state = self.state.write();
            state.status = PlaybackStatus::Stopped;
            state.position = 0.0;
        }
        self.emit_event(PlayerEvent::Stopped { position: 0.0 })
            .await;
        Ok(())
    }

    async fn seek(&mut self, position: f64) -> Result<()> {
        let player = self.player.as_ref().ok_or(PlayerError::NotInitialized)?;
        let pos = gst::ClockTime::from_seconds_f64(position);
        player.seek(pos).context("Failed to seek")?;
        self.emit_event(PlayerEvent::PositionChanged {
            position,
            duration: self.state.read().duration,
        })
        .await;
        Ok(())
    }

    async fn set_volume(&mut self, volume: f32) -> Result<()> {
        let player = self.player.as_ref().ok_or(PlayerError::NotInitialized)?;
        player
            .set_volume(volume as f64)
            .context("Failed to set volume")?;
        self.emit_event(PlayerEvent::VolumeChanged {
            volume,
            muted: self.state.read().muted,
        })
        .await;
        Ok(())
    }

    async fn volume(&self) -> f32 {
        if let Some(player) = &self.player {
            player.volume() as f32
        } else {
            self.state.read().volume
        }
    }

    async fn set_muted(&mut self, muted: bool) -> Result<()> {
        let player = self.player.as_ref().ok_or(PlayerError::NotInitialized)?;
        player.set_mute(muted).context("Failed to set mute")?;
        let vol = self.state.read().volume;
        self.emit_event(PlayerEvent::VolumeChanged { volume: vol, muted })
            .await;
        Ok(())
    }

    async fn is_muted(&self) -> bool {
        if let Some(player) = &self.player {
            player.is_muted()
        } else {
            self.state.read().muted
        }
    }

    async fn set_speed(&mut self, speed: f32) -> Result<()> {
        let player = self.player.as_ref().ok_or(PlayerError::NotInitialized)?;
        // GStreamer playback rate
        if let Some(pipeline) = player.pipeline() {
            let _ = pipeline.set_property("playback-speed", speed as f64);
        }
        self.emit_event(PlayerEvent::SpeedChanged { speed }).await;
        Ok(())
    }

    async fn speed(&self) -> f32 {
        self.state.read().speed
    }

    async fn set_quality(&mut self, quality_id: &str) -> Result<()> {
        // Quality switching would require pipeline reconstruction
        // For now, just update state
        {
            let mut state = self.state.write();
            state.quality = Some(quality_id.to_string());
        }
        self.emit_event(PlayerEvent::QualityChanged {
            quality: quality_id.to_string(),
        })
        .await;
        Ok(())
    }

    async fn current_quality(&self) -> Option<String> {
        self.state.read().quality.clone()
    }

    async fn available_qualities(&self) -> Vec<Quality> {
        let state = self.state.read();
        let mut qualities = Vec::new();
        for q in &state.available_qualities {
            qualities.push(Quality {
                id: q.clone(),
                label: q.clone(),
                width: 0,
                height: 0,
                bitrate: None,
                codec: None,
                selected: state.quality.as_ref() == Some(q),
            });
        }
        qualities
    }

    async fn set_audio_track(&mut self, track_id: &str) -> Result<()> {
        // Audio track selection in GStreamer
        {
            let mut state = self.state.write();
            state.selected_audio = Some(track_id.to_string());
        }
        self.emit_event(PlayerEvent::AudioTrackChanged {
            track_id: track_id.to_string(),
        })
        .await;
        Ok(())
    }

    async fn current_audio_track(&self) -> Option<String> {
        self.state.read().selected_audio.clone()
    }

    async fn available_audio_tracks(&self) -> Vec<AudioTrack> {
        self.state.read().available_audio.clone()
    }

    async fn set_subtitle_track(&mut self, track_id: Option<&str>) -> Result<()> {
        {
            let mut state = self.state.write();
            state.selected_subtitle = track_id.map(|s| s.to_string());
        }
        self.emit_event(PlayerEvent::SubtitleTrackChanged {
            track_id: track_id.map(|s| s.to_string()),
        })
        .await;
        Ok(())
    }

    async fn current_subtitle_track(&self) -> Option<String> {
        self.state.read().selected_subtitle.clone()
    }

    async fn available_subtitle_tracks(&self) -> Vec<SubtitleTrack> {
        self.state.read().available_subtitles.clone()
    }

    async fn toggle_subtitles(&mut self) -> Result<()> {
        let visible = self.state.read().selected_subtitle.is_some();
        if visible {
            self.set_subtitle_track(None).await
        } else {
            let tracks = self.state.read().available_subtitles.clone();
            if !tracks.is_empty() {
                self.set_subtitle_track(Some(&tracks[0].id)).await
            } else {
                Ok(())
            }
        }
    }

    async fn set_subtitles_visible(&mut self, visible: bool) -> Result<()> {
        if visible {
            if self.state.read().selected_subtitle.is_none() {
                let tracks = self.state.read().available_subtitles.clone();
                if !tracks.is_empty() {
                    self.set_subtitle_track(Some(&tracks[0].id)).await?;
                }
            }
        } else {
            self.set_subtitle_track(None).await?;
        }
        self.emit_event(PlayerEvent::SubtitleVisibilityChanged { visible })
            .await;
        Ok(())
    }

    async fn are_subtitles_visible(&self) -> bool {
        self.state.read().selected_subtitle.is_some()
    }

    async fn set_fullscreen(&mut self, fullscreen: bool) -> Result<()> {
        // Fullscreen would be handled by the UI layer
        {
            let mut state = self.state.write();
            state.fullscreen = fullscreen;
        }
        self.emit_event(PlayerEvent::FullscreenChanged { fullscreen })
            .await;
        Ok(())
    }

    async fn is_fullscreen(&self) -> bool {
        self.state.read().fullscreen
    }

    async fn set_pip(&mut self, pip: bool) -> Result<()> {
        if !self.config.pip_enabled {
            return Err(PlayerError::PipNotSupported.into());
        }
        {
            let mut state = self.state.write();
            state.pip = pip;
        }
        self.emit_event(PlayerEvent::PipChanged { pip }).await;
        Ok(())
    }

    async fn is_pip(&self) -> bool {
        self.state.read().pip
    }

    async fn set_aspect_ratio(&mut self, ratio: Option<&str>) -> Result<()> {
        {
            let mut state = self.state.write();
            state.aspect_ratio = ratio.map(|s| s.to_string());
        }
        Ok(())
    }

    async fn aspect_ratio(&self) -> Option<String> {
        self.state.read().aspect_ratio.clone()
    }

    async fn state(&self) -> PlayerState {
        // Update position from player
        if let Some(player) = &self.player {
            if let Ok(pos) = player.position() {
                let mut state = self.state.write();
                state.position = pos.seconds_f64();
            }
            if let Ok(dur) = player.duration() {
                let mut state = self.state.write();
                state.duration = dur.seconds_f64();
            }
        }
        self.state.read().clone()
    }

    async fn position(&self) -> f64 {
        if let Some(player) = &self.player {
            player.position().map(|p| p.seconds_f64()).unwrap_or(0.0)
        } else {
            self.state.read().position
        }
    }

    async fn duration(&self) -> f64 {
        if let Some(player) = &self.player {
            player.duration().map(|d| d.seconds_f64()).unwrap_or(0.0)
        } else {
            self.state.read().duration
        }
    }

    async fn status(&self) -> PlaybackStatus {
        self.state.read().status
    }

    async fn add_subtitle(&mut self, url: &str, language: &str, name: &str) -> Result<()> {
        // Add external subtitle track
        let track = SubtitleTrack {
            id: format!("ext_{}", uuid::Uuid::now_v7()),
            name: name.to_string(),
            language: language.to_string(),
            codec: "unknown".to_string(),
            hearing_impaired: false,
            selected: true,
            external: true,
            url: Some(url.to_string()),
        };

        {
            let mut state = self.state.write();
            state.available_subtitles.push(track);
            state.selected_subtitle = Some(state.available_subtitles.last().unwrap().id.clone());
        }

        Ok(())
    }

    async fn remove_subtitle(&mut self, track_id: &str) -> Result<()> {
        {
            let mut state = self.state.write();
            state.available_subtitles.retain(|t| t.id != track_id);
            if state.selected_subtitle.as_ref() == Some(&track_id.to_string()) {
                state.selected_subtitle = None;
            }
        }
        Ok(())
    }

    async fn screenshot(&mut self, _path: &std::path::Path) -> Result<()> {
        // Screenshot not implemented for GStreamer yet
        Err(PlayerError::BackendError("Screenshot not supported".to_string()).into())
    }

    async fn video_dimensions(&self) -> (i32, i32) {
        (0, 0)
    }

    async fn set_vo_driver(&mut self, _driver: &str) -> Result<()> {
        Ok(())
    }

    async fn set_ao_driver(&mut self, _driver: &str) -> Result<()> {
        Ok(())
    }

    async fn set_hwaccel(&mut self, _enabled: bool) -> Result<()> {
        Ok(())
    }

    async fn set_deinterlace(&mut self, _enabled: bool) -> Result<()> {
        Ok(())
    }

    async fn set_interpolation(&mut self, _enabled: bool) -> Result<()> {
        Ok(())
    }

    async fn set_interpolation_algorithm(&mut self, _algorithm: &str) -> Result<()> {
        Ok(())
    }

    fn add_event_listener(&self, listener: Box<dyn PlayerEventListener>) {
        self.event_handler.add_listener(listener);
    }

    fn remove_event_listener(&self, listener_id: Uuid) {
        self.event_handler.remove_listener(listener_id);
    }

    async fn shutdown(&mut self) -> Result<()> {
        if let Some(player) = self.player.take() {
            player.stop()?;
        }
        self.initialized = false;
        Ok(())
    }
}

#[cfg(feature = "gstreamer-backend")]
impl GStreamerPlayer {
    async fn emit_event(&self, event: PlayerEvent) {
        self.event_handler.emit(event).await;
    }
}

#[cfg(not(feature = "gstreamer-backend"))]
/// Stub for when GStreamer backend is not enabled
pub struct GStreamerPlayer;

#[cfg(not(feature = "gstreamer-backend"))]
impl GStreamerPlayer {
    pub async fn new(_config: PlayerConfig) -> anyhow::Result<Self> {
        anyhow::bail!("GStreamer backend not compiled. Enable 'gstreamer-backend' feature.")
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "gstreamer-backend")]
    #[tokio::test]
    async fn test_gstreamer_player_creation() {
        let config = PlayerConfig::default();
        let player = GStreamerPlayer::new(config).await;
        assert!(player.is_ok());
    }
}
