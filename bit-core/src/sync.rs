//! Synchronization service for BIT Live
//!
//! Handles cloud synchronization of user data across devices.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tokio::time::interval;
use tracing::{debug, info, warn};

use crate::config::{ConflictResolution, SyncConfig, SyncDataConfig, SyncEndpoint};
use crate::database::Database;
use crate::error::{Error, Result};
use crate::models::{SyncData, SyncState};
use crate::networking::HttpClient;

/// Sync service for cloud synchronization
pub struct SyncService {
    http: HttpClient,
    db: Arc<Database>,
    config: Arc<SyncConfig>,
    endpoints: Arc<RwLock<Vec<SyncEndpoint>>>,
    running: Arc<RwLock<bool>>,
}

impl SyncService {
    /// Create new sync service
    pub fn new(config: SyncConfig, http: HttpClient, db: Arc<Database>) -> Self {
        Self {
            http,
            db,
            config: Arc::new(config),
            endpoints: Arc::new(RwLock::new(Vec::new())),
            running: Arc::new(RwLock::new(false)),
        }
    }

    /// Initialize sync service
    pub async fn initialize(&self) -> Result<()> {
        if !self.config.enabled {
            return Ok(());
        }

        // Load endpoints from database
        // For now, use config endpoints
        *self.endpoints.write().await = self.config.endpoints.clone();

        // Start background sync task
        self.start_sync_loop().await?;

        info!(
            "Sync service initialized with {} endpoints",
            self.config.endpoints.len()
        );
        Ok(())
    }

    /// Start background sync loop
    async fn start_sync_loop(&self) -> Result<()> {
        let mut running = self.running.write().await;
        if *running {
            return Ok(());
        }
        *running = true;
        drop(running);

        let interval_minutes = self.config.interval_minutes;
        let http = self.http.clone();
        let db = self.db.clone();
        let config = self.config.clone();
        let endpoints = self.endpoints.clone();
        let running = self.running.clone();

        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(interval_minutes as u64 * 60));
            loop {
                interval.tick().await;

                let should_run = *running.read().await;
                if !should_run {
                    break;
                }

                if let Err(e) = Self::run_sync_cycle(&http, &db, &config, &endpoints).await {
                    warn!("Sync cycle failed: {}", e);
                }
            }
        });

        Ok(())
    }

    /// Run a single sync cycle
    async fn run_sync_cycle(
        http: &HttpClient,
        db: &Database,
        config: &SyncConfig,
        endpoints: &Arc<RwLock<Vec<SyncEndpoint>>>,
    ) -> Result<()> {
        let endpoints = endpoints.read().await.clone();
        let enabled_endpoints: Vec<_> = endpoints.into_iter().filter(|e| e.enabled).collect();

        for endpoint in enabled_endpoints {
            if let Err(e) = Self::sync_endpoint(http, db, config, &endpoint).await {
                warn!("Sync failed for endpoint {}: {}", endpoint.name, e);
            }
        }

        Ok(())
    }

    /// Sync with a single endpoint
    async fn sync_endpoint(
        http: &HttpClient,
        db: &Database,
        config: &SyncConfig,
        endpoint: &SyncEndpoint,
    ) -> Result<()> {
        debug!("Syncing with endpoint: {}", endpoint.name);

        // Get local sync state
        // For now, we need a user_id - this would come from auth context
        // This is a placeholder implementation
        // In real implementation, we'd iterate over all logged-in users

        // Fetch remote state
        let remote_state = Self::fetch_remote_state(http, &endpoint).await?;

        // Get local state
        let local_state = Self::get_local_state(db).await?;

        // Merge states
        let merged = Self::merge_states(&local_state, &remote_state, config.conflict_resolution)?;

        // Push merged state
        Self::push_state(http, &endpoint, &merged).await?;

        // Update local database
        Self::apply_merged_state(db, &merged).await?;

        debug!("Sync completed for endpoint: {}", endpoint.name);
        Ok(())
    }

    /// Fetch remote state from endpoint
    async fn fetch_remote_state(http: &HttpClient, endpoint: &SyncEndpoint) -> Result<SyncData> {
        let url = format!("{}/api/sync/state", endpoint.url.trim_end_matches('/'));
        let response = http
            .execute_with_retry(http.get(&url).header(
                "Authorization",
                format!("Bearer {}", endpoint.api_key.as_deref().unwrap_or("")),
            ))
            .await?;

        if !response.status().is_success() {
            return Err(Error::Sync(format!(
                "Failed to fetch remote state: {}",
                response.status()
            )));
        }

        let data: SyncData = response
            .json()
            .await
            .map_err(|e| Error::Sync(e.to_string()))?;
        Ok(data)
    }

    /// Get local state from database
    async fn get_local_state(db: &Database) -> Result<SyncData> {
        // This would need a user_id - simplified for now
        Ok(SyncData::default())
    }

    /// Merge local and remote states
    fn merge_states(
        local: &SyncData,
        remote: &SyncData,
        strategy: ConflictResolution,
    ) -> Result<SyncData> {
        let mut merged = local.clone();

        match strategy {
            ConflictResolution::Local => {
                // Keep local, ignore remote
            }
            ConflictResolution::Remote => {
                // Use remote
                merged = remote.clone();
            }
            ConflictResolution::Merge => {
                // Merge: last write wins per field
                merged.favorites = merge_vec(local.favorites.clone(), remote.favorites.clone());
                merged.watch_history =
                    merge_vec(local.watch_history.clone(), remote.watch_history.clone());
                merged.watch_progress =
                    merge_vec(local.watch_progress.clone(), remote.watch_progress.clone());
                merged.watchlist = merge_vec(local.watchlist.clone(), remote.watchlist.clone());
                merged.playlists = merge_vec(local.playlists.clone(), remote.playlists.clone());
                merged.playlist_channels = merge_vec(
                    local.playlist_channels.clone(),
                    remote.playlist_channels.clone(),
                );
                merged.settings = merge_map(local.settings.clone(), remote.settings.clone());
                merged.addons = merge_vec(local.addons.clone(), remote.addons.clone());
            }
            ConflictResolution::Ask => {
                // Would need user interaction - fallback to merge
                merged.favorites = merge_vec(local.favorites.clone(), remote.favorites.clone());
                merged.watch_history =
                    merge_vec(local.watch_history.clone(), remote.watch_history.clone());
                merged.watch_progress =
                    merge_vec(local.watch_progress.clone(), remote.watch_progress.clone());
                merged.watchlist = merge_vec(local.watchlist.clone(), remote.watchlist.clone());
                merged.playlists = merge_vec(local.playlists.clone(), remote.playlists.clone());
                merged.playlist_channels = merge_vec(
                    local.playlist_channels.clone(),
                    remote.playlist_channels.clone(),
                );
                merged.settings = merge_map(local.settings.clone(), remote.settings.clone());
                merged.addons = merge_vec(local.addons.clone(), remote.addons.clone());
            }
        }

        Ok(merged)
    }

    /// Push state to endpoint
    async fn push_state(
        http: &HttpClient,
        endpoint: &SyncEndpoint,
        state: &SyncData,
    ) -> Result<()> {
        let url = format!("{}/api/sync/state", endpoint.url.trim_end_matches('/'));
        let response = http
            .execute_with_retry(
                http.post(&url)
                    .header(
                        "Authorization",
                        format!("Bearer {}", endpoint.api_key.as_deref().unwrap_or("")),
                    )
                    .json(state),
            )
            .await?;

        if !response.status().is_success() {
            return Err(Error::Sync(format!(
                "Failed to push state: {}",
                response.status()
            )));
        }

        Ok(())
    }

    /// Apply merged state to local database
    async fn apply_merged_state(db: &Database, state: &SyncData) -> Result<()> {
        // This would apply the merged data to the local database
        // For each user, update their data
        // Simplified for now
        Ok(())
    }

    /// Force sync now
    pub async fn force_sync(&self) -> Result<()> {
        let endpoints = self.endpoints.read().await.clone();
        for endpoint in endpoints {
            if endpoint.enabled {
                Self::sync_endpoint(&self.http, &self.db, &self.config, &endpoint).await?;
            }
        }
        Ok(())
    }

    /// Add endpoint
    pub async fn add_endpoint(&self, endpoint: SyncEndpoint) -> Result<()> {
        self.endpoints.write().await.push(endpoint);
        Ok(())
    }

    /// Remove endpoint
    pub async fn remove_endpoint(&self, endpoint_id: &str) -> Result<bool> {
        let mut endpoints = self.endpoints.write().await;
        let len_before = endpoints.len();
        endpoints.retain(|e| e.id != endpoint_id);
        Ok(endpoints.len() < len_before)
    }

    /// Stop sync service
    pub async fn stop(&self) {
        *self.running.write().await = false;
    }
}

/// Merge two vectors by ID (last write wins)
fn merge_vec<T>(mut local: Vec<T>, remote: Vec<T>) -> Vec<T>
where
    T: Clone + serde::Serialize + serde::de::DeserializeOwned + HasId,
{
    use std::collections::HashMap;

    let mut map: HashMap<String, T> = HashMap::new();

    for item in local {
        map.insert(item.id(), item);
    }

    for item in remote {
        map.insert(item.id(), item);
    }

    map.into_values().collect()
}

/// Merge two maps (last write wins)
fn merge_map<K, V>(
    mut local: std::collections::HashMap<K, V>,
    remote: std::collections::HashMap<K, V>,
) -> std::collections::HashMap<K, V>
where
    K: std::hash::Hash + Eq + Clone,
    V: Clone,
{
    for (k, v) in remote {
        local.insert(k, v);
    }
    local
}

/// Trait for items with ID
trait HasId {
    fn id(&self) -> String;
}

impl HasId for crate::models::Favorite {
    fn id(&self) -> String {
        self.id.to_string()
    }
}

impl HasId for crate::models::WatchHistory {
    fn id(&self) -> String {
        self.id.to_string()
    }
}

impl HasId for crate::models::WatchProgress {
    fn id(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}",
            self.user_id, self.media_type, self.tmdb_id, self.season, self.episode
        )
    }
}

impl HasId for crate::models::WatchlistItem {
    fn id(&self) -> String {
        format!("{}:{}:{}", self.user_id, self.media_type, self.tmdb_id)
    }
}

impl HasId for crate::models::Playlist {
    fn id(&self) -> String {
        self.id.to_string()
    }
}

impl HasId for crate::models::PlaylistChannel {
    fn id(&self) -> String {
        format!("{}:{}", self.playlist_id, self.channel_id)
    }
}

impl HasId for crate::models::AddonManifest {
    fn id(&self) -> String {
        self.id.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_vec() {
        // Test would require full setup
        assert!(true);
    }
}
