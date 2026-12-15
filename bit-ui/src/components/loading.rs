//! Loading Indicator Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Loading indicator
pub struct LoadingIndicator {
    pub theme: Arc<ThemeManager>,
    pub size: LoadingSize,
    pub message: Option<String>,
    pub overlay: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LoadingSize {
    Small,
    Medium,
    Large,
}

impl LoadingIndicator {
    /// Create new loading indicator
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            size: LoadingSize::Medium,
            message: None,
            overlay: false,
        }
    }

    /// Set size
    pub fn with_size(mut self, size: LoadingSize) -> Self {
        self.size = size;
        self
    }

    /// Set message
    pub fn with_message(mut self, message: String) -> Self {
        self.message = Some(message);
        self
    }

    /// Set overlay mode
    pub fn with_overlay(mut self, overlay: bool) -> Self {
        self.overlay = overlay;
        self
    }

    /// Get CSS class for size
    pub fn size_class(&self) -> &'static str {
        match self.size {
            LoadingSize::Small => "loading-sm",
            LoadingSize::Medium => "loading-md",
            LoadingSize::Large => "loading-lg",
        }
    }

    /// Render
    pub fn render(&self) -> LoadingRenderData {
        LoadingRenderData {
            size: self.size,
            message: self.message.clone(),
            overlay: self.overlay,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Loading render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LoadingRenderData {
    pub size: LoadingSize,
    pub message: Option<String>,
    pub overlay: bool,
    pub theme: crate::theme::SlintTheme,
}

/// Skeleton loader for content placeholders
pub struct Skeleton {
    pub theme: Arc<ThemeManager>,
    pub variant: SkeletonVariant,
    pub width: Option<String>,
    pub height: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkeletonVariant {
    Text,
    Circular,
    Rectangular,
    Card,
    MediaCard,
    ChannelRow,
}

impl Skeleton {
    pub fn new(theme: Arc<ThemeManager>, variant: SkeletonVariant) -> Self {
        Self {
            theme,
            variant,
            width: None,
            height: None,
        }
    }

    pub fn with_size(mut self, width: Option<String>, height: Option<String>) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn render(&self) -> SkeletonRenderData {
        SkeletonRenderData {
            variant: self.variant,
            width: self.width.clone(),
            height: self.height.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Skeleton render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SkeletonRenderData {
    pub variant: SkeletonVariant,
    pub width: Option<String>,
    pub height: Option<String>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_loading_indicator() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let loading = LoadingIndicator::new(theme);
        assert_eq!(loading.size, LoadingSize::Medium);
    }

    #[test]
    fn test_skeleton() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let skeleton = Skeleton::new(theme, SkeletonVariant::Card);
        assert_eq!(skeleton.variant, SkeletonVariant::Card);
    }
}
