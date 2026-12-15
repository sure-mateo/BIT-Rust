//! Badge Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Badge component
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Badge {
    pub theme: Arc<ThemeManager>,
    pub label: String,
    pub variant: BadgeVariant,
    pub size: BadgeSize,
    pub dot: bool,
    pub on_click: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BadgeVariant {
    Default,
    Primary,
    Secondary,
    Success,
    Warning,
    Error,
    Outline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BadgeSize {
    Small,
    Medium,
    Large,
}

impl Badge {
    /// Create new badge
    pub fn new(theme: Arc<ThemeManager>, label: String) -> Self {
        Self {
            theme,
            label,
            variant: BadgeVariant::Default,
            size: BadgeSize::Medium,
            dot: false,
            on_click: None,
        }
    }

    /// Set variant
    pub fn with_variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Set size
    pub fn with_size(mut self, size: BadgeSize) -> Self {
        self.size = size;
        self
    }

    /// Set dot indicator
    pub fn with_dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    /// Set click handler
    pub fn on_click(mut self, action: String) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Get CSS classes
    pub fn classes(&self) -> Vec<String> {
        let mut classes = vec!["badge".to_string()];
        classes.push(format!(
            "badge-{}",
            format!("{:?}", self.variant).to_lowercase()
        ));
        classes.push(format!(
            "badge-{}",
            format!("{:?}", self.size).to_lowercase()
        ));
        if self.dot {
            classes.push("badge-dot".to_string());
        }
        classes
    }

    /// Render
    pub fn render(&self) -> BadgeRenderData {
        BadgeRenderData {
            label: self.label.clone(),
            variant: self.variant,
            size: self.size,
            dot: self.dot,
            on_click: self.on_click.clone(),
            classes: self.classes(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Badge render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BadgeRenderData {
    pub label: String,
    pub variant: BadgeVariant,
    pub size: BadgeSize,
    pub dot: bool,
    pub on_click: Option<String>,
    pub classes: Vec<String>,
    pub theme: crate::theme::SlintTheme,
}

/// Status badge preset
pub fn status_badge(theme: Arc<ThemeManager>, status: &str) -> Badge {
    let (label, variant) = match status.to_lowercase().as_str() {
        "live" => ("LIVE", BadgeVariant::Error),
        "recording" => ("REC", BadgeVariant::Error),
        "upcoming" => ("UPCOMING", BadgeVariant::Warning),
        "ended" => ("ENDED", BadgeVariant::Secondary),
        "hd" | "1080p" => ("HD", BadgeVariant::Success),
        "4k" | "2160p" => ("4K", BadgeVariant::Primary),
        "dolby" => ("DOLBY", BadgeVariant::Primary),
        "hdr" => ("HDR", BadgeVariant::Warning),
        "new" => ("NEW", BadgeVariant::Primary),
        "popular" => ("POPULAR", BadgeVariant::Warning),
        "trending" => ("TRENDING", BadgeVariant::Warning),
        _ => (status.to_uppercase().as_str(), BadgeVariant::Default),
    };
    Badge::new(theme, label.to_string())
        .with_variant(variant)
        .with_size(BadgeSize::Small)
}

/// Quality badge preset
pub fn quality_badge(theme: Arc<ThemeManager>, quality: &str) -> Badge {
    let variant = match quality.to_lowercase().as_str() {
        "4k" | "2160p" => BadgeVariant::Primary,
        "1440p" => BadgeVariant::Primary,
        "1080p" => BadgeVariant::Success,
        "720p" => BadgeVariant::Default,
        "480p" => BadgeVariant::Secondary,
        "360p" => BadgeVariant::Outline,
        _ => BadgeVariant::Default,
    };
    Badge::new(theme, quality.to_uppercase())
        .with_variant(variant)
        .with_size(BadgeSize::Small)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_badge() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let badge = Badge::new(theme, "NEW".to_string())
            .with_variant(BadgeVariant::Primary)
            .with_size(BadgeSize::Small);

        assert_eq!(badge.variant, BadgeVariant::Primary);
        assert_eq!(badge.size, BadgeSize::Small);
    }

    #[test]
    fn test_status_badge() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let badge = status_badge(theme, "live");
        assert_eq!(badge.variant, BadgeVariant::Error);
        assert_eq!(badge.label, "LIVE");
    }
}
