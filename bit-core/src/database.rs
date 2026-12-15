//! Database layer for BIT Live
//!
//! Provides encrypted SQLite database with sqlx, migrations, and type-safe queries.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::{Pool, Row, Sqlite, Transaction};
use tracing::{debug, info, warn};

use crate::config::{Config, DatabaseConfig};
use crate::crypto::CryptoService;
use crate::error::{Error, Result};
use crate::models::*;
use hex;
use serde::{Deserialize, Serialize};

/// Database connection pool wrapper
#[derive(Clone)]
pub struct Database {
    pool: Pool<Sqlite>,
    config: Arc<DatabaseConfig>,
    crypto: Arc<CryptoService>,
}

impl Database {
    /// Create new database connection and run migrations
    pub async fn new(config: &Config, crypto: Arc<CryptoService>) -> Result<Self> {
        let db_config = &config.database;
        let db_path = config.database_path();

        // Ensure parent directory exists
        if let Some(parent) = db_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .context("Failed to create database directory")?;
        }

        // Build connection options
        let mut options = SqliteConnectOptions::new()
            .filename(&db_path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .busy_timeout(Duration::from_millis(db_config.busy_timeout_ms))
            .foreign_keys(db_config.foreign_keys)
            .pragma("auto_vacuum", &db_config.auto_vacuum);

        // Configure encryption if enabled (using SQLCipher-compatible pragma)
        if db_config.encrypt {
            if let Some(master_key) = crypto.master_key() {
                let key_hex = hex::encode(master_key.expose_secret());
                options = options.pragma("key", format!("x'{}'", key_hex));
                options = options.pragma("cipher_page_size", "4096");
                options = options.pragma("kdf_iter", db_config.kdf_iterations.to_string());
                options = options.pragma("cipher_hmac_algorithm", "HMAC_SHA512");
                options = options.pragma("cipher_kdf_algorithm", "PBKDF2_HMAC_SHA512");
            } else {
                warn!("Database encryption enabled but no master key set");
            }
        }

        // Create pool
        let pool = SqlitePoolOptions::new()
            .max_connections(db_config.pool_size)
            .min_connections(1)
            .acquire_timeout(Duration::from_secs(30))
            .idle_timeout(Duration::from_secs(600))
            .max_lifetime(Duration::from_secs(1800))
            .connect_with(options)
            .await
            .context("Failed to connect to database")?;

        info!("Database connected: {}", db_path.display());

        let db = Self {
            pool,
            config: Arc::new(db_config.clone()),
            crypto,
        };

        // Run migrations
        db.migrate().await?;

        // Initialize default data
        db.init_defaults().await?;

        Ok(db)
    }

    /// Get the connection pool
    pub fn pool(&self) -> &Pool<Sqlite> {
        &self.pool
    }

    /// Run database migrations
    async fn migrate(&self) -> Result<()> {
        info!("Running database migrations...");

        // Migration 1: Initial schema
        self.run_migration(1, include_str!("../migrations/001_initial_schema.sql"))
            .await?;

        // Migration 2: Add encryption support
        self.run_migration(2, include_str!("../migrations/002_encryption.sql"))
            .await?;

        // Migration 3: Add sync tables
        self.run_migration(3, include_str!("../migrations/003_sync.sql"))
            .await?;

        // Migration 4: Add addon tables
        self.run_migration(4, include_str!("../migrations/004_addons.sql"))
            .await?;

        // Migration 5: Add discord/settings tables
        self.run_migration(5, include_str!("../migrations/005_discord_settings.sql"))
            .await?;

        info!("Database migrations complete");
        Ok(())
    }

    /// Run a single migration
    async fn run_migration(&self, version: i64, sql: &str) -> Result<()> {
        // Check if migration already applied
        let applied: Option<i64> =
            sqlx::query_scalar("SELECT version FROM schema_migrations WHERE version = ?")
                .bind(version)
                .fetch_optional(&self.pool)
                .await?;

        if applied.is_some() {
            debug!("Migration {} already applied", version);
            return Ok(());
        }

        // Execute migration
        let mut tx = self.pool.begin().await?;
        for statement in sql.split(';') {
            let stmt = statement.trim();
            if !stmt.is_empty() && !stmt.starts_with("--") {
                sqlx::query(stmt).execute(&mut *tx).await.with_context(|| {
                    format!("Failed to execute migration {}: {}", version, stmt)
                })?;
            }
        }

        // Record migration
        sqlx::query(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?, datetime('now'))",
        )
        .bind(version)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        info!("Applied migration {}", version);
        Ok(())
    }

    /// Initialize default data
    async fn init_defaults(&self) -> Result<()> {
        // Check if we need to seed default addons
        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM addon_manifests WHERE is_default = 1")
                .fetch_one(&self.pool)
                .await?;

        if count == 0 {
            info!("Seeding default addon manifests...");
            let default_manifests = vec![(
                "Torrentio",
                "https://torrentio.stremio.ru/manifest.json",
                true,
            )];

            for (name, url, is_default) in default_manifests {
                sqlx::query(
                    "INSERT INTO addon_manifests (name, url, is_default, enabled, added_at) VALUES (?, ?, ?, 1, datetime('now'))"
                )
                .bind(name)
                .bind(url)
                .bind(is_default)
                .execute(&self.pool)
                .await?;
            }
        }

        Ok(())
    }

    // ========================================================================
    // User Management
    // ========================================================================

    /// Create new user
    pub async fn create_user(&self, email: &str, password_hash: &str) -> Result<User> {
        let id = uuid::Uuid::now_v7();
        let now = chrono::Utc::now();

        sqlx::query(
            r#"
            INSERT INTO users (id, email, password_hash, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?)
            "#,
        )
        .bind(id)
        .bind(email)
        .bind(password_hash)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await?;

        self.get_user_by_id(id).await
    }

    /// Get user by ID
    pub async fn get_user_by_id(&self, id: uuid::Uuid) -> Result<User> {
        let row = sqlx::query(
            r#"
            SELECT id, email, password_hash, stream_source_url, stream_addons, realdebrid_key,
                   created_at, updated_at, last_login_at
            FROM users WHERE id = ?
            "#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(User {
            id: row.get("id"),
            email: row.get("email"),
            password_hash: row.get("password_hash"),
            stream_source_url: row.get("stream_source_url"),
            stream_addons: row.get("stream_addons"),
            realdebrid_key: row.get("realdebrid_key"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            last_login_at: row.get("last_login_at"),
        })
    }

    /// Get user by email
    pub async fn get_user_by_email(&self, email: &str) -> Result<Option<User>> {
        let row = sqlx::query(
            r#"
            SELECT id, email, password_hash, stream_source_url, stream_addons, realdebrid_key,
                   created_at, updated_at, last_login_at
            FROM users WHERE email = ?
            "#,
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| User {
            id: r.get("id"),
            email: r.get("email"),
            password_hash: r.get("password_hash"),
            stream_source_url: r.get("stream_source_url"),
            stream_addons: r.get("stream_addons"),
            realdebrid_key: r.get("realdebrid_key"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
            last_login_at: r.get("last_login_at"),
        }))
    }

    /// Update user
    pub async fn update_user(&self, user: &User) -> Result<()> {
        let now = chrono::Utc::now();
        sqlx::query(
            r#"
            UPDATE users SET
                email = ?,
                password_hash = ?,
                stream_source_url = ?,
                stream_addons = ?,
                realdebrid_key = ?,
                updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(&user.email)
        .bind(&user.password_hash)
        .bind(&user.stream_source_url)
        .bind(&user.stream_addons)
        .bind(&user.realdebrid_key)
        .bind(now)
        .bind(user.id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Update last login
    pub async fn update_last_login(&self, user_id: uuid::Uuid) -> Result<()> {
        sqlx::query("UPDATE users SET last_login_at = datetime('now') WHERE id = ?")
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Delete user
    pub async fn delete_user(&self, user_id: uuid::Uuid) -> Result<()> {
        sqlx::query("DELETE FROM users WHERE id = ?")
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // ========================================================================
    // Favorites
    // ========================================================================

    /// Add favorite
    pub async fn add_favorite(&self, user_id: uuid::Uuid, channel_id: i64) -> Result<Favorite> {
        let id = uuid::Uuid::now_v7();
        let now = chrono::Utc::now();

        sqlx::query(
            "INSERT INTO favorites (id, user_id, channel_id, created_at) VALUES (?, ?, ?, ?)",
        )
        .bind(id)
        .bind(user_id)
        .bind(channel_id)
        .bind(now)
        .execute(&self.pool)
        .await?;

        self.get_favorite(id).await
    }

    /// Remove favorite
    pub async fn remove_favorite(&self, user_id: uuid::Uuid, channel_id: i64) -> Result<bool> {
        let result = sqlx::query("DELETE FROM favorites WHERE user_id = ? AND channel_id = ?")
            .bind(user_id)
            .bind(channel_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    /// Get favorite
    pub async fn get_favorite(&self, id: uuid::Uuid) -> Result<Favorite> {
        let row =
            sqlx::query("SELECT id, user_id, channel_id, created_at FROM favorites WHERE id = ?")
                .bind(id)
                .fetch_one(&self.pool)
                .await?;
        Ok(Favorite {
            id: row.get("id"),
            user_id: row.get("user_id"),
            channel_id: row.get("channel_id"),
            created_at: row.get("created_at"),
        })
    }

    /// Get user favorites
    pub async fn get_user_favorites(&self, user_id: uuid::Uuid) -> Result<Vec<Favorite>> {
        let rows = sqlx::query("SELECT id, user_id, channel_id, created_at FROM favorites WHERE user_id = ? ORDER BY created_at DESC")
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| Favorite {
                id: r.get("id"),
                user_id: r.get("user_id"),
                channel_id: r.get("channel_id"),
                created_at: r.get("created_at"),
            })
            .collect())
    }

    /// Check if favorite exists
    pub async fn is_favorite(&self, user_id: uuid::Uuid, channel_id: i64) -> Result<bool> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM favorites WHERE user_id = ? AND channel_id = ?",
        )
        .bind(user_id)
        .bind(channel_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(count > 0)
    }

    // ========================================================================
    // Watch History
    // ========================================================================

    /// Add watch history entry
    pub async fn add_watch_history(
        &self,
        user_id: uuid::Uuid,
        channel_id: i64,
    ) -> Result<WatchHistory> {
        let id = uuid::Uuid::now_v7();
        let now = chrono::Utc::now();

        sqlx::query(
            "INSERT INTO watch_history (id, user_id, channel_id, watched_at) VALUES (?, ?, ?, ?)",
        )
        .bind(id)
        .bind(user_id)
        .bind(channel_id)
        .bind(now)
        .execute(&self.pool)
        .await?;

        self.get_watch_history_entry(id).await
    }

    /// Get watch history entry
    pub async fn get_watch_history_entry(&self, id: uuid::Uuid) -> Result<WatchHistory> {
        let row = sqlx::query(
            "SELECT id, user_id, channel_id, watched_at FROM watch_history WHERE id = ?",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;
        Ok(WatchHistory {
            id: row.get("id"),
            user_id: row.get("user_id"),
            channel_id: row.get("channel_id"),
            watched_at: row.get("watched_at"),
        })
    }

    /// Get user watch history
    pub async fn get_user_watch_history(
        &self,
        user_id: uuid::Uuid,
        limit: Option<i64>,
    ) -> Result<Vec<WatchHistory>> {
        let limit = limit.unwrap_or(100);
        let rows = sqlx::query(
            "SELECT id, user_id, channel_id, watched_at FROM watch_history WHERE user_id = ? ORDER BY watched_at DESC LIMIT ?"
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|r| WatchHistory {
                id: r.get("id"),
                user_id: r.get("user_id"),
                channel_id: r.get("channel_id"),
                watched_at: r.get("watched_at"),
            })
            .collect())
    }

    /// Clear watch history
    pub async fn clear_watch_history(&self, user_id: uuid::Uuid) -> Result<u64> {
        let result = sqlx::query("DELETE FROM watch_history WHERE user_id = ?")
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }

    // ========================================================================
    // Watch Progress (Movies/Series)
    // ========================================================================

    /// Save watch progress
    pub async fn save_watch_progress(&self, progress: &WatchProgress) -> Result<WatchProgress> {
        let now = chrono::Utc::now();

        sqlx::query(
            r#"
            INSERT INTO watch_progress (user_id, media_type, tmdb_id, title, poster, season, episode, episode_title, current_time, duration, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(user_id, media_type, tmdb_id, season, episode) DO UPDATE SET
                title = excluded.title,
                poster = excluded.poster,
                episode_title = excluded.episode_title,
                current_time = excluded.current_time,
                duration = excluded.duration,
                updated_at = excluded.updated_at
            "#
        )
        .bind(progress.user_id)
        .bind(&progress.media_type)
        .bind(progress.tmdb_id)
        .bind(&progress.title)
        .bind(&progress.poster)
        .bind(progress.season)
        .bind(progress.episode)
        .bind(&progress.episode_title)
        .bind(progress.current_time)
        .bind(progress.duration)
        .bind(now)
        .execute(&self.pool)
        .await?;

        self.get_watch_progress(
            progress.user_id,
            &progress.media_type,
            progress.tmdb_id,
            progress.season,
            progress.episode,
        )
        .await
    }

    /// Get watch progress
    pub async fn get_watch_progress(
        &self,
        user_id: uuid::Uuid,
        media_type: &str,
        tmdb_id: i32,
        season: i32,
        episode: i32,
    ) -> Result<WatchProgress> {
        let row = sqlx::query(
            r#"
            SELECT user_id, media_type, tmdb_id, title, poster, season, episode, episode_title, current_time, duration, updated_at
            FROM watch_progress
            WHERE user_id = ? AND media_type = ? AND tmdb_id = ? AND season = ? AND episode = ?
            "#
        )
        .bind(user_id)
        .bind(media_type)
        .bind(tmdb_id)
        .bind(season)
        .bind(episode)
        .fetch_one(&self.pool)
        .await?;

        Ok(WatchProgress {
            user_id: row.get("user_id"),
            media_type: row.get("media_type"),
            tmdb_id: row.get("tmdb_id"),
            title: row.get("title"),
            poster: row.get("poster"),
            season: row.get("season"),
            episode: row.get("episode"),
            episode_title: row.get("episode_title"),
            current_time: row.get("current_time"),
            duration: row.get("duration"),
            updated_at: row.get("updated_at"),
        })
    }

    /// Get all watch progress for user
    pub async fn get_user_watch_progress(&self, user_id: uuid::Uuid) -> Result<Vec<WatchProgress>> {
        let rows = sqlx::query(
            r#"
            SELECT user_id, media_type, tmdb_id, title, poster, season, episode, episode_title, current_time, duration, updated_at
            FROM watch_progress WHERE user_id = ? ORDER BY updated_at DESC
            "#
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|r| WatchProgress {
                user_id: r.get("user_id"),
                media_type: r.get("media_type"),
                tmdb_id: r.get("tmdb_id"),
                title: r.get("title"),
                poster: r.get("poster"),
                season: r.get("season"),
                episode: r.get("episode"),
                episode_title: r.get("episode_title"),
                current_time: r.get("current_time"),
                duration: r.get("duration"),
                updated_at: r.get("updated_at"),
            })
            .collect())
    }

    /// Delete watch progress
    pub async fn delete_watch_progress(
        &self,
        user_id: uuid::Uuid,
        media_type: &str,
        tmdb_id: i32,
        season: i32,
        episode: i32,
    ) -> Result<bool> {
        let result = sqlx::query(
            "DELETE FROM watch_progress WHERE user_id = ? AND media_type = ? AND tmdb_id = ? AND season = ? AND episode = ?"
        )
        .bind(user_id)
        .bind(media_type)
        .bind(tmdb_id)
        .bind(season)
        .bind(episode)
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    // ========================================================================
    // Watchlist
    // ========================================================================

    /// Add to watchlist
    pub async fn add_to_watchlist(&self, item: &WatchlistItem) -> Result<WatchlistItem> {
        let id = uuid::Uuid::now_v7();
        let now = chrono::Utc::now();

        sqlx::query(
            r#"
            INSERT INTO watchlist (id, user_id, media_type, tmdb_id, title, poster, rating, created_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(id)
        .bind(item.user_id)
        .bind(&item.media_type)
        .bind(item.tmdb_id)
        .bind(&item.title)
        .bind(&item.poster)
        .bind(item.rating)
        .bind(now)
        .execute(&self.pool)
        .await?;

        self.get_watchlist_item(id).await
    }

    /// Get watchlist item
    pub async fn get_watchlist_item(&self, id: uuid::Uuid) -> Result<WatchlistItem> {
        let row = sqlx::query(
            "SELECT id, user_id, media_type, tmdb_id, title, poster, rating, created_at FROM watchlist WHERE id = ?"
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;
        Ok(WatchlistItem {
            id: row.get("id"),
            user_id: row.get("user_id"),
            media_type: row.get("media_type"),
            tmdb_id: row.get("tmdb_id"),
            title: row.get("title"),
            poster: row.get("poster"),
            rating: row.get("rating"),
            created_at: row.get("created_at"),
        })
    }

    /// Get user watchlist
    pub async fn get_user_watchlist(
        &self,
        user_id: uuid::Uuid,
        media_type: Option<&str>,
    ) -> Result<Vec<WatchlistItem>> {
        let rows = if let Some(mt) = media_type {
            sqlx::query(
                "SELECT id, user_id, media_type, tmdb_id, title, poster, rating, created_at FROM watchlist WHERE user_id = ? AND media_type = ? ORDER BY created_at DESC"
            )
            .bind(user_id)
            .bind(mt)
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query(
                "SELECT id, user_id, media_type, tmdb_id, title, poster, rating, created_at FROM watchlist WHERE user_id = ? ORDER BY created_at DESC"
            )
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?
        };
        Ok(rows
            .into_iter()
            .map(|r| WatchlistItem {
                id: r.get("id"),
                user_id: r.get("user_id"),
                media_type: r.get("media_type"),
                tmdb_id: r.get("tmdb_id"),
                title: r.get("title"),
                poster: r.get("poster"),
                rating: r.get("rating"),
                created_at: r.get("created_at"),
            })
            .collect())
    }

    /// Remove from watchlist
    pub async fn remove_from_watchlist(
        &self,
        user_id: uuid::Uuid,
        media_type: &str,
        tmdb_id: i32,
    ) -> Result<bool> {
        let result = sqlx::query(
            "DELETE FROM watchlist WHERE user_id = ? AND media_type = ? AND tmdb_id = ?",
        )
        .bind(user_id)
        .bind(media_type)
        .bind(tmdb_id)
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    /// Check if in watchlist
    pub async fn is_in_watchlist(
        &self,
        user_id: uuid::Uuid,
        media_type: &str,
        tmdb_id: i32,
    ) -> Result<bool> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM watchlist WHERE user_id = ? AND media_type = ? AND tmdb_id = ?",
        )
        .bind(user_id)
        .bind(media_type)
        .bind(tmdb_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(count > 0)
    }

    // ========================================================================
    // Playlists
    // ========================================================================

    /// Create playlist
    pub async fn create_playlist(&self, user_id: uuid::Uuid, name: &str) -> Result<Playlist> {
        let id = uuid::Uuid::now_v7();
        let now = chrono::Utc::now();

        sqlx::query(
            "INSERT INTO playlists (id, user_id, name, created_at, updated_at) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(id)
        .bind(user_id)
        .bind(name)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await?;

        self.get_playlist(id).await
    }

    /// Get playlist
    pub async fn get_playlist(&self, id: uuid::Uuid) -> Result<Playlist> {
        let row = sqlx::query(
            "SELECT id, user_id, name, created_at, updated_at FROM playlists WHERE id = ?",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;
        Ok(Playlist {
            id: row.get("id"),
            user_id: row.get("user_id"),
            name: row.get("name"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    /// Get user playlists
    pub async fn get_user_playlists(&self, user_id: uuid::Uuid) -> Result<Vec<Playlist>> {
        let rows = sqlx::query("SELECT id, user_id, name, created_at, updated_at FROM playlists WHERE user_id = ? ORDER BY created_at DESC")
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| Playlist {
                id: r.get("id"),
                user_id: r.get("user_id"),
                name: r.get("name"),
                created_at: r.get("created_at"),
                updated_at: r.get("updated_at"),
            })
            .collect())
    }

    /// Update playlist
    pub async fn update_playlist(&self, playlist: &Playlist) -> Result<()> {
        let now = chrono::Utc::now();
        sqlx::query("UPDATE playlists SET name = ?, updated_at = ? WHERE id = ?")
            .bind(&playlist.name)
            .bind(now)
            .bind(playlist.id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Delete playlist
    pub async fn delete_playlist(&self, id: uuid::Uuid) -> Result<bool> {
        let result = sqlx::query("DELETE FROM playlists WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    /// Add channel to playlist
    pub async fn add_to_playlist(
        &self,
        playlist_id: uuid::Uuid,
        channel_id: i64,
        position: i32,
    ) -> Result<PlaylistChannel> {
        let id = uuid::Uuid::now_v7();
        let now = chrono::Utc::now();

        sqlx::query(
            "INSERT INTO playlist_channels (id, playlist_id, channel_id, position, added_at) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(id)
        .bind(playlist_id)
        .bind(channel_id)
        .bind(position)
        .bind(now)
        .execute(&self.pool)
        .await?;

        self.get_playlist_channel(id).await
    }

    /// Get playlist channels
    pub async fn get_playlist_channels(
        &self,
        playlist_id: uuid::Uuid,
    ) -> Result<Vec<PlaylistChannel>> {
        let rows = sqlx::query(
            "SELECT id, playlist_id, channel_id, position, added_at FROM playlist_channels WHERE playlist_id = ? ORDER BY position"
        )
        .bind(playlist_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|r| PlaylistChannel {
                id: r.get("id"),
                playlist_id: r.get("playlist_id"),
                channel_id: r.get("channel_id"),
                position: r.get("position"),
                added_at: r.get("added_at"),
            })
            .collect())
    }

    /// Get playlist channel
    pub async fn get_playlist_channel(&self, id: uuid::Uuid) -> Result<PlaylistChannel> {
        let row = sqlx::query("SELECT id, playlist_id, channel_id, position, added_at FROM playlist_channels WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;
        Ok(PlaylistChannel {
            id: row.get("id"),
            playlist_id: row.get("playlist_id"),
            channel_id: row.get("channel_id"),
            position: row.get("position"),
            added_at: row.get("added_at"),
        })
    }

    /// Remove from playlist
    pub async fn remove_from_playlist(
        &self,
        playlist_id: uuid::Uuid,
        channel_id: i64,
    ) -> Result<bool> {
        let result =
            sqlx::query("DELETE FROM playlist_channels WHERE playlist_id = ? AND channel_id = ?")
                .bind(playlist_id)
                .bind(channel_id)
                .execute(&self.pool)
                .await?;
        Ok(result.rows_affected() > 0)
    }

    // ========================================================================
    // Channels
    // ========================================================================

    /// Save channel
    pub async fn save_channel(&self, channel: &Channel) -> Result<Channel> {
        let now = chrono::Utc::now();

        sqlx::query(
            r#"
            INSERT INTO channels (id, name, stream_url, cover_image, category, tvg_id, group_title, language, country, is_nsfw, quality, codec, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                stream_url = excluded.stream_url,
                cover_image = excluded.cover_image,
                category = excluded.category,
                tvg_id = excluded.tvg_id,
                group_title = excluded.group_title,
                language = excluded.language,
                country = excluded.country,
                is_nsfw = excluded.is_nsfw,
                quality = excluded.quality,
                codec = excluded.codec,
                updated_at = excluded.updated_at
            "#
        )
        .bind(channel.id)
        .bind(&channel.name)
        .bind(&channel.stream_url)
        .bind(&channel.cover_image)
        .bind(&channel.category)
        .bind(&channel.tvg_id)
        .bind(&channel.group_title)
        .bind(&channel.language)
        .bind(&channel.country)
        .bind(channel.is_nsfw)
        .bind(&channel.quality)
        .bind(&channel.codec)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await?;

        self.get_channel(channel.id).await
    }

    /// Get channel by ID
    pub async fn get_channel(&self, id: i64) -> Result<Channel> {
        let row = sqlx::query(
            "SELECT id, name, stream_url, cover_image, category, tvg_id, group_title, language, country, is_nsfw, quality, codec, created_at, updated_at FROM channels WHERE id = ?"
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;
        Ok(Channel {
            id: row.get("id"),
            name: row.get("name"),
            stream_url: row.get("stream_url"),
            cover_image: row.get("cover_image"),
            category: row.get("category"),
            tvg_id: row.get("tvg_id"),
            group_title: row.get("group_title"),
            language: row.get("language"),
            country: row.get("country"),
            is_nsfw: row.get("is_nsfw"),
            quality: row.get("quality"),
            codec: row.get("codec"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    /// Get channels with filters
    pub async fn get_channels(
        &self,
        category: Option<&str>,
        search: Option<&str>,
        language: Option<&str>,
        country: Option<&str>,
        nsfw: Option<bool>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Channel>> {
        let mut query = String::from(
            "SELECT id, name, stream_url, cover_image, category, tvg_id, group_title, language, country, is_nsfw, quality, codec, created_at, updated_at FROM channels WHERE 1=1",
        );
        let mut params: Vec<Box<dyn sqlx::Encode<'_, Sqlite> + Send + Sync>> = Vec::new();

        if let Some(cat) = category {
            query.push_str(" AND category = ?");
            params.push(Box::new(cat.to_string()));
        }
        if let Some(s) = search {
            query.push_str(" AND (name LIKE ? OR tvg_id LIKE ?)");
            let like = format!("%{}%", s);
            params.push(Box::new(like.clone()));
            params.push(Box::new(like));
        }
        if let Some(lang) = language {
            query.push_str(" AND language = ?");
            params.push(Box::new(lang.to_string()));
        }
        if let Some(ctry) = country {
            query.push_str(" AND country = ?");
            params.push(Box::new(ctry.to_string()));
        }
        if let Some(nsfw_val) = nsfw {
            query.push_str(" AND is_nsfw = ?");
            params.push(Box::new(nsfw_val));
        }

        query.push_str(" ORDER BY name LIMIT ? OFFSET ?");
        params.push(Box::new(limit));
        params.push(Box::new(offset));

        let mut q = sqlx::query(&query);
        for param in params {
            q = q.bind(param);
        }

        let rows = q.fetch_all(&self.pool).await?;
        Ok(rows
            .into_iter()
            .map(|r| Channel {
                id: r.get("id"),
                name: r.get("name"),
                stream_url: r.get("stream_url"),
                cover_image: r.get("cover_image"),
                category: r.get("category"),
                tvg_id: r.get("tvg_id"),
                group_title: r.get("group_title"),
                language: r.get("language"),
                country: r.get("country"),
                is_nsfw: r.get("is_nsfw"),
                quality: r.get("quality"),
                codec: r.get("codec"),
                created_at: r.get("created_at"),
                updated_at: r.get("updated_at"),
            })
            .collect())
    }

    /// Get categories
    pub async fn get_categories(&self) -> Result<Vec<String>> {
        let rows = sqlx::query_scalar("SELECT DISTINCT category FROM channels ORDER BY category")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows)
    }

    /// Get languages
    pub async fn get_languages(&self) -> Result<Vec<String>> {
        let rows = sqlx::query_scalar(
            "SELECT DISTINCT language FROM channels WHERE language IS NOT NULL ORDER BY language",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    /// Get countries
    pub async fn get_countries(&self) -> Result<Vec<String>> {
        let rows = sqlx::query_scalar(
            "SELECT DISTINCT country FROM channels WHERE country IS NOT NULL ORDER BY country",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    /// Bulk insert channels (for initial import)
    pub async fn bulk_insert_channels(&self, channels: &[Channel]) -> Result<u64> {
        let mut tx = self.pool.begin().await?;
        let mut count = 0u64;

        for channel in channels {
            sqlx::query(
                r#"
                INSERT INTO channels (id, name, stream_url, cover_image, category, tvg_id, group_title, language, country, is_nsfw, quality, codec, created_at, updated_at)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now'), datetime('now'))
                ON CONFLICT(id) DO UPDATE SET
                    name = excluded.name,
                    stream_url = excluded.stream_url,
                    cover_image = excluded.cover_image,
                    category = excluded.category,
                    tvg_id = excluded.tvg_id,
                    group_title = excluded.group_title,
                    language = excluded.language,
                    country = excluded.country,
                    is_nsfw = excluded.is_nsfw,
                    quality = excluded.quality,
                    codec = excluded.codec,
                    updated_at = datetime('now')
                "#
            )
            .bind(channel.id)
            .bind(&channel.name)
            .bind(&channel.stream_url)
            .bind(&channel.cover_image)
            .bind(&channel.category)
            .bind(&channel.tvg_id)
            .bind(&channel.group_title)
            .bind(&channel.language)
            .bind(&channel.country)
            .bind(channel.is_nsfw)
            .bind(&channel.quality)
            .bind(&channel.codec)
            .execute(&mut *tx)
            .await?;
            count += 1;
        }

        tx.commit().await?;
        Ok(count)
    }

    // ========================================================================
    // Addon Manifests
    // ========================================================================

    /// Add addon manifest
    pub async fn add_addon_manifest(&self, manifest: &AddonManifest) -> Result<AddonManifest> {
        let now = chrono::Utc::now();

        sqlx::query(
            r#"
            INSERT INTO addon_manifests (id, name, url, manifest_json, is_default, enabled, added_at, updated_at, last_fetched_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(manifest.id)
        .bind(&manifest.name)
        .bind(&manifest.url)
        .bind(&manifest.manifest_json)
        .bind(manifest.is_default)
        .bind(manifest.enabled)
        .bind(now)
        .bind(now)
        .bind(manifest.last_fetched_at)
        .execute(&self.pool)
        .await?;

        self.get_addon_manifest(manifest.id).await
    }

    /// Get addon manifest
    pub async fn get_addon_manifest(&self, id: uuid::Uuid) -> Result<AddonManifest> {
        let row = sqlx::query(
            "SELECT id, name, url, manifest_json, is_default, enabled, added_at, updated_at, last_fetched_at FROM addon_manifests WHERE id = ?"
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;
        Ok(AddonManifest {
            id: row.get("id"),
            name: row.get("name"),
            url: row.get("url"),
            manifest_json: row.get("manifest_json"),
            is_default: row.get("is_default"),
            enabled: row.get("enabled"),
            added_at: row.get("added_at"),
            updated_at: row.get("updated_at"),
            last_fetched_at: row.get("last_fetched_at"),
        })
    }

    /// Get all addon manifests
    pub async fn get_addon_manifests(&self, enabled_only: bool) -> Result<Vec<AddonManifest>> {
        let rows = if enabled_only {
            sqlx::query(
                "SELECT id, name, url, manifest_json, is_default, enabled, added_at, updated_at, last_fetched_at FROM addon_manifests WHERE enabled = 1 ORDER BY is_default DESC, name"
            )
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query(
                "SELECT id, name, url, manifest_json, is_default, enabled, added_at, updated_at, last_fetched_at FROM addon_manifests ORDER BY is_default DESC, name"
            )
            .fetch_all(&self.pool)
            .await?
        };
        Ok(rows
            .into_iter()
            .map(|r| AddonManifest {
                id: r.get("id"),
                name: r.get("name"),
                url: r.get("url"),
                manifest_json: r.get("manifest_json"),
                is_default: r.get("is_default"),
                enabled: r.get("enabled"),
                added_at: r.get("added_at"),
                updated_at: r.get("updated_at"),
                last_fetched_at: r.get("last_fetched_at"),
            })
            .collect())
    }

    /// Update addon manifest
    pub async fn update_addon_manifest(&self, manifest: &AddonManifest) -> Result<()> {
        let now = chrono::Utc::now();
        sqlx::query(
            "UPDATE addon_manifests SET name = ?, url = ?, manifest_json = ?, enabled = ?, updated_at = ?, last_fetched_at = ? WHERE id = ?"
        )
        .bind(&manifest.name)
        .bind(&manifest.url)
        .bind(&manifest.manifest_json)
        .bind(manifest.enabled)
        .bind(now)
        .bind(manifest.last_fetched_at)
        .bind(manifest.id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Delete addon manifest
    pub async fn delete_addon_manifest(&self, id: uuid::Uuid) -> Result<bool> {
        let result = sqlx::query("DELETE FROM addon_manifests WHERE id = ? AND is_default = 0")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    // ========================================================================
    // Settings
    // ========================================================================

    /// Get setting
    pub async fn get_setting(
        &self,
        user_id: Option<uuid::Uuid>,
        key: &str,
    ) -> Result<Option<String>> {
        let row = if let Some(uid) = user_id {
            sqlx::query("SELECT value FROM settings WHERE user_id = ? AND key = ?")
                .bind(uid)
                .bind(key)
                .fetch_optional(&self.pool)
                .await?
        } else {
            sqlx::query("SELECT value FROM settings WHERE user_id IS NULL AND key = ?")
                .bind(key)
                .fetch_optional(&self.pool)
                .await?
        };
        Ok(row.map(|r| r.get("value")))
    }

    /// Set setting
    pub async fn set_setting(
        &self,
        user_id: Option<uuid::Uuid>,
        key: &str,
        value: &str,
    ) -> Result<()> {
        let now = chrono::Utc::now();
        sqlx::query(
            r#"
            INSERT INTO settings (user_id, key, value, updated_at)
            VALUES (?, ?, ?, ?)
            ON CONFLICT(user_id, key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at
            "#
        )
        .bind(user_id)
        .bind(key)
        .bind(value)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Delete setting
    pub async fn delete_setting(&self, user_id: Option<uuid::Uuid>, key: &str) -> Result<bool> {
        let result = if let Some(uid) = user_id {
            sqlx::query("DELETE FROM settings WHERE user_id = ? AND key = ?")
                .bind(uid)
                .bind(key)
                .execute(&self.pool)
                .await?
        } else {
            sqlx::query("DELETE FROM settings WHERE user_id IS NULL AND key = ?")
                .bind(key)
                .execute(&self.pool)
                .await?
        };
        Ok(result.rows_affected() > 0)
    }

    /// Get all settings for user
    pub async fn get_user_settings(&self, user_id: uuid::Uuid) -> Result<Vec<(String, String)>> {
        let rows = sqlx::query("SELECT key, value FROM settings WHERE user_id = ?")
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| (r.get("key"), r.get("value")))
            .collect())
    }

    /// Get all global settings
    pub async fn get_global_settings(&self) -> Result<Vec<(String, String)>> {
        let rows = sqlx::query("SELECT key, value FROM settings WHERE user_id IS NULL")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| (r.get("key"), r.get("value")))
            .collect())
    }

    // ========================================================================
    // Discord Rich Presence
    // ========================================================================

    /// Save Discord config
    pub async fn save_discord_config(
        &self,
        user_id: uuid::Uuid,
        config: &DiscordConfig,
    ) -> Result<()> {
        let now = chrono::Utc::now();
        let json = serde_json::to_string(config)?;
        sqlx::query(
            r#"
            INSERT INTO discord_config (user_id, config_json, updated_at)
            VALUES (?, ?, ?)
            ON CONFLICT(user_id) DO UPDATE SET config_json = excluded.config_json, updated_at = excluded.updated_at
            "#
        )
        .bind(user_id)
        .bind(json)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Get Discord config
    pub async fn get_discord_config(&self, user_id: uuid::Uuid) -> Result<Option<DiscordConfig>> {
        let row = sqlx::query("SELECT config_json FROM discord_config WHERE user_id = ?")
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|r| serde_json::from_str(r.get("config_json")).unwrap_or_default()))
    }

    // ========================================================================
    // Sync
    // ========================================================================

    /// Save sync state
    pub async fn save_sync_state(&self, state: &SyncState) -> Result<()> {
        let now = chrono::Utc::now();
        let json = serde_json::to_string(&state.data)?;
        sqlx::query(
            r#"
            INSERT INTO sync_state (user_id, endpoint, data_json, version, updated_at)
            VALUES (?, ?, ?, ?, ?)
            ON CONFLICT(user_id, endpoint) DO UPDATE SET data_json = excluded.data_json, version = excluded.version, updated_at = excluded.updated_at
            "#
        )
        .bind(state.user_id)
        .bind(&state.endpoint)
        .bind(json)
        .bind(state.version)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Get sync state
    pub async fn get_sync_state(
        &self,
        user_id: uuid::Uuid,
        endpoint: &str,
    ) -> Result<Option<SyncState>> {
        let row = sqlx::query("SELECT user_id, endpoint, data_json, version, updated_at FROM sync_state WHERE user_id = ? AND endpoint = ?")
            .bind(user_id)
            .bind(endpoint)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|r| SyncState {
            user_id: r.get("user_id"),
            endpoint: r.get("endpoint"),
            data: serde_json::from_str(r.get("data_json")).unwrap_or_default(),
            version: r.get("version"),
            updated_at: r.get("updated_at"),
        }))
    }

    // ========================================================================
    // Maintenance
    // ========================================================================

    /// Vacuum database
    pub async fn vacuum(&self) -> Result<()> {
        sqlx::query("VACUUM").execute(&self.pool).await?;
        Ok(())
    }

    /// Analyze database
    pub async fn analyze(&self) -> Result<()> {
        sqlx::query("ANALYZE").execute(&self.pool).await?;
        Ok(())
    }

    /// Backup database
    pub async fn backup(&self, path: &Path) -> Result<()> {
        let path = path.to_path_buf();
        tokio::fs::copy(self.db_path(), path).await?;
        Ok(())
    }

    /// Get database stats
    pub async fn get_stats(&self) -> Result<DatabaseStats> {
        let tables = vec![
            "users",
            "favorites",
            "watch_history",
            "watch_progress",
            "watchlist",
            "playlists",
            "playlist_channels",
            "channels",
            "addon_manifests",
            "settings",
            "discord_config",
            "sync_state",
            "schema_migrations",
        ];

        let mut stats = DatabaseStats::default();
        for table in tables {
            let count: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM {}", table))
                .fetch_one(&self.pool)
                .await?;
            stats.table_counts.insert(table.to_string(), count);
            stats.total_rows += count;
        }

        let page_count: i64 = sqlx::query_scalar("PRAGMA page_count")
            .fetch_one(&self.pool)
            .await?;
        let page_size: i64 = sqlx::query_scalar("PRAGMA page_size")
            .fetch_one(&self.pool)
            .await?;
        stats.size_bytes = page_count * page_size;

        Ok(stats)
    }

    /// Close database
    pub async fn close(&self) {
        self.pool.close().await;
        info!("Database closed");
    }
}

/// Database statistics
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct DatabaseStats {
    pub table_counts: std::collections::HashMap<String, i64>,
    pub total_rows: i64,
    pub size_bytes: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::crypto::CryptoService;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_database_creation() {
        let temp_dir = TempDir::new().unwrap();
        let mut config = Config::default();
        config.app.data_dir = temp_dir.path().to_path_buf();
        config.database.path = "test.db".to_string();
        config.database.encrypt = false;

        let crypto = Arc::new(CryptoService::new(config.crypto.clone()).unwrap());
        let db = Database::new(&config, crypto).await.unwrap();

        let stats = db.get_stats().await.unwrap();
        assert!(stats.total_rows >= 0);
    }
}
