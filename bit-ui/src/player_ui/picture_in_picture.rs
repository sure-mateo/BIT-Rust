//! Picture-in-Picture Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Picture-in-Picture manager
pub struct PictureInPicture {
    pub theme: Arc<ThemeManager>,
    pub enabled: bool,
    pub position: PipPosition,
    pub size: PipSize,
    pub always_on_top: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PipPosition {
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PipSize {
    Small,  // 160x90
    Medium, // 320x180
    Large,  // 480x270
    Custom, // Custom size
}

impl PictureInPicture {
    /// Create new PiP manager
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            enabled: false,
            position: PipPosition::BottomRight,
            size: PipSize::Medium,
            always_on_top: true,
        }
    }

    /// Enable PiP
    pub fn enable(&mut self) {
        self.enabled = true;
    }

    /// Disable PiP
    pub fn disable(&mut self) {
        self.enabled = false;
    }

    /// Toggle PiP
    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    /// Set position
    pub fn set_position(&mut self, position: PipPosition) {
        self.position = position;
    }

    /// Set size
    pub fn set_size(&mut self, size: PipSize) {
        self.size = size;
    }

    /// Set custom size
    pub fn set_custom_size(&mut self, width: u32, height: u32) {
        self.size = PipSize::Custom;
        // Store custom dimensions
    }

    /// Get size in pixels
    pub fn size_px(&self) -> (u32, u32) {
        match self.size {
            PipSize::Small => (160, 90),
            PipSize::Medium => (320, 180),
            PipSize::Large => (480, 270),
            PipSize::Custom => (320, 180), // Default fallback
        }
    }

    /// Get position CSS
    pub fn position_css(&self) -> String {
        match self.position {
            PipPosition::TopRight => "top: 16px; right: 16px;".to_string(),
            PipPosition::TopLeft => "top: 16px; left: 16px;".to_string(),
            PipPosition::BottomRight => "bottom: 16px; right: 16px;".to_string(),
            PipPosition::BottomLeft => "bottom: 16px; left: 16px;".to_string(),
            PipPosition::Center => {
                "top: 50%; left: 50%; transform: translate(-50%, -50%);".to_string()
            }
        }
    }

    /// Render
    pub fn render(&self) -> PictureInPictureRenderData {
        let (width, height) = self.size_px();
        PictureInPictureRenderData {
            enabled: self.enabled,
            position: self.position,
            size: self.size,
            width,
            height,
            always_on_top: self.always_on_top,
            position_css: self.position_css(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// PiP render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PictureInPictureRenderData {
    pub enabled: bool,
    pub position: PipPosition,
    pub size: PipSize,
    pub width: u32,
    pub height: u32,
    pub always_on_top: bool,
    pub position_css: String,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pip() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let pip = PictureInPicture::new(theme);
        assert!(!pip.enabled);

        pip.enable();
        assert!(pip.enabled);

        pip.set_position(PipPosition::TopLeft);
        assert_eq!(pip.position, PipPosition::TopLeft);
    }
}
