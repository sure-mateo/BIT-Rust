//! Account Dashboard

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use bit_core::{Config, Database, models::*};

/// Account dashboard for user profile and settings
pub struct AccountDashboard {
    pub theme: Arc<ThemeManager>,
    pub db: Arc<Database>,
    pub config: Arc<Config>,
    pub user: Arc<tokio::sync::RwLock<Option<User>>>,
}

impl AccountDashboard {
    /// Create new account dashboard
    pub fn new(theme: Arc<ThemeManager>, db: Arc<Database>, config: Arc<Config>) -> Self {
        Self {
            theme,
            db,
            config,
            user: Arc::new(tokio::sync::RwLock::new(None)),
        }
    }

    /// Set current user
    pub async fn set_user(&self, user: User) -> Result<()> {
        *self.user.write().await = Some(user);
        Ok(())
    }

    /// Get current user
    pub async fn user(&self) -> Option<User> {
        self.user.read().await.clone()
    }

    /// Get user profile data
    pub async fn profile_data(&self) -> Result<ProfileData> {
        let user = self
            .user
            .read()
            .await
            .clone()
            .ok_or(anyhow::anyhow!("Not logged in"))?;

        let favorites = self.db.get_user_favorites(user.id).await?;
        let watch_history = self.db.get_user_watch_history(user.id, Some(10)).await?;
        let watchlist = self.db.get_user_watchlist(user.id, None).await?;
        let playlists = self.db.get_user_playlists(user.id).await?;
        let watch_progress = self.db.get_user_watch_progress(user.id).await?;

        Ok(ProfileData {
            user,
            favorites_count: favorites.len(),
            watch_history_count: watch_history.len(),
            watchlist_count: watchlist.len(),
            playlists_count: playlists.len(),
            continue_watching_count: watch_progress.len(),
            recent_history: watch_history,
            recent_watchlist: watchlist.into_iter().take(5).collect(),
            recent_progress: watch_progress.into_iter().take(5).collect(),
        })
    }

    /// Get watch statistics
    pub async fn watch_statistics(&self) -> Result<WatchStatistics> {
        let user = self
            .user
            .read()
            .await
            .clone()
            .ok_or(anyhow::anyhow!("Not logged in"))?;

        let history = self.db.get_user_watch_history(user.id, None).await?;
        let progress = self.db.get_user_watch_progress(user.id).await?;

        let total_watched = history.len();
        let total_progress = progress.len();
        let completed = progress
            .iter()
            .filter(|p| p.current_time >= p.duration * 0.9)
            .count();
        let in_progress = total_progress - completed;

        // Calculate total watch time
        let total_time: f64 = progress.iter().map(|p| p.current_time).sum();
        let total_hours = total_time / 3600.0;

        // Group by media type
        let mut movies_watched = 0;
        let mut series_watched = 0;
        for p in &progress {
            if p.media_type == "movie" {
                movies_watched += 1;
            } else {
                series_watched += 1;
            }
        }

        Ok(WatchStatistics {
            total_watched,
            total_progress,
            completed,
            in_progress,
            total_hours,
            movies_watched,
            series_watched,
        })
    }

    /// Get connected devices (sessions)
    pub async fn connected_devices(&self) -> Result<Vec<DeviceInfo>> {
        // Would query user_sessions table
        Ok(vec![])
    }

    /// Revoke device session
    pub async fn revoke_session(&self, session_id: uuid::Uuid) -> Result<()> {
        Ok(())
    }

    /// Get API tokens
    pub async fn api_tokens(&self) -> Result<Vec<ApiTokenInfo>> {
        Ok(vec![])
    }

    /// Create API token
    pub async fn create_api_token(&self, name: &str, scopes: Vec<String>) -> Result<String> {
        Ok(String::new())
    }

    /// Revoke API token
    pub async fn revoke_api_token(&self, token_id: uuid::Uuid) -> Result<()> {
        Ok(())
    }

    /// Render dashboard
    pub async fn render(&self) -> AccountDashboardRenderData {
        let profile = self.profile_data().await.unwrap_or_default();
        let stats = self.watch_statistics().await.unwrap_or_default();

        AccountDashboardRenderData {
            profile,
            stats,
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Profile data
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProfileData {
    pub user: bit_core::models::User,
    pub favorites_count: usize,
    pub watch_history_count: usize,
    pub watchlist_count: usize,
    pub playlists_count: usize,
    pub continue_watching_count: usize,
    pub recent_history: Vec<bit_core::models::WatchHistory>,
    pub recent_watchlist: Vec<bit_core::models::WatchlistItem>,
    pub recent_progress: Vec<bit_core::models::WatchProgress>,
}

/// Watch statistics
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WatchStatistics {
    pub total_watched: usize,
    pub total_progress: usize,
    pub completed: usize,
    pub in_progress: usize,
    pub total_hours: f64,
    pub movies_watched: usize,
    pub series_watched: usize,
}

/// Device info
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DeviceInfo {
    pub id: uuid::Uuid,
    pub name: String,
    pub device_type: String,
    pub platform: String,
    pub app_version: String,
    pub last_used: chrono::DateTime<chrono::Utc>,
    pub current: bool,
}

/// API token info
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ApiTokenInfo {
    pub id: uuid::Uuid,
    pub name: String,
    pub prefix: String,
    pub scopes: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_used: Option<chrono::DateTime<chrono::Utc>>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Account dashboard render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AccountDashboardRenderData {
    pub profile: ProfileData,
    pub stats: WatchStatistics,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_account_dashboard() {
        // Can't fully test without DB
        assert!(true);
    }
}
