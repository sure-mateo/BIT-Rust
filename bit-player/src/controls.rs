//! Player Controls
//!
//! High-level player controls for UI integration.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use tokio::sync::RwLock;
use tracing::debug;

use super::Player;
use super::player_trait::*;

/// High-level player controls
pub struct PlayerControls {
    player: Arc<RwLock<Option<Box<dyn Player>>>>,
    config: super::PlayerConfig,
}

impl PlayerControls {
    /// Create new player controls
    pub fn new(config: super::PlayerConfig) -> Self {
        Self {
            player: Arc::new(RwLock::new(None)),
            config,
        }
    }

    /// Set player instance
    pub async fn set_player(&self, player: Box<dyn Player>) {
        *self.player.write().await = Some(player);
    }

    /// Get player instance
    pub async fn player(&self) -> Option<Box<dyn Player>> {
        // Can't clone Box<dyn Player>, so we return a reference-like access
        None
    }

    /// Play
    pub async fn play(&self) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            player.play().await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Pause
    pub async fn pause(&self) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            player.pause().await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Toggle play/pause
    pub async fn toggle_play_pause(&self) -> Result<()> {
        let status = self.status().await;
        match status {
            PlaybackStatus::Playing => self.pause().await,
            _ => self.play().await,
        }
    }

    /// Stop
    pub async fn stop(&self) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            player.stop().await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Seek forward/backward
    pub async fn seek_relative(&self, seconds: f64) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            let pos = player.position().await + seconds;
            let dur = player.duration().await;
            player.seek(pos.clamp(0.0, dur)).await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Seek to percentage (0.0 - 1.0)
    pub async fn seek_percent(&self, percent: f64) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            let dur = player.duration().await;
            player.seek(dur * percent.clamp(0.0, 1.0)).await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Set volume (0.0 - 1.0)
    pub async fn set_volume(&self, volume: f32) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            player.set_volume(volume.clamp(0.0, 1.0)).await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Volume up
    pub async fn volume_up(&self, step: Option<f32>) -> Result<()> {
        let step = step.unwrap_or(0.1);
        let vol = self.volume().await + step;
        self.set_volume(vol).await
    }

    /// Volume down
    pub async fn volume_down(&self, step: Option<f32>) -> Result<()> {
        let step = step.unwrap_or(0.1);
        let vol = self.volume().await - step;
        self.set_volume(vol).await
    }

    /// Toggle mute
    pub async fn toggle_mute(&self) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            let muted = player.is_muted().await;
            player.set_muted(!muted).await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Set speed
    pub async fn set_speed(&self, speed: f32) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            // Clamp to available speeds
            let speeds = &self.config.playback_speeds;
            let clamped = speeds
                .iter()
                .min_by(|a, b| (a - speed).abs().partial_cmp(&(b - speed).abs()).unwrap())
                .copied()
                .unwrap_or(speed);
            player.set_speed(clamped).await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Cycle speed
    pub async fn cycle_speed(&self) -> Result<()> {
        let current = self.speed().await;
        let speeds = &self.config.playback_speeds;
        if let Some(idx) = speeds.iter().position(|&s| (s - current).abs() < 0.01) {
            let next_idx = (idx + 1) % speeds.len();
            self.set_speed(speeds[next_idx]).await
        } else {
            self.set_speed(speeds[0]).await
        }
    }

    /// Next quality
    pub async fn next_quality(&self) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            let qualities = player.available_qualities().await;
            let current = player.current_quality().await.unwrap_or_default();
            if let Some(idx) = qualities.iter().position(|q| q.id == current) {
                let next_idx = (idx + 1) % qualities.len();
                player.set_quality(&qualities[next_idx].id).await
            } else if !qualities.is_empty() {
                player.set_quality(&qualities[0].id).await
            } else {
                Ok(())
            }
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Previous quality
    pub async fn prev_quality(&self) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            let qualities = player.available_qualities().await;
            let current = player.current_quality().await.unwrap_or_default();
            if let Some(idx) = qualities.iter().position(|q| q.id == current) {
                let prev_idx = if idx == 0 {
                    qualities.len() - 1
                } else {
                    idx - 1
                };
                player.set_quality(&qualities[prev_idx].id).await
            } else if !qualities.is_empty() {
                player.set_quality(&qualities[qualities.len() - 1].id).await
            } else {
                Ok(())
            }
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Next audio track
    pub async fn next_audio_track(&self) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            let tracks = player.available_audio_tracks().await;
            let current = player.current_audio_track().await.unwrap_or_default();
            if let Some(idx) = tracks.iter().position(|t| t.id == current) {
                let next_idx = (idx + 1) % tracks.len();
                player.set_audio_track(&tracks[next_idx].id).await
            } else if !tracks.is_empty() {
                player.set_audio_track(&tracks[0].id).await
            } else {
                Ok(())
            }
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Next subtitle track
    pub async fn next_subtitle_track(&self) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            let tracks = player.available_subtitle_tracks().await;
            let current = player.current_subtitle_track().await.unwrap_or_default();
            if let Some(idx) = tracks.iter().position(|t| t.id == current) {
                let next_idx = (idx + 1) % tracks.len();
                player.set_subtitle_track(Some(&tracks[next_idx].id)).await
            } else if !tracks.is_empty() {
                player.set_subtitle_track(Some(&tracks[0].id)).await
            } else {
                player.set_subtitle_track(None).await
            }
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Toggle subtitles
    pub async fn toggle_subtitles(&self) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            player.toggle_subtitles().await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Toggle fullscreen
    pub async fn toggle_fullscreen(&self) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            let fs = player.is_fullscreen().await;
            player.set_fullscreen(!fs).await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Toggle PiP
    pub async fn toggle_pip(&self) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            let pip = player.is_pip().await;
            player.set_pip(!pip).await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Get current state
    pub async fn state(&self) -> PlayerState {
        if let Some(player) = &*self.player.read().await {
            player.state().await
        } else {
            PlayerState::default()
        }
    }

    /// Get position
    pub async fn position(&self) -> f64 {
        if let Some(player) = &*self.player.read().await {
            player.position().await
        } else {
            0.0
        }
    }

    /// Get duration
    pub async fn duration(&self) -> f64 {
        if let Some(player) = &*self.player.read().await {
            player.duration().await
        } else {
            0.0
        }
    }

    /// Get progress (0.0 - 1.0)
    pub async fn progress(&self) -> f64 {
        let pos = self.position().await;
        let dur = self.duration().await;
        if dur > 0.0 { pos / dur } else { 0.0 }
    }

    /// Get status
    pub async fn status(&self) -> PlaybackStatus {
        if let Some(player) = &*self.player.read().await {
            player.status().await
        } else {
            PlaybackStatus::Stopped
        }
    }

    /// Get volume
    pub async fn volume(&self) -> f32 {
        if let Some(player) = &*self.player.read().await {
            player.volume().await
        } else {
            1.0
        }
    }

    /// Get speed
    pub async fn speed(&self) -> f32 {
        if let Some(player) = &*self.player.read().await {
            player.speed().await
        } else {
            1.0
        }
    }

    /// Get available speeds
    pub fn available_speeds(&self) -> &[f32] {
        &self.config.playback_speeds
    }

    /// Get available qualities
    pub async fn available_qualities(&self) -> Vec<Quality> {
        if let Some(player) = &*self.player.read().await {
            player.available_qualities().await
        } else {
            vec![]
        }
    }

    /// Get available audio tracks
    pub async fn available_audio_tracks(&self) -> Vec<AudioTrack> {
        if let Some(player) = &*self.player.read().await {
            player.available_audio_tracks().await
        } else {
            vec![]
        }
    }

    /// Get available subtitle tracks
    pub async fn available_subtitle_tracks(&self) -> Vec<SubtitleTrack> {
        if let Some(player) = &*self.player.read().await {
            player.available_subtitle_tracks().await
        } else {
            vec![]
        }
    }

    /// Add external subtitle
    pub async fn add_subtitle(&self, url: &str, language: &str, name: &str) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            player.add_subtitle(url, language, name).await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Take screenshot
    pub async fn screenshot(&self, path: &std::path::Path) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            player.screenshot(path).await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Load media
    pub async fn load_media(&self, media: MediaInfo) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            player.load(media).await
        } else {
            Err(anyhow::anyhow!("No player loaded"))
        }
    }

    /// Shutdown
    pub async fn shutdown(&self) -> Result<()> {
        if let Some(player) = &mut *self.player.write().await {
            player.shutdown().await
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_controls_creation() {
        let config = super::PlayerConfig::default();
        let controls = PlayerControls::new(config);
        assert_eq!(controls.available_speeds().len(), 10);
    }
}
