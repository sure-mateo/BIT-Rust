//! Skeleton Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Skeleton component for loading placeholders
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Skeleton {
    pub theme: Arc<ThemeManager>,
    pub variant: SkeletonVariant,
    pub width: Option<String>,
    pub height: Option<String>,
    pub border_radius: Option<String>,
    pub animation: SkeletonAnimation,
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
    Avatar,
    Button,
    Input,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkeletonAnimation {
    Pulse,
    Wave,
    Shimmer,
    None,
}

impl Skeleton {
    /// Create new skeleton
    pub fn new(theme: Arc<ThemeManager>, variant: SkeletonVariant) -> Self {
        Self {
            theme,
            variant,
            width: None,
            height: None,
            border_radius: None,
            animation: SkeletonAnimation::Pulse,
        }
    }

    /// Set width
    pub fn with_width(mut self, width: String) -> Self {
        self.width = Some(width);
        self
    }

    /// Set height
    pub fn with_height(mut self, height: String) -> Self {
        self.height = Some(height);
        self
    }

    /// Set border radius
    pub fn with_border_radius(mut self, border_radius: String) -> Self {
        self.border_radius = Some(border_radius);
        self
    }

    /// Set animation
    pub fn with_animation(mut self, animation: SkeletonAnimation) -> Self {
        self.animation = animation;
        self
    }

    /// Get default dimensions for variant
    pub fn default_size(&self) -> (Option<String>, Option<String>) {
        match self.variant {
            SkeletonVariant::Text => (Some("100%".to_string()), Some("16px".to_string())),
            SkeletonVariant::Circular => (Some("40px".to_string()), Some("40px".to_string())),
            SkeletonVariant::Rectangular => (Some("100%".to_string()), Some("100px".to_string())),
            SkeletonVariant::Card => (Some("100%".to_string()), Some("200px".to_string())),
            SkeletonVariant::MediaCard => (Some("100%".to_string()), Some("150px".to_string())),
            SkeletonVariant::ChannelRow => (Some("100%".to_string()), Some("80px".to_string())),
            SkeletonVariant::Avatar => (Some("40px".to_string()), Some("40px".to_string())),
            SkeletonVariant::Button => (Some("120px".to_string()), Some("40px".to_string())),
            SkeletonVariant::Input => (Some("100%".to_string()), Some("40px".to_string())),
        }
    }

    /// Get default border radius for variant
    pub fn default_border_radius(&self) -> String {
        match self.variant {
            SkeletonVariant::Circular => "50%".to_string(),
            SkeletonVariant::Avatar => "50%".to_string(),
            SkeletonVariant::Button => "8px".to_string(),
            SkeletonVariant::Input => "8px".to_string(),
            SkeletonVariant::Card => "12px".to_string(),
            SkeletonVariant::MediaCard => "12px".to_string(),
            _ => "4px".to_string(),
        }
    }

    /// Get CSS classes
    pub fn classes(&self) -> Vec<String> {
        let mut classes = vec!["skeleton".to_string()];
        classes.push(format!(
            "skeleton-{}",
            format!("{:?}", self.variant).to_lowercase()
        ));
        classes.push(format!(
            "skeleton-{}",
            format!("{:?}", self.animation).to_lowercase()
        ));
        classes
    }

    /// Render
    pub fn render(&self) -> SkeletonRenderData {
        let (width, height) = self.default_size();
        SkeletonRenderData {
            variant: self.variant,
            width: self.width.clone().or(width),
            height: self.height.clone().or(height),
            border_radius: self
                .border_radius
                .clone()
                .or(Some(self.default_border_radius())),
            animation: self.animation,
            classes: self.classes(),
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
    pub border_radius: Option<String>,
    pub animation: SkeletonAnimation,
    pub classes: Vec<String>,
    pub theme: crate::theme::SlintTheme,
}

/// Skeleton group for multiple skeletons
pub struct SkeletonGroup {
    pub theme: Arc<ThemeManager>,
    pub skeletons: Vec<Skeleton>,
}

impl SkeletonGroup {
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            skeletons: Vec::new(),
        }
    }

    pub fn add_skeleton(&mut self, skeleton: Skeleton) {
        self.skeletons.push(skeleton);
    }

    /// Preset: Media card skeleton
    pub fn media_card(theme: Arc<ThemeManager>) -> Self {
        let mut group = Self::new(theme);
        group.add_skeleton(Skeleton::new(theme.clone(), SkeletonVariant::MediaCard));
        group.add_skeleton(
            Skeleton::new(theme.clone(), SkeletonVariant::Text).with_height("16px".to_string()),
        );
        group.add_skeleton(
            Skeleton::new(theme.clone(), SkeletonVariant::Text)
                .with_height("14px".to_string())
                .with_width("60%".to_string()),
        );
        group
    }

    /// Preset: Channel row skeleton
    pub fn channel_row(theme: Arc<ThemeManager>) -> Self {
        let mut group = Self::new(theme);
        group.add_skeleton(
            Skeleton::new(theme.clone(), SkeletonVariant::Circular)
                .with_size("40px".to_string(), "40px".to_string()),
        );
        group.add_skeleton(
            Skeleton::new(theme.clone(), SkeletonVariant::Text).with_height("16px".to_string()),
        );
        group.add_skeleton(
            Skeleton::new(theme.clone(), SkeletonVariant::Text)
                .with_height("12px".to_string())
                .with_width("80%".to_string()),
        );
        group
    }

    /// Preset: List skeleton (multiple items)
    pub fn list(theme: Arc<ThemeManager>, count: usize, variant: SkeletonVariant) -> Self {
        let mut group = Self::new(theme);
        for _ in 0..count {
            group.add_skeleton(Skeleton::new(theme.clone(), variant));
        }
        group
    }

    pub fn render(&self) -> SkeletonGroupRenderData {
        SkeletonGroupRenderData {
            skeletons: self.skeletons.iter().map(|s| s.render()).collect(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Skeleton group render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SkeletonGroupRenderData {
    pub skeletons: Vec<SkeletonRenderData>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_skeleton() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let skeleton =
            Skeleton::new(theme, SkeletonVariant::Card).with_animation(SkeletonAnimation::Shimmer);

        assert_eq!(skeleton.variant, SkeletonVariant::Card);
        assert_eq!(skeleton.animation, SkeletonAnimation::Shimmer);
    }

    #[test]
    fn test_skeleton_group() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let group = SkeletonGroup::list(theme, 5, SkeletonVariant::Text);
        assert_eq!(group.skeletons.len(), 5);
    }
}
