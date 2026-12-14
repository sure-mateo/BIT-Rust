//! Leanback Adapter for Android TV

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use crate::tv::{TvScreen, TvInterface};

/// Leanback adapter for Android TV integration
pub struct LeanbackAdapter {
    pub theme: Arc<ThemeManager>,
    pub tv_interface: Arc<TvInterface>,
    pub rows: Vec<LeanbackRow>,
    pub headers: Vec<LeanbackHeader>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LeanbackRow {
    pub id: String,
    pub title: String,
    pub items: Vec<LeanbackItem>,
    pub header: Option<LeanbackHeader>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LeanbackItem {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub image: Option<String>,
    pub badge: Option<String>,
    pub action: String,
    pub content_type: LeanbackContentType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeanbackContentType {
    Movie,
    Series,
    LiveChannel,
    Playlist,
    App,
    Settings,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LeanbackHeader {
    pub id: String,
    pub title: String,
    pub icon: Option<String>,
    pub action: Option<String>,
}

impl LeanbackAdapter {
    /// Create new leanback adapter
    pub fn new(theme: Arc<ThemeManager>, tv_interface: Arc<TvInterface>) -> Self {
        Self {
            theme,
            tv_interface,
            rows: Vec::new(),
            headers: Vec::new(),
        }
    }

    /// Build rows for current screen
    pub async fn build_rows(&mut self, screen: TvScreen) -> Result<()> {
        self.rows.clear();

        match screen {
            TvScreen::Home => self.build_home_rows().await?,
            TvScreen::Live => self.build_live_rows().await?,
            TvScreen::Movies => self.build_movies_rows().await?,
            TvScreen::Series => self.build_series_rows().await?,
            TvScreen::Library => self.build_library_rows().await?,
            TvScreen::Settings => self.build_settings_rows().await?,
            _ => {}
        }

        Ok(())
    }

    /// Build home screen rows
    async fn build_home_rows(&mut self) -> Result<()> {
        // Continue watching row
        self.rows.push(LeanbackRow {
            id: "continue_watching".to_string(),
            title: "Continue Watching".to_string(),
            items: vec![
                LeanbackItem {
                    id: "cw_1".to_string(),
                    title: "Movie Title".to_string(),
                    description: Some("Episode 5 • 45%".to_string()),
                    image: None,
                    badge: Some("45%".to_string()),
                    action: "play_cw_1".to_string(),
                    content_type: LeanbackContentType::Movie,
                },
            ],
            header: Some(LeanbackHeader {
                id: "cw_header".to_string(),
                title: "Continue Watching".to_string(),
                icon: Some("play-circle".to_string()),
                action: Some("show_all_continue".to_string()),
            }),
        });

        // Trending movies
        self.rows.push(LeanbackRow {
            id: "trending_movies".to_string(),
            title: "Trending Movies".to_string(),
            items: vec![
                LeanbackItem {
                    id: "tm_1".to_string(),
                    title: "Popular Movie".to_string(),
                    description: Some("2024 • Action • 8.5★".to_string()),
                    image: None,
                    badge: Some("4K HDR".to_string()),
                    action: "play_tm_1".to_string(),
                    content_type: LeanbackContentType::Movie,
                },
            ],
            header: Some(LeanbackHeader {
                id: "tm_header".to_string(),
                title: "Trending Movies".to_string(),
                icon: Some("film".to_string()),
                action: Some("show_all_movies".to_string()),
            }),
        });

        // Trending series
        self.rows.push(LeanbackRow {
            id: "trending_series".to_string(),
            title: "Trending Series".to_string(),
            items: vec![
                LeanbackItem {
                    id: "ts_1".to_string(),
                    title: "Popular Series".to_string(),
                    description: Some("3 Seasons • 30 Episodes • 8.8★".to_string()),
                    image: None,
                    badge: Some("4K".to_string()),
                    action: "play_ts_1".to_string(),
                    content_type: LeanbackContentType::Series,
                },
            ],
            header: Some(LeanbackHeader {
                id: "ts_header".to_string(),
                title: "Trending Series".to_string(),
                icon: Some("tv".to_string()),
                action: Some("show_all_series".to_string()),
            }),
        });

        // Live TV
        self.rows.push(LeanbackRow {
            id: "live_tv".to_string(),
            title: "Live TV".to_string(),
            items: vec![
                LeanbackItem {
                    id: "live_1".to_string(),
                    title: "Sports Channel".to_string(),
                    description: Some("Live: Football Match".to_string()),
                    image: None,
                    badge: Some("LIVE".to_string()),
                    action: "play_live_1".to_string(),
                    content_type: LeanbackContentType::LiveChannel,
                },
            ],
            header: Some(LeanbackHeader {
                id: "live_header".to_string(),
                title: "Live TV".to_string(),
                icon: Some("tv".to_string()),
                action: Some("show_all_live".to_string()),
            }),
        });

        Ok(())
    }

    /// Build live TV rows
    async fn build_live_rows(&mut self) -> Result<()> {
        let categories = ["Sports", "News", "Movies", "Entertainment", "Kids", "Documentary", "Music"];

        for (i, cat) in categories.iter().enumerate() {
            self.rows.push(LeanbackRow {
                id: format!("live_{}", cat.to_lowercase()),
                title: cat.to_string(),
                items: vec![
                    LeanbackItem {
                        id: format!("{}_1", cat.to_lowercase()),
                        title: format!("{} Channel 1", cat),
                        description: Some("HD • Live".to_string()),
                        image: None,
                        badge: Some("HD".to_string()),
                        action: format!("play_{}_1", cat.to_lowercase()),
                        content_type: LeanbackContentType::LiveChannel,
                    },
                ],
                header: None,
            });
        }

        Ok(())
    }

    /// Build movies rows
    async fn build_movies_rows(&mut self) -> Result<()> {
        let categories = [
            ("popular", "Popular Movies"),
            ("top_rated", "Top Rated"),
            ("upcoming", "Upcoming"),
            ("now_playing", "Now Playing"),
        ];

        for (id, title) in categories {
            self.rows.push(LeanbackRow {
                id: format!("movies_{}", id),
                title: title.to_string(),
                items: vec![
                    LeanbackItem {
                        id: format!("{}_1", id),
                        title: "Movie Title".to_string(),
                        description: Some("2024 • Action • 8.5★".to_string()),
                        image: None,
                        badge: Some("4K".to_string()),
                        action: format!("play_movies_{}_1", id),
                        content_type: LeanbackContentType::Movie,
                    },
                ],
                header: Some(LeanbackHeader {
                    id: format!("header_{}", id),
                    title: title.to_string(),
                    icon: Some("film".to_string()),
                    action: Some(format!("show_all_movies_{}", id)),
                }),
            });
        }

        Ok(())
    }

    /// Build series rows
    async fn build_series_rows(&mut self) -> Result<()> {
        let categories = [
            ("popular", "Popular Series"),
            ("top_rated", "Top Rated"),
            ("on_the_air", "On The Air"),
            ("airing_today", "Airing Today"),
        ];

        for (id, title) in categories {
            self.rows.push(LeanbackRow {
                id: format!("series_{}", id),
                title: title.to_string(),
                items: vec![
                    LeanbackItem {
                        id: format!("{}_1", id),
                        title: "Series Title".to_string(),
                        description: Some("3 Seasons • 8.8★".to_string()),
                        image: None,
                        badge: Some("4K".to_string()),
                        action: format!("play_series_{}_1", id),
                        content_type: LeanbackContentType::Series,
                    },
                ],
                header: Some(LeanbackHeader {
                    id: format!("header_{}", id),
                    title: title.to_string(),
                    icon: Some("tv".to_string()),
                    action: Some(format!("show_all_series_{}", id)),
                }),
            });
        }

        Ok(())
    }

    /// Build library rows
    async fn build_library_rows(&mut self) -> Result<()> {
        self.rows.push(LeanbackRow {
            id: "favorites".to_string(),
            title: "Favorites".to_string(),
            items: vec![
                LeanbackItem {
                    id: "fav_1".to_string(),
                    title: "Favorite Item".to_string(),
                    description: Some("Channel".to_string()),
                    image: None,
                    badge: None,
                    action: "play_fav_1".to_string(),
                    content_type: LeanbackContentType::LiveChannel,
                },
            ],
            header: None,
        });

        self.rows.push(LeanbackRow {
            id: "watch_history".to_string(),
            title: "Watch History".to_string(),
            items: vec![
                LeanbackItem {
                    id: "hist_1".to_string(),
                    title: "Watched Item".to_string(),
                    description: Some("2 hours ago".to_string()),
                    image: None,
                    badge: None,
                    action: "play_hist_1".to_string(),
                    content_type: LeanbackContentType::Movie,
                },
            ],
            header: None,
        });

        self.rows.push(LeanbackRow {
            id: "watchlist".to_string(),
            title: "Watchlist".to_string(),
            items: vec![
                LeanbackItem {
                    id: "wl_1".to_string(),
                    title: "Watchlist Item".to_string(),
                    description: Some("Added yesterday".to_string()),
                    image: None,
                    badge: None,
                    action: "play_wl_1".to_string(),
                    content_type: LeanbackContentType::Series,
                },
            ],
            header: None,
        });

        Ok(())
    }

    /// Build settings rows
    async fn build_settings_rows(&mut self) -> Result<()> {
        let settings = [
            ("language", "Language", "English"),
            ("theme", "Theme", "Dark"),
            ("density", "UI Density", "Full"),
            ("hw_accel", "Hardware Acceleration", "On"),
            ("auto_quality", "Auto Quality", "On"),
            ("clear_cache", "Clear Cache", ""),
            ("sync", "Sync Data", "Off"),
            ("logout", "Sign Out", ""),
        ];

        for (id, title, value) in settings {
            self.rows.push(LeanbackRow {
                id: format!("setting_{}", id),
                title: title.to_string(),
                items: vec![
                    LeanbackItem {
                        id: format!("{}_value", id),
                        title: value.to_string(),
                        description: Some(title.to_string()),
                        image: None,
                        badge: None,
                        action: format!("change_{}", id),
                        content_type: LeanbackContentType::Settings,
                    },
                ],
                header: None,
            });
        }

        Ok(())
    }

    /// Get rows
    pub fn rows(&self) -> &[LeanbackRow] {
        &self.rows
    }

    /// Get headers
    pub fn headers(&self) -> &[LeanbackHeader] {
        &self.headers
    }

    /// Render leanback
    pub fn render(&self) -> LeanbackRenderData {
        LeanbackRenderData {
            rows: self.rows.clone(),
            headers: self.headers.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Leanback render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LeanbackRenderData {
    pub rows: Vec<LeanbackRow>,
    pub headers: Vec<LeanbackHeader>,
    pub theme: crate::theme::SlintTheme,
}

/// Leanback presenter for rendering
pub struct LeanbackPresenter {
    pub adapter: Arc<LeanbackAdapter>,
}

impl LeanbackPresenter {
    pub fn new(adapter: Arc<LeanbackAdapter>) -> Self {
        Self { adapter }
    }

    /// Present row
    pub fn present_row(&self, row_index: usize) -> Option<LeanbackRow> {
        self.adapter.rows.get(row_index).cloned()
    }

    /// Present item
    pub fn present_item(&self, row_index: usize, item_index: usize) -> Option<LeanbackItem> {
        self.adapter.rows.get(row_index).and_then(|r| r.items.get(item_index).cloned())
    }

    /// Get focused item action
    pub fn focused_action(&self, row_index: usize, item_index: usize) -> Option<String> {
        self.present_item(row_index, item_index).map(|i| i.action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_leanback_adapter() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let tv_interface = Arc::new(crate::tv::TvInterface::new(theme.clone()));
        let mut adapter = LeanbackAdapter::new(theme, tv_interface);

        adapter.build_rows(TvScreen::Home).await.unwrap();
        assert!(!adapter.rows.is_empty());
        assert_eq!(adapter.rows.len(), 4); // continue, movies, series, live
    }
}