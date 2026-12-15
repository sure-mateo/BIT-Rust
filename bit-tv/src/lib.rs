//! BIT TV Library
//!
//! Android TV / Smart TV specific functionality

#![warn(missing_docs, missing_debug_implementations)]
#![allow(clippy::module_name_repetitions)]

#[cfg(target_os = "android")]
pub mod android;
pub mod input;
pub mod leanback;
pub mod playback;
pub mod recommendations;

#[cfg(target_os = "android")]
pub use android::{AndroidTvService, MediaSessionCompat, TvInputService};

pub use input::{RemoteButton, TvInputHandler};
pub use leanback::{LeanbackAdapter, LeanbackItem, LeanbackRow};
pub use playback::{PlaybackState, TvPlaybackController};
pub use recommendations::{Recommendation, RecommendationProvider};

use bit_core::Config;
use bit_ui::tv::TvInterface;
use std::sync::Arc;

/// TV module factory
pub struct TvFactory;

impl TvFactory {
    /// Create TV interface
    pub fn create_tv_interface(config: &Config) -> Arc<TvInterface> {
        let theme = Arc::new(bit_ui::theme::ThemeManager::new(
            bit_ui::theme::Theme::dark(),
        ));
        Arc::new(TvInterface::new(theme))
    }

    #[cfg(target_os = "android")]
    /// Create Android TV service
    pub fn create_android_service() -> anyhow::Result<AndroidTvService> {
        AndroidTvService::new()
    }
}

/// TV configuration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TvConfig {
    pub enable_leanback: bool,
    pub enable_recommendations: bool,
    pub enable_live_tv: bool,
    pub enable_picture_in_picture: bool,
    pub default_pip_size: bit_ui::tv::PipSize,
    pub default_pip_position: bit_ui::tv::PipPosition,
    pub screensaver_timeout_secs: u32,
    pub screensaver_enabled: bool,
}

impl Default for TvConfig {
    fn default() -> Self {
        Self {
            enable_leanback: true,
            enable_recommendations: true,
            enable_live_tv: true,
            enable_picture_in_picture: true,
            default_pip_size: bit_ui::tv::PipSize::Medium,
            default_pip_position: bit_ui::tv::PipPosition::BottomRight,
            screensaver_timeout_secs: 300,
            screensaver_enabled: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tv_config_default() {
        let config = TvConfig::default();
        assert!(config.enable_leanback);
        assert!(config.enable_recommendations);
    }
}
