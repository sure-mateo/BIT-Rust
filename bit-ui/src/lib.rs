//! BIT UI Library
//!
//! Slint-based UI with Liquid Glass theme, iOS-like navigation, Dark/Lite modes

#![warn(missing_docs, missing_debug_implementations)]
#![allow(clippy::module_name_repetitions)]

pub mod account;
pub mod app;
pub mod components;
pub mod navigation;
pub mod player_ui;
pub mod screens;
pub mod settings;
pub mod theme;
pub mod tv;

pub use account::AccountDashboard;
pub use app::BitApp;
pub use navigation::NavigationController;
pub use player_ui::PlayerOverlay;
pub use settings::SettingsManager;
pub use theme::{LiquidGlass, Theme, ThemeMode, UiDensity};
pub use tv::TvInterface;

use bit_core::{Config, CryptoService, Database};
use bit_player::PlayerControls;
use std::sync::Arc;

/// UI factory for creating UI instances
pub struct UiFactory;

impl UiFactory {
    /// Create UI based on configuration
    pub async fn create(
        config: &Config,
        db: Arc<Database>,
        crypto: Arc<CryptoService>,
        player: Arc<PlayerControls>,
    ) -> anyhow::Result<BitApp> {
        BitApp::new(config.clone(), db, crypto, player).await
    }
}

/// UI Configuration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UiConfig {
    pub theme: ThemeMode,
    pub density: UiDensity,
    pub accent_color: String,
    pub animations_enabled: bool,
    pub animation_speed: f32,
    pub liquid_glass_enabled: bool,
    pub liquid_glass_intensity: f32,
    pub rtl_enabled: bool,
    pub font_family: String,
    pub font_scale: f32,
    pub window_width: u32,
    pub window_height: u32,
    pub window_maximized: bool,
    pub window_fullscreen: bool,
    pub remember_window_state: bool,
    pub system_tray_enabled: bool,
    pub minimize_to_tray: bool,
    pub close_to_tray: bool,
    pub start_minimized: bool,
    pub hardware_acceleration: bool,
    pub vsync_enabled: bool,
    pub max_fps: u32,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            density: UiDensity::Full,
            accent_color: "#00d4ff".to_string(),
            animations_enabled: true,
            animation_speed: 1.0,
            liquid_glass_enabled: true,
            liquid_glass_intensity: 0.8,
            rtl_enabled: false,
            font_family: "SF Pro Display, Inter, Noto Sans, system-ui".to_string(),
            font_scale: 1.0,
            window_width: 1280,
            window_height: 720,
            window_maximized: false,
            window_fullscreen: false,
            remember_window_state: true,
            system_tray_enabled: true,
            minimize_to_tray: true,
            close_to_tray: false,
            start_minimized: false,
            hardware_acceleration: true,
            vsync_enabled: true,
            max_fps: 0,
        }
    }
}

/// Theme mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

/// UI density
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UiDensity {
    Full,
    Lite,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ui_config_default() {
        let config = UiConfig::default();
        assert_eq!(config.theme, ThemeMode::Dark);
        assert_eq!(config.density, UiDensity::Full);
    }
}
