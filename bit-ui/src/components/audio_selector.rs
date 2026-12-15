//! Audio Track Selector Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::player::audio_track::languages;
use crate::theme::ThemeManager;
use bit_player::{AudioTrack, AudioTrackManager};

/// Audio track selector component
pub struct AudioSelector {
    pub theme: Arc<ThemeManager>,
    pub audio_manager: Arc<AudioTrackManager>,
    pub on_select: Option<String>,
}

impl AudioSelector {
    /// Create new audio selector
    pub fn new(theme: Arc<ThemeManager>, audio_manager: Arc<AudioTrackManager>) -> Self {
        Self {
            theme,
            audio_manager,
            on_select: None,
        }
    }

    /// Set select handler
    pub fn on_select(mut self, action: String) -> Self {
        self.on_select = Some(action);
        self
    }

    /// Get available tracks
    pub fn tracks(&self) -> Vec<AudioTrack> {
        self.audio_manager.tracks()
    }

    /// Get selected track
    pub fn selected(&self) -> Option<AudioTrack> {
        self.audio_manager.selected_track_obj()
    }

    /// Select track
    pub fn select(&self, track_id: &str) {
        self.audio_manager.select_track(track_id);
    }

    /// Get preferred track
    pub fn preferred(&self, languages: &[String]) -> Option<AudioTrack> {
        self.audio_manager.preferred_track(languages)
    }

    /// Render
    pub fn render(&self) -> AudioSelectorRenderData {
        AudioSelectorRenderData {
            tracks: self.tracks(),
            selected: self.selected(),
            on_select: self.on_select.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Audio selector render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AudioSelectorRenderData {
    pub tracks: Vec<bit_core::models::AudioTrack>,
    pub selected: Option<bit_core::models::AudioTrack>,
    pub on_select: Option<String>,
    pub theme: crate::theme::SlintTheme,
}

/// Audio track display info
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AudioTrackDisplay {
    pub track: bit_core::models::AudioTrack,
    pub display_name: String,
    pub language_name: String,
    pub language_native: String,
    pub codec_name: String,
    pub is_lossless: bool,
    pub is_surround: bool,
}

impl AudioTrackDisplay {
    pub fn from_track(track: bit_core::models::AudioTrack) -> Self {
        Self {
            display_name: track.display_name(),
            language_name: languages::language_name(&track.language),
            language_native: languages::language_native_name(&track.language),
            codec_name: crate::player::audio_track::codecs::codec_name(&track.codec),
            is_lossless: crate::player::audio_track::codecs::is_lossless(&track.codec),
            is_surround: crate::player::audio_track::codecs::is_surround(&track.codec),
            track,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_selector() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let am = Arc::new(bit_player::AudioTrackManager::new());
        let selector = AudioSelector::new(theme, am);
        assert!(selector.tracks().is_empty());
    }
}
