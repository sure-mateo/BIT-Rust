//! MPV Player Backend
//!
//! High-performance media player using libmpv with full feature support.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use mpv::{Mpv, MpvOptions};
use parking_lot::RwLock;
use tokio::sync::mpsc;
use tracing::{debug, info, warn};

use super::audio_track::AudioTrackManager;
use super::events::PlayerEventHandler;
use super::player_trait::*;
use super::quality::QualityManager;
use super::subtitle::SubtitleManager;
use crate::PlayerConfig;

/// MPV Player implementation
pub struct MpvPlayer {
    mpv: Option<Mpv>,
    config: PlayerConfig,
    state: Arc<RwLock<PlayerState>>,
    event_handler: Arc<PlayerEventHandler>,
    subtitle_manager: SubtitleManager,
    audio_manager: AudioTrackManager,
    quality_manager: QualityManager,
    event_senders: Vec<mpsc::UnboundedSender<PlayerEvent>>,
    current_media: Arc<RwLock<Option<MediaInfo>>>,
    initialized: bool,
    hwaccel_enabled: bool,
}

impl MpvPlayer {
    /// Create new MPV player
    pub async fn new(config: PlayerConfig) -> Result<Self> {
        let event_handler = Arc::new(PlayerEventHandler::new());
        let subtitle_manager = SubtitleManager::new();
        let audio_manager = AudioTrackManager::new();
        let quality_manager = QualityManager::new();

        Ok(Self {
            mpv: None,
            config,
            state: Arc::new(RwLock::new(PlayerState::default())),
            event_handler,
            subtitle_manager,
            audio_manager,
            quality_manager,
            event_senders: Vec::new(),
            current_media: Arc::new(RwLock::new(None)),
            initialized: false,
            hwaccel_enabled: false,
        })
    }

    /// Initialize MPV
    async fn init_mpv(&mut self) -> Result<()> {
        if self.initialized {
            return Ok(());
        }

        let mut options = MpvOptions::default();
        options.enable_logging = true;
        options.log_level = if cfg!(debug_assertions) {
            "debug"
        } else {
            "info"
        };

        let mpv = Mpv::new(options).context("Failed to create MPV instance")?;

        // Set MPV options
        self.configure_mpv(&mpv).await?;

        // Set up observers
        self.setup_observers(&mpv).await?;

        self.mpv = Some(mpv);
        self.initialized = true;
        info!("MPV player initialized");
        Ok(())
    }

    /// Configure MPV settings
    async fn configure_mpv(&self, mpv: &Mpv) -> Result<()> {
        // Video output
        if self.config.hardware_acceleration {
            mpv.set_property("hwdec", "auto-safe")?;
            self.hwaccel_enabled = true;
        } else {
            mpv.set_property("hwdec", "no")?;
        }

        // Video driver
        if self.config.vo_driver != "auto" {
            mpv.set_property("vo", &self.config.vo_driver)?;
        }

        // Audio driver
        if self.config.ao_driver != "auto" {
            mpv.set_property("ao", &self.config.ao_driver)?;
        }

        // Buffer settings
        mpv.set_property("cache", "yes")?;
        mpv.set_property("cache-secs", self.config.buffer_size_secs as i64)?;
        mpv.set_property(
            "demuxer-max-bytes",
            (self.config.max_buffer_size_secs as i64 * 1024 * 1024).to_string(),
        )?;

        // Deinterlacing
        if self.config.deinterlace {
            mpv.set_property("deinterlace", "yes")?;
        }

        // Interpolation
        if self.config.interpolation {
            mpv.set_property("interpolation", "yes")?;
            mpv.set_property("tscale", &self.config.interpolation_algorithm)?;
        }

        // Subtitle settings
        mpv.set_property(
            "sub-ass-force-style",
            &format!(
                "FontName={},FontSize={},Outline={},Shadow={},BackColor={}",
                self.config.subtitle_font_family,
                self.config.subtitle_font_size,
                self.config.subtitle_outline_width,
                self.config.subtitle_shadow_offset,
                if self.config.subtitle_background {
                    "&H80000000"
                } else {
                    "&H00000000"
                }
            ),
        )?;

        // Default subtitle language
        mpv.set_property("slang", &self.config.default_subtitle_language)?;

        // Default audio language
        mpv.set_property("alang", &self.config.default_audio_language)?;

        // Network settings
        mpv.set_property("ytdl", "no")?;
        mpv.set_property("user-agent", "BIT Live/1.0")?;

        // Performance
        mpv.set_property("video-sync", "display-resample")?;
        mpv.set_property("opengl-pbo", "yes")?;

        Ok(())
    }

    /// Set up MPV observers
    async fn setup_observers(&self, mpv: &Mpv) -> Result<()> {
        let state = self.state.clone();
        let event_senders = Arc::new(RwLock::new(self.event_senders.clone()));

        // Observe position
        mpv.observe_property("time-pos", move |pos: Option<f64>| {
            if let Some(pos) = pos {
                let mut s = state.write();
                s.position = pos;
                s.duration = s.duration.max(pos);
            }
        })?;

        // Observe duration
        mpv.observe_property("duration", move |dur: Option<f64>| {
            if let Some(dur) = dur {
                let mut s = state.write();
                s.duration = dur;
            }
        })?;

        // Observe pause
        mpv.observe_property("pause", move |paused: bool| {
            let mut s = state.write();
            s.status = if paused {
                PlaybackStatus::Paused
            } else {
                PlaybackStatus::Playing
            };
        })?;

        // Observe volume
        mpv.observe_property("volume", move |vol: Option<f64>| {
            if let Some(vol) = vol {
                let mut s = state.write();
                s.volume = vol as f32 / 100.0;
            }
        })?;

        // Observe mute
        mpv.observe_property("mute", move |muted: bool| {
            let mut s = state.write();
            s.muted = muted;
        })?;

        // Observe speed
        mpv.observe_property("speed", move |speed: Option<f64>| {
            if let Some(speed) = speed {
                let mut s = state.write();
                s.speed = speed as f32;
            }
        })?;

        // Observe fullscreen
        mpv.observe_property("fullscreen", move |fs: bool| {
            let mut s = state.write();
            s.fullscreen = fs;
        })?;

        // Observe track changes
        mpv.observe_property("track-list", move |tracks: Option<Vec<mpv::Track>>| {
            if let Some(tracks) = tracks {
                // Update audio/subtitle tracks
            }
        })?;

        Ok(())
    }

    /// Update internal state from MPV
    async fn update_state(&self) {
        if let Some(mpv) = &self.mpv {
            let mut state = self.state.write();

            if let Ok(pos) = mpv.get_property::<f64>("time-pos") {
                state.position = pos;
            }
            if let Ok(dur) = mpv.get_property::<f64>("duration") {
                state.duration = dur;
            }
            if let Ok(paused) = mpv.get_property::<bool>("pause") {
                state.status = if paused {
                    PlaybackStatus::Paused
                } else {
                    PlaybackStatus::Playing
                };
            }
            if let Ok(vol) = mpv.get_property::<f64>("volume") {
                state.volume = vol as f32 / 100.0;
            }
            if let Ok(muted) = mpv.get_property::<bool>("mute") {
                state.muted = muted;
            }
            if let Ok(speed) = mpv.get_property::<f64>("speed") {
                state.speed = speed as f32;
            }
            if let Ok(fs) = mpv.get_property::<bool>("fullscreen") {
                state.fullscreen = fs;
            }
        }
    }
}

#[async_trait::async_trait]
impl Player for MpvPlayer {
    async fn initialize(&mut self) -> Result<()> {
        self.init_mpv().await
    }

    async fn load(&mut self, media: MediaInfo) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;

        // Stop current playback
        mpv.set_property("pause", true)?;

        // Load new media
        mpv.command(&["loadfile", &media.stream_url, "replace"])?;

        // Wait for media to load
        tokio::time::sleep(Duration::from_millis(500)).await;

        // Update state
        {
            let mut state = self.state.write();
            state.media_id = Some(media.id.clone());
            state.media_type = media.media_type.clone();
            state.title = media.title.clone();
            state.stream_url = media.stream_url.clone();
            state.status = PlaybackStatus::Buffering;
            state.duration = media.duration;
            state.available_qualities = media.qualities.iter().map(|q| q.id.clone()).collect();
            state.available_audio = media.audio_tracks.clone();
            state.available_subtitles = media.subtitle_tracks.clone();
        }

        *self.current_media.write() = Some(media);

        // Start playback
        self.play().await?;

        self.emit_event(PlayerEvent::Started {
            media_id: state.read().media_id.clone().unwrap_or_default(),
        })
        .await;

        Ok(())
    }

    async fn play(&mut self) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("pause", false)?;
        Ok(())
    }

    async fn pause(&mut self) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("pause", true)?;
        Ok(())
    }

    async fn stop(&mut self) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.command(&["stop"])?;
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
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("time-pos", position)?;
        self.emit_event(PlayerEvent::PositionChanged {
            position,
            duration: self.state.read().duration,
        })
        .await;
        Ok(())
    }

    async fn set_volume(&mut self, volume: f32) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        let vol = (volume.clamp(0.0, 1.0) * 100.0) as i64;
        mpv.set_property("volume", vol)?;
        self.emit_event(PlayerEvent::VolumeChanged {
            volume,
            muted: self.state.read().muted,
        })
        .await;
        Ok(())
    }

    async fn volume(&self) -> f32 {
        self.state.read().volume
    }

    async fn set_muted(&mut self, muted: bool) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("mute", muted)?;
        let vol = self.state.read().volume;
        self.emit_event(PlayerEvent::VolumeChanged { volume: vol, muted })
            .await;
        Ok(())
    }

    async fn is_muted(&self) -> bool {
        self.state.read().muted
    }

    async fn set_speed(&mut self, speed: f32) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("speed", speed as f64)?;
        self.emit_event(PlayerEvent::SpeedChanged { speed }).await;
        Ok(())
    }

    async fn speed(&self) -> f32 {
        self.state.read().speed
    }

    async fn set_quality(&mut self, quality_id: &str) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;

        // Find quality in available
        let qualities = self.state.read().available_qualities.clone();
        if !qualities.contains(&quality_id.to_string()) {
            return Err(PlayerError::InvalidQuality(quality_id.to_string()).into());
        }

        // MPV handles quality via ytdl or adaptive streaming
        // For HLS/DASH, we can use --hls-bitrate or similar
        // This is a simplified implementation
        mpv.set_property(
            "ytdl-format",
            &format!("bestvideo[height<={}]+bestaudio/best", quality_id),
        )?;

        // Reload to apply
        let url = self.state.read().stream_url.clone();
        mpv.command(&["loadfile", &url, "replace"])?;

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
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;

        // Find track index
        let tracks = self.state.read().available_audio.clone();
        if let Some(idx) = tracks.iter().position(|t| t.id == track_id) {
            mpv.set_property("aid", (idx + 1) as i64)?; // MPV uses 1-based index
            {
                let mut state = self.state.write();
                state.selected_audio = Some(track_id.to_string());
            }
            self.emit_event(PlayerEvent::AudioTrackChanged {
                track_id: track_id.to_string(),
            })
            .await;
        } else {
            return Err(PlayerError::InvalidTrack(track_id.to_string()).into());
        }
        Ok(())
    }

    async fn current_audio_track(&self) -> Option<String> {
        self.state.read().selected_audio.clone()
    }

    async fn available_audio_tracks(&self) -> Vec<AudioTrack> {
        self.state.read().available_audio.clone()
    }

    async fn set_subtitle_track(&mut self, track_id: Option<&str>) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;

        match track_id {
            Some(id) => {
                let tracks = self.state.read().available_subtitles.clone();
                if let Some(idx) = tracks.iter().position(|t| t.id == id) {
                    mpv.set_property("sid", (idx + 1) as i64)?;
                    {
                        let mut state = self.state.write();
                        state.selected_subtitle = Some(id.to_string());
                    }
                    self.emit_event(PlayerEvent::SubtitleTrackChanged {
                        track_id: Some(id.to_string()),
                    })
                    .await;
                } else {
                    return Err(PlayerError::InvalidTrack(id.to_string()).into());
                }
            }
            None => {
                mpv.set_property("sid", "no")?;
                {
                    let mut state = self.state.write();
                    state.selected_subtitle = None;
                }
                self.emit_event(PlayerEvent::SubtitleTrackChanged { track_id: None })
                    .await;
            }
        }
        Ok(())
    }

    async fn current_subtitle_track(&self) -> Option<String> {
        self.state.read().selected_subtitle.clone()
    }

    async fn available_subtitle_tracks(&self) -> Vec<SubtitleTrack> {
        self.state.read().available_subtitles.clone()
    }

    async fn toggle_subtitles(&mut self) -> Result<()> {
        let visible = !self.state.read().selected_subtitle.is_none();
        self.set_subtitles_visible(visible).await
    }

    async fn set_subtitles_visible(&mut self, visible: bool) -> Result<()> {
        if visible {
            if self.state.read().selected_subtitle.is_none() {
                // Enable first subtitle track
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
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("fullscreen", fullscreen)?;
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
        // MPV doesn't have native PiP, but we can simulate with window management
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("ontop", pip)?;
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
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        match ratio {
            Some(r) => mpv.set_property("video-aspect-override", r)?,
            None => mpv.set_property("video-aspect-override", "-1")?,
        }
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
        self.update_state().await;
        self.state.read().clone()
    }

    async fn position(&self) -> f64 {
        self.state.read().position
    }

    async fn duration(&self) -> f64 {
        self.state.read().duration
    }

    async fn status(&self) -> PlaybackStatus {
        self.state.read().status
    }

    async fn add_subtitle(&mut self, url: &str, language: &str, name: &str) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.command(&["sub-add", url, "select", "auto", language, name])?;

        // Add to our track list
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
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;

        // Find track index
        let tracks = self.state.read().available_subtitles.clone();
        if let Some(idx) = tracks.iter().position(|t| t.id == track_id) {
            mpv.command(&["sub-remove", &(idx + 1).to_string()])?;

            {
                let mut state = self.state.write();
                state.available_subtitles.retain(|t| t.id != track_id);
                if state.selected_subtitle.as_ref() == Some(&track_id.to_string()) {
                    state.selected_subtitle = None;
                }
            }
        }

        Ok(())
    }

    async fn screenshot(&mut self, path: &Path) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.command(&["screenshot-to-file", path.to_str().unwrap(), "subtitles"])?;
        Ok(())
    }

    async fn video_dimensions(&self) -> (i32, i32) {
        if let Some(mpv) = &self.mpv {
            if let Ok((w, h)) = mpv.get_property::<(i32, i32)>("video-out-params") {
                return (w, h);
            }
        }
        (0, 0)
    }

    async fn set_vo_driver(&mut self, driver: &str) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("vo", driver)?;
        Ok(())
    }

    async fn set_ao_driver(&mut self, driver: &str) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("ao", driver)?;
        Ok(())
    }

    async fn set_hwaccel(&mut self, enabled: bool) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("hwdec", if enabled { "auto-safe" } else { "no" })?;
        self.hwaccel_enabled = enabled;
        Ok(())
    }

    async fn set_deinterlace(&mut self, enabled: bool) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("deinterlace", if enabled { "yes" } else { "no" })?;
        Ok(())
    }

    async fn set_interpolation(&mut self, enabled: bool) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("interpolation", if enabled { "yes" } else { "no" })?;
        Ok(())
    }

    async fn set_interpolation_algorithm(&mut self, algorithm: &str) -> Result<()> {
        let mpv = self.mpv.as_ref().ok_or(PlayerError::NotInitialized)?;
        mpv.set_property("tscale", algorithm)?;
        Ok(())
    }

    fn add_event_listener(&self, listener: Box<dyn PlayerEventListener>) {
        self.event_handler.add_listener(listener);
    }

    fn remove_event_listener(&self, listener_id: Uuid) {
        self.event_handler.remove_listener(listener_id);
    }

    async fn shutdown(&mut self) -> Result<()> {
        if let Some(mpv) = self.mpv.take() {
            mpv.command(&["quit"])?;
        }
        self.initialized = false;
        Ok(())
    }
}

impl MpvPlayer {
    /// Emit event to all listeners
    async fn emit_event(&self, event: PlayerEvent) {
        self.event_handler.emit(event).await;
    }
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            media_id: None,
            media_type: "unknown".to_string(),
            title: "".to_string(),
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mpv_player_creation() {
        let config = PlayerConfig::default();
        let player = MpvPlayer::new(config).await;
        assert!(player.is_ok());
    }
}
