//! Leanback Adapter for Android TV

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use bit_core::models::MediaInfo;

/// Leanback adapter for Android TV integration
pub struct LeanbackAdapter {
    rows: Vec<LeanbackRow>,
    headers: Vec<LeanbackHeader>,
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
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            headers: Vec::new(),
        }
    }

    /// Build rows for home screen
    pub fn build_home_rows(&mut self) -> Result<()> {
        self.rows.clear();

        // Continue watching row
        self.rows.push(LeanbackRow {
            id: "continue_watching".to_string(),
            title: "Continue Watching".to_string(),
            items: vec![LeanbackItem {
                id: "cw_1".to_string(),
                title: "Sample Movie".to_string(),
                description: Some("Episode 5 • 45%".to_string()),
                image: None,
                badge: Some("45%".to_string()),
                action: "play_cw_1".to_string(),
                content_type: LeanbackContentType::Movie,
            }],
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
            items: vec![LeanbackItem {
                id: "tm_1".to_string(),
                title: "Popular Movie".to_string(),
                description: Some("2024 • Action • 8.5★".to_string()),
                image: None,
                badge: Some("4K HDR".to_string()),
                action: "play_tm_1".to_string(),
                content_type: LeanbackContentType::Movie,
            }],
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
            items: vec![LeanbackItem {
                id: "ts_1".to_string(),
                title: "Popular Series".to_string(),
                description: Some("3 Seasons • 30 Episodes • 8.8★".to_string()),
                image: None,
                badge: Some("4K".to_string()),
                action: "play_ts_1".to_string(),
                content_type: LeanbackContentType::Series,
            }],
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
            items: vec![LeanbackItem {
                id: "live_1".to_string(),
                title: "Sports Channel".to_string(),
                description: Some("Live: Football Match".to_string()),
                image: None,
                badge: Some("LIVE".to_string()),
                action: "play_live_1".to_string(),
                content_type: LeanbackContentType::LiveChannel,
            }],
            header: Some(LeanbackHeader {
                id: "live_header".to_string(),
                title: "Live TV".to_string(),
                icon: Some("tv".to_string()),
                action: Some("show_all_live".to_string()),
            }),
        });

        Ok(())
    }

    /// Build rows from media items
    pub fn build_from_media(
        &mut self,
        title: &str,
        items: Vec<MediaInfo>,
        content_type: LeanbackContentType,
    ) -> Result<()> {
        let leanback_items: Vec<LeanbackItem> = items
            .into_iter()
            .map(|item| LeanbackItem {
                id: item.id.clone(),
                title: item.title,
                description: item.description,
                image: item.poster,
                badge: item.quality,
                action: format!("play_{}", item.id),
                content_type,
            })
            .collect();

        self.rows.push(LeanbackRow {
            id: title.to_lowercase().replace(' ', "_"),
            title: title.to_string(),
            items: leanback_items,
            header: Some(LeanbackHeader {
                id: format!("header_{}", title.to_lowercase().replace(' ', "_")),
                title: title.to_string(),
                icon: None,
                action: Some(format!(
                    "show_all_{}",
                    title.to_lowercase().replace(' ', "_")
                )),
            }),
        });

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

    /// Clear all rows
    pub fn clear(&mut self) {
        self.rows.clear();
        self.headers.clear();
    }
}

impl Default for LeanbackAdapter {
    fn default() -> Self {
        Self::new()
    }
}

/// Leanback presenter for rendering
pub struct LeanbackPresenter {
    adapter: Arc<LeanbackAdapter>,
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
        self.adapter
            .rows
            .get(row_index)
            .and_then(|r| r.items.get(item_index).cloned())
    }

    /// Get focused item action
    pub fn focused_action(&self, row_index: usize, item_index: usize) -> Option<String> {
        self.present_item(row_index, item_index).map(|i| i.action)
    }

    /// Get total row count
    pub fn row_count(&self) -> usize {
        self.adapter.rows.len()
    }

    /// Get item count for row
    pub fn item_count(&self, row_index: usize) -> usize {
        self.adapter
            .rows
            .get(row_index)
            .map(|r| r.items.len())
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_leanback_adapter() {
        let mut adapter = LeanbackAdapter::new();
        adapter.build_home_rows().unwrap();
        assert_eq!(adapter.rows.len(), 4);
    }
}
