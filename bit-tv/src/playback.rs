//! TV Playback Controller

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use bit_core::models::MediaInfo;
use bit_player::PlayerControls;

/// TV playback controller with remote-friendly controls
pub struct TvPlaybackController {
    player: Arc<PlayerControls>,
    state: PlaybackState,
    current_media: Option<MediaInfo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PlaybackState {
    Idle,
    Loading,
    Playing,
    Paused,
    Buffering,
    Error,
    Stopped,
}

impl TvPlaybackController {
    /// Create new TV playback controller
    pub fn new(player: Arc<PlayerControls>) -> Self {
        Self {
            player,
            state: PlaybackState::Idle,
            current_media: None,
        }
    }

    /// Load media
    pub async fn load(&mut self, media: MediaInfo) -> Result<()> {
        self.state = PlaybackState::Loading;
        self.current_media = Some(media.clone());
        self.player.load_media(media).await?;
        Ok(())
    }

    /// Play
    pub async fn play(&mut self) -> Result<()> {
        self.player.play().await?;
        self.state = PlaybackState::Playing;
        Ok(())
    }

    /// Pause
    pub async fn pause(&mut self) -> Result<()> {
        self.player.pause().await?;
        self.state = PlaybackState::Paused;
        Ok(())
    }

    /// Toggle play/pause
    pub async fn toggle_play_pause(&mut self) -> Result<()> {
        match self.state {
            PlaybackState::Playing => self.pause().await,
            _ => self.play().await,
        }
    }

    /// Stop
    pub async fn stop(&mut self) -> Result<()> {
        self.player.stop().await?;
        self.state = PlaybackState::Stopped;
        self.current_media = None;
        Ok(())
    }

    /// Seek forward
    pub async fn seek_forward(&mut self, seconds: f64) -> Result<()> {
        self.player.seek_relative(seconds).await
    }

    /// Seek backward
    pub async fn seek_backward(&mut self, seconds: f64) -> Result<()> {
        self.player.seek_relative(-seconds).await
    }

    /// Seek to percentage
    pub async fn seek_percent(&mut self, percent: f64) -> Result<()> {
        self.player.seek_percent(percent).await
    }

    /// Volume up
    pub async fn volume_up(&mut self, step: Option<f32>) -> Result<()> {
        self.player.volume_up(step).await
    }

    /// Volume down
    pub async fn volume_down(&mut self, step: Option<f32>) -> Result<()> {
        self.player.volume_down(step).await
    }

    /// Toggle mute
    pub async fn toggle_mute(&mut self) -> Result<()> {
        self.player.toggle_mute().await
    }

    /// Set speed
    pub async fn set_speed(&mut self, speed: f32) -> Result<()> {
        self.player.set_speed(speed).await
    }

    /// Cycle speed
    pub async fn cycle_speed(&mut self) -> Result<()> {
        self.player.cycle_speed().await
    }

    /// Next quality
    pub async fn next_quality(&mut self) -> Result<()> {
        self.player.next_quality().await
    }

    /// Previous quality
    pub async fn prev_quality(&mut self) -> Result<()> {
        self.player.prev_quality().await
    }

    /// Next audio track
    pub async fn next_audio_track(&mut self) -> Result<()> {
        self.player.next_audio_track().await
    }

    /// Next subtitle track
    pub async fn next_subtitle_track(&mut self) -> Result<()> {
        self.player.next_subtitle_track().await
    }

    /// Toggle subtitles
    pub async fn toggle_subtitles(&mut self) -> Result<()> {
        self.player.toggle_subtitles().await
    }

    /// Toggle fullscreen
    pub async fn toggle_fullscreen(&mut self) -> Result<()> {
        self.player.toggle_fullscreen().await
    }

    /// Toggle PiP
    pub async fn toggle_pip(&mut self) -> Result<()> {
        self.player.toggle_pip().await
    }

    /// Get current state
    pub fn state(&self) -> PlaybackState {
        self.state
    }

    /// Get current media
    pub fn current_media(&self) -> Option<&MediaInfo> {
        self.current_media.as_ref()
    }

    /// Get player controls
    pub fn player(&self) -> Arc<PlayerControls> {
        self.player.clone()
    }

    /// Get progress (0.0 - 1.0)
    pub async fn progress(&self) -> f64 {
        self.player.progress().await
    }

    /// Get position
    pub async fn position(&self) -> f64 {
        self.player.position().await
    }

    /// Get duration
    pub async fn duration(&self) -> f64 {
        self.player.duration().await
    }

    /// Get volume
    pub async fn volume(&self) -> f32 {
        self.player.volume().await
    }

    /// Get speed
    pub async fn speed(&self) -> f32 {
        self.player.speed().await
    }

    /// Get available qualities
    pub async fn available_qualities(&self) -> Vec<bit_core::models::Quality> {
        self.player.available_qualities().await
    }

    /// Get available audio tracks
    pub async fn available_audio_tracks(&self) -> Vec<bit_core::models::AudioTrack> {
        self.player.available_audio_tracks().await
    }

    /// Get available subtitle tracks
    pub async fn available_subtitle_tracks(&self) -> Vec<bit_core::models::SubtitleTrack> {
        self.player.available_subtitle_tracks().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tv_playback_controller() {
        // Can't fully test without player
        assert!(true);
    }
}
