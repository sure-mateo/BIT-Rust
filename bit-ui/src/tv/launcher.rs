//! TV Launcher

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// TV launcher for Android TV home screen
pub struct TvLauncher {
    pub theme: Arc<ThemeManager>,
    pub channels: Vec<LauncherChannel>,
    pub programs: Vec<LauncherProgram>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LauncherChannel {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub banner: Option<String>,
    pub description: String,
    pub intent: String,
    pub order: i32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LauncherProgram {
    pub id: String,
    pub channel_id: String,
    pub title: String,
    pub description: String,
    pub poster: Option<String>,
    pub banner: Option<String>,
    pub start_time: chrono::DateTime<chrono::Utc>,
    pub end_time: chrono::DateTime<chrono::Utc>,
    pub duration: i64,
    pub content_type: String,
    pub intent: String,
}

impl TvLauncher {
    /// Create new TV launcher
    pub fn new(theme: Arc<ThemeManager>) -> Self {
        Self {
            theme,
            channels: Vec::new(),
            programs: Vec::new(),
        }
    }

    /// Add channel
    pub fn add_channel(&mut self, channel: LauncherChannel) {
        self.channels.push(channel);
        self.channels.sort_by_key(|c| c.order);
    }

    /// Add program
    pub fn add_program(&mut self, program: LauncherProgram) {
        self.programs.push(program);
    }

    /// Get channels for launcher
    pub fn get_channels(&self) -> Vec<LauncherChannel> {
        self.channels.clone()
    }

    /// Get programs for channel
    pub fn get_programs(&self, channel_id: &str) -> Vec<LauncherProgram> {
        self.programs
            .iter()
            .filter(|p| p.channel_id == channel_id)
            .cloned()
            .collect()
    }

    /// Build default channels
    pub fn build_default(&mut self) {
        self.channels = vec![
            LauncherChannel {
                id: "continue_watching".to_string(),
                name: "Continue Watching".to_string(),
                icon: "play-circle".to_string(),
                banner: None,
                description: "Pick up where you left off".to_string(),
                intent: "bitlive://library?tab=continue".to_string(),
                order: 0,
            },
            LauncherChannel {
                id: "live_tv".to_string(),
                name: "Live TV".to_string(),
                icon: "tv".to_string(),
                banner: None,
                description: "Live television channels".to_string(),
                intent: "bitlive://live".to_string(),
                order: 1,
            },
            LauncherChannel {
                id: "movies".to_string(),
                name: "Movies".to_string(),
                icon: "film".to_string(),
                banner: None,
                description: "Popular and new movies".to_string(),
                intent: "bitlive://movies".to_string(),
                order: 2,
            },
            LauncherChannel {
                id: "series".to_string(),
                name: "Series".to_string(),
                icon: "tv".to_string(),
                banner: None,
                description: "TV series and shows".to_string(),
                intent: "bitlive://series".to_string(),
                order: 3,
            },
            LauncherChannel {
                id: "library".to_string(),
                name: "My Library".to_string(),
                icon: "book-open".to_string(),
                banner: None,
                description: "Favorites, watchlist, and playlists".to_string(),
                intent: "bitlive://library".to_string(),
                order: 4,
            },
        ];
    }

    /// Render launcher
    pub fn render(&self) -> TvLauncherRenderData {
        TvLauncherRenderData {
            channels: self.channels.clone(),
            programs: self.programs.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// TV launcher render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TvLauncherRenderData {
    pub channels: Vec<LauncherChannel>,
    pub programs: Vec<LauncherProgram>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tv_launcher() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let mut launcher = TvLauncher::new(theme);
        launcher.build_default();

        assert_eq!(launcher.channels.len(), 5);
        assert_eq!(launcher.channels[0].name, "Continue Watching");
    }
}
