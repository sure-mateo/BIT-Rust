//! Spinner Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Spinner component
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Spinner {
    pub theme: Arc<ThemeManager>,
    pub size: SpinnerSize,
    pub variant: SpinnerVariant,
    pub color: Option<String>,
    pub speed: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpinnerSize {
    XSmall, // 12px
    Small,  // 16px
    Medium, // 24px
    Large,  // 32px
    XLarge, // 48px
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpinnerVariant {
    Default,
    Ring,
    Dots,
    Pulse,
    Bars,
}

impl Spinner {
    /// Create new spinner
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            size: SpinnerSize::Medium,
            variant: SpinnerVariant::Default,
            color: None,
            speed: 1.0,
        }
    }

    /// Set size
    pub fn with_size(mut self, size: SpinnerSize) -> Self {
        self.size = size;
        self
    }

    /// Set variant
    pub fn with_variant(mut self, variant: SpinnerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Set color
    pub fn with_color(mut self, color: String) -> Self {
        self.color = Some(color);
        self
    }

    /// Set speed
    pub fn with_speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// Get size in pixels
    pub fn size_px(&self) -> u32 {
        match self.size {
            SpinnerSize::XSmall => 12,
            SpinnerSize::Small => 16,
            SpinnerSize::Medium => 24,
            SpinnerSize::Large => 32,
            SpinnerSize::XLarge => 48,
        }
    }

    /// Get CSS classes
    pub fn classes(&self) -> Vec<String> {
        let mut classes = vec!["spinner".to_string()];
        classes.push(format!(
            "spinner-{}",
            format!("{:?}", self.size).to_lowercase()
        ));
        classes.push(format!(
            "spinner-{}",
            format!("{:?}", self.variant).to_lowercase()
        ));
        classes
    }

    /// Get animation duration
    pub fn animation_duration(&self) -> f32 {
        match self.variant {
            SpinnerVariant::Default => 1.0 / self.speed,
            SpinnerVariant::Ring => 1.4 / self.speed,
            SpinnerVariant::Dots => 1.2 / self.speed,
            SpinnerVariant::Pulse => 1.5 / self.speed,
            SpinnerVariant::Bars => 0.8 / self.speed,
        }
    }

    /// Render
    pub fn render(&self) -> SpinnerRenderData {
        SpinnerRenderData {
            size: self.size,
            size_px: self.size_px(),
            variant: self.variant,
            color: self.color.clone(),
            speed: self.speed,
            animation_duration: self.animation_duration(),
            classes: self.classes(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Spinner render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SpinnerRenderData {
    pub size: SpinnerSize,
    pub size_px: u32,
    pub variant: SpinnerVariant,
    pub color: Option<String>,
    pub speed: f32,
    pub animation_duration: f32,
    pub classes: Vec<String>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spinner() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let spinner = Spinner::new(theme)
            .with_size(SpinnerSize::Large)
            .with_variant(SpinnerVariant::Ring)
            .with_speed(1.5);

        assert_eq!(spinner.size, SpinnerSize::Large);
        assert_eq!(spinner.variant, SpinnerVariant::Ring);
        assert_eq!(spinner.size_px(), 32);
    }
}
