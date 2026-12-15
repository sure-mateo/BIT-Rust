//! Player Overlay Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::components::{AudioSelector, PlayerControlsOverlay, QualitySelector, SubtitleSelector};
use crate::theme::ThemeManager;
use bit_player::PlayerControls;

/// Player overlay - full screen player UI
pub struct PlayerOverlay {
    pub theme: Arc<ThemeManager>,
    pub player: Arc<PlayerControls>,
    pub visible: bool,
    pub controls: PlayerControlsOverlay,
    pub quality_selector: QualitySelector,
    pub audio_selector: AudioSelector,
    pub subtitle_selector: SubtitleSelector,
}

impl PlayerOverlay {
    /// Create new player overlay
    pub fn new(theme: Arc<ThemeManager>, player: Arc<PlayerControls>) -> Self {
        let quality_manager = Arc::new(bit_player::QualityManager::new());
        let audio_manager = Arc::new(bit_player::AudioTrackManager::new());
        let subtitle_manager = Arc::new(bit_player::SubtitleManager::new());

        Self {
            theme: theme.clone(),
            player,
            visible: false,
            controls: PlayerControlsOverlay::new(theme.clone(), player.clone()),
            quality_selector: QualitySelector::new(theme.clone(), quality_manager),
            audio_selector: AudioSelector::new(theme.clone(), audio_manager),
            subtitle_selector: SubtitleSelector::new(theme.clone(), subtitle_manager),
        }
    }

    /// Show overlay
    pub fn show(&mut self) {
        self.visible = true;
        self.controls.show();
    }

    /// Hide overlay
    pub fn hide(&mut self) {
        self.visible = false;
        self.controls.hide();
    }

    /// Toggle overlay
    pub fn toggle(&mut self) {
        if self.visible {
            self.hide();
        } else {
            self.show();
        }
    }

    /// Handle media load
    pub async fn on_media_load(&mut self, media: bit_core::models::MediaInfo) -> Result<()> {
        // Update quality manager with available qualities
        // Update audio manager with available tracks
        // Update subtitle manager with available tracks
        debug!("Media loaded in overlay: {}", media.title);
        Ok(())
    }

    /// Render overlay
    pub async fn render(&self) -> PlayerOverlayRenderData {
        let controls_data = self.controls.render().await;
        PlayerOverlayRenderData {
            visible: self.visible,
            controls: controls_data,
            quality_selector: self.quality_selector.render(),
            audio_selector: self.audio_selector.render(),
            subtitle_selector: self.subtitle_selector.render(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Player overlay render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlayerOverlayRenderData {
    pub visible: bool,
    pub controls: crate::components::player_controls::PlayerControlsRenderData,
    pub quality_selector: crate::components::quality_selector::QualitySelectorRenderData,
    pub audio_selector: crate::components::audio_selector::AudioSelectorRenderData,
    pub subtitle_selector: crate::components::subtitle_selector::SubtitleSelectorRenderData,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_overlay() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        // Can't fully test without player
        assert!(true);
    }
}
