//! Avatar Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Avatar component
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Avatar {
    pub theme: Arc<ThemeManager>,
    pub id: String,
    pub src: Option<String>,
    pub alt: Option<String>,
    pub name: Option<String>,
    pub size: AvatarSize,
    pub shape: AvatarShape,
    pub status: Option<AvatarStatus>,
    pub on_click: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AvatarSize {
    XSmall,  // 24px
    Small,   // 32px
    Medium,  // 40px
    Large,   // 56px
    XLarge,  // 72px
    XXLarge, // 96px
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AvatarShape {
    Circle,
    Square,
    Rounded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AvatarStatus {
    Online,
    Offline,
    Busy,
    Away,
}

impl Avatar {
    /// Create new avatar
    pub fn new(theme: Arc<ThemeManager>, id: String) -> Self {
        Self {
            theme,
            id,
            src: None,
            alt: None,
            name: None,
            size: AvatarSize::Medium,
            shape: AvatarShape::Circle,
            status: None,
            on_click: None,
        }
    }

    /// Set image source
    pub fn with_src(mut self, src: String) -> Self {
        self.src = Some(src);
        self
    }

    /// Set alt text
    pub fn with_alt(mut self, alt: String) -> Self {
        self.alt = Some(alt);
        self
    }

    /// Set name (for initials)
    pub fn with_name(mut self, name: String) -> Self {
        self.name = Some(name);
        self
    }

    /// Set size
    pub fn with_size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Set shape
    pub fn with_shape(mut self, shape: AvatarShape) -> Self {
        self.shape = shape;
        self
    }

    /// Set status
    pub fn with_status(mut self, status: AvatarStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Set click handler
    pub fn on_click(mut self, action: String) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Get size in pixels
    pub fn size_px(&self) -> u32 {
        match self.size {
            AvatarSize::XSmall => 24,
            AvatarSize::Small => 32,
            AvatarSize::Medium => 40,
            AvatarSize::Large => 56,
            AvatarSize::XLarge => 72,
            AvatarSize::XXLarge => 96,
        }
    }

    /// Get status size in pixels
    pub fn status_size_px(&self) -> u32 {
        match self.size {
            AvatarSize::XSmall => 8,
            AvatarSize::Small => 10,
            AvatarSize::Medium => 12,
            AvatarSize::Large => 16,
            AvatarSize::XLarge => 20,
            AvatarSize::XXLarge => 24,
        }
    }

    /// Get initials from name
    pub fn initials(&self) -> String {
        if let Some(name) = &self.name {
            let parts: Vec<&str> = name.split_whitespace().collect();
            if parts.len() >= 2 {
                format!(
                    "{}{}",
                    parts[0].chars().next().unwrap_or('?'),
                    parts[1].chars().next().unwrap_or('?')
                )
                .to_uppercase()
            } else if parts.len() == 1 {
                parts[0].chars().take(2).collect::<String>().to_uppercase()
            } else {
                "?".to_string()
            }
        } else {
            "?".to_string()
        }
    }

    /// Get CSS classes
    pub fn classes(&self) -> Vec<String> {
        let mut classes = vec!["avatar".to_string()];
        classes.push(format!(
            "avatar-{}",
            format!("{:?}", self.size).to_lowercase()
        ));
        classes.push(format!(
            "avatar-{}",
            format!("{:?}", self.shape).to_lowercase()
        ));
        if self.status.is_some() {
            classes.push("avatar-with-status".to_string());
        }
        classes
    }

    /// Get status classes
    pub fn status_classes(&self) -> Vec<String> {
        let mut classes = vec!["avatar-status".to_string()];
        if let Some(status) = self.status {
            classes.push(format!(
                "avatar-status-{}",
                format!("{:?}", status).to_lowercase()
            ));
        }
        classes
    }

    /// Render
    pub fn render(&self) -> AvatarRenderData {
        AvatarRenderData {
            id: self.id.clone(),
            src: self.src.clone(),
            alt: self.alt.clone().or_else(|| self.name.clone()),
            name: self.name.clone(),
            initials: self.initials(),
            size: self.size,
            size_px: self.size_px(),
            shape: self.shape,
            status: self.status,
            status_size_px: self.status_size_px(),
            on_click: self.on_click.clone(),
            classes: self.classes(),
            status_classes: self.status_classes(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Avatar render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AvatarRenderData {
    pub id: String,
    pub src: Option<String>,
    pub alt: Option<String>,
    pub name: Option<String>,
    pub initials: String,
    pub size: AvatarSize,
    pub size_px: u32,
    pub shape: AvatarShape,
    pub status: Option<AvatarStatus>,
    pub status_size_px: u32,
    pub on_click: Option<String>,
    pub classes: Vec<String>,
    pub status_classes: Vec<String>,
    pub theme: crate::theme::SlintTheme,
}

/// Avatar group for multiple avatars
pub struct AvatarGroup {
    pub theme: Arc<ThemeManager>,
    pub avatars: Vec<Avatar>,
    pub max_visible: usize,
    pub overlap: bool,
}

impl AvatarGroup {
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            avatars: Vec::new(),
            max_visible: 5,
            overlap: true,
        }
    }

    pub fn add_avatar(&mut self, avatar: Avatar) {
        self.avatars.push(avatar);
    }

    pub fn render(&self) -> AvatarGroupRenderData {
        let visible = self
            .avatars
            .iter()
            .take(self.max_visible)
            .map(|a| a.render())
            .collect();
        let remaining = if self.avatars.len() > self.max_visible {
            self.avatars.len() - self.max_visible
        } else {
            0
        };

        AvatarGroupRenderData {
            avatars: visible,
            remaining,
            overlap: self.overlap,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Avatar group render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AvatarGroupRenderData {
    pub avatars: Vec<AvatarRenderData>,
    pub remaining: usize,
    pub overlap: bool,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_avatar() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let avatar = Avatar::new(theme, "user1".to_string())
            .with_name("John Doe".to_string())
            .with_size(AvatarSize::Large)
            .with_status(AvatarStatus::Online);

        assert_eq!(avatar.initials(), "JD");
        assert_eq!(avatar.size_px(), 56);
        assert_eq!(avatar.status_size_px(), 16);
    }

    #[test]
    fn test_avatar_group() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let mut group = AvatarGroup::new(theme);
        group.add_avatar(
            Avatar::new(group.theme.clone(), "1".to_string()).with_name("User 1".to_string()),
        );
        group.add_avatar(
            Avatar::new(group.theme.clone(), "2".to_string()).with_name("User 2".to_string()),
        );
        assert_eq!(group.avatars.len(), 2);
    }
}
