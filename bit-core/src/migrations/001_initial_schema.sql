-- Migration 001: Initial Schema
-- Core tables for BIT Live

-- Schema migrations tracking
CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Users table
CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY,                    -- UUID v7
    email TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,            -- Argon2id hash
    stream_source_url TEXT DEFAULT '',      -- Custom M3U/XTREAM URL
    stream_addons TEXT DEFAULT '',          -- JSON array of addon URLs
    realdebrid_key TEXT DEFAULT '',         -- Encrypted Real-Debrid API token
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    last_login_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);

-- Favorites (Live TV channels)
CREATE TABLE IF NOT EXISTS favorites (
    id TEXT PRIMARY KEY,                    -- UUID v7
    user_id TEXT NOT NULL,
    channel_id INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE(user_id, channel_id)
);

CREATE INDEX IF NOT EXISTS idx_favorites_user ON favorites(user_id);
CREATE INDEX IF NOT EXISTS idx_favorites_channel ON favorites(channel_id);

-- Watch History (Live TV)
CREATE TABLE IF NOT EXISTS watch_history (
    id TEXT PRIMARY KEY,                    -- UUID v7
    user_id TEXT NOT NULL,
    channel_id INTEGER NOT NULL,
    watched_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_watch_history_user ON watch_history(user_id);
CREATE INDEX IF NOT EXISTS idx_watch_history_date ON watch_history(watched_at);

-- Watch Progress (Movies/Series)
CREATE TABLE IF NOT EXISTS watch_progress (
    user_id TEXT NOT NULL,
    media_type TEXT NOT NULL,               -- 'movie' or 'series'
    tmdb_id INTEGER NOT NULL,
    title TEXT NOT NULL,
    poster TEXT,
    season INTEGER NOT NULL DEFAULT 1,
    episode INTEGER NOT NULL DEFAULT 1,
    episode_title TEXT,
    current_time REAL NOT NULL DEFAULT 0,   -- seconds
    duration REAL NOT NULL DEFAULT 0,       -- seconds
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (user_id, media_type, tmdb_id, season, episode),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_watch_progress_user ON watch_progress(user_id);
CREATE INDEX IF NOT EXISTS idx_watch_progress_media ON watch_progress(media_type, tmdb_id);
CREATE INDEX IF NOT EXISTS idx_watch_progress_updated ON watch_progress(updated_at);

-- Watchlist (Movies/Series to watch later)
CREATE TABLE IF NOT EXISTS watchlist (
    id TEXT PRIMARY KEY,                    -- UUID v7
    user_id TEXT NOT NULL,
    media_type TEXT NOT NULL,               -- 'movie' or 'series'
    tmdb_id INTEGER NOT NULL,
    title TEXT NOT NULL,
    poster TEXT,
    rating REAL DEFAULT 0,                  -- User rating 0-10
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE(user_id, media_type, tmdb_id)
);

CREATE INDEX IF NOT EXISTS idx_watchlist_user ON watchlist(user_id);
CREATE INDEX IF NOT EXISTS idx_watchlist_media ON watchlist(media_type, tmdb_id);

-- Playlists (Custom channel lists)
CREATE TABLE IF NOT EXISTS playlists (
    id TEXT PRIMARY KEY,                    -- UUID v7
    user_id TEXT NOT NULL,
    name TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_playlists_user ON playlists(user_id);

-- Playlist Channels (Many-to-many)
CREATE TABLE IF NOT EXISTS playlist_channels (
    id TEXT PRIMARY KEY,                    -- UUID v7
    playlist_id TEXT NOT NULL,
    channel_id INTEGER NOT NULL,
    position INTEGER NOT NULL DEFAULT 0,
    added_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE,
    UNIQUE(playlist_id, channel_id)
);

CREATE INDEX IF NOT EXISTS idx_playlist_channels_playlist ON playlist_channels(playlist_id);
CREATE INDEX IF NOT EXISTS idx_playlist_channels_position ON playlist_channels(playlist_id, position);

-- Channels (Live TV)
CREATE TABLE IF NOT EXISTS channels (
    id INTEGER PRIMARY KEY,                 -- Auto-increment or from source
    name TEXT NOT NULL,
    stream_url TEXT NOT NULL,
    cover_image TEXT,
    category TEXT,                          -- sports, news, movies, etc.
    tvg_id TEXT,                            -- XMLTV ID
    group_title TEXT,                       -- Original group from M3U
    language TEXT,                          -- ISO 639-1 code
    country TEXT,                           -- ISO 3166-1 alpha-2
    is_nsfw INTEGER NOT NULL DEFAULT 0,     -- Boolean
    quality TEXT,                           -- 1080p, 720p, 4K, etc.
    codec TEXT,                             -- h264, h265, vp9, etc.
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_channels_category ON channels(category);
CREATE INDEX IF NOT EXISTS idx_channels_language ON channels(language);
CREATE INDEX IF NOT EXISTS idx_channels_country ON channels(country);
CREATE INDEX IF NOT EXISTS idx_channels_nsfw ON channels(is_nsfw);
CREATE INDEX IF NOT EXISTS idx_channels_name ON channels(name);
CREATE INDEX IF NOT EXISTS idx_channels_tvg_id ON channels(tvg_id);

-- Addon Manifests
CREATE TABLE IF NOT EXISTS addon_manifests (
    id TEXT PRIMARY KEY,                    -- UUID v7
    name TEXT NOT NULL,
    url TEXT NOT NULL UNIQUE,
    manifest_json TEXT NOT NULL,            -- Full manifest JSON
    is_default INTEGER NOT NULL DEFAULT 0,  -- Boolean, built-in addons
    enabled INTEGER NOT NULL DEFAULT 1,     -- Boolean
    added_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    last_fetched_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_addon_manifests_enabled ON addon_manifests(enabled);
CREATE INDEX IF NOT EXISTS idx_addon_manifests_default ON addon_manifests(is_default);

-- Settings (Key-value, user-scoped or global)
CREATE TABLE IF NOT EXISTS settings (
    user_id TEXT,                           -- NULL for global settings
    key TEXT NOT NULL,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (user_id, key),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_settings_user ON settings(user_id);