-- Migration 004: Addon Tables
-- Stremio addon protocol support: catalogs, streams, meta, subtitles

-- Addon catalogs (cached)
CREATE TABLE IF NOT EXISTS addon_catalogs (
    id TEXT PRIMARY KEY,                -- UUID v7
    addon_id TEXT NOT NULL,             -- Reference to addon_manifests.id
    type TEXT NOT NULL,                 -- movie, series, tv, channel
    id_prefix TEXT,                     -- Catalog ID prefix from manifest
    name TEXT NOT NULL,
    genre TEXT,                         -- JSON array
    extra_json TEXT,                    -- Extra supported fields
    cached_at TEXT NOT NULL DEFAULT (datetime('now')),
    expires_at TEXT NOT NULL,
    FOREIGN KEY (addon_id) REFERENCES addon_manifests(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_addon_catalogs_addon ON addon_catalogs(addon_id);
CREATE INDEX IF NOT EXISTS idx_addon_catalogs_type ON addon_catalogs(type);
CREATE INDEX IF NOT EXISTS idx_addon_catalogs_expires ON addon_catalogs(expires_at);

-- Addon meta (movie/series/channel metadata)
CREATE TABLE IF NOT EXISTS addon_meta (
    id TEXT PRIMARY KEY,                -- UUID v7
    addon_id TEXT NOT NULL,
    content_type TEXT NOT NULL,         -- movie, series, tv, channel
    content_id TEXT NOT NULL,           -- Addon-specific ID
    name TEXT NOT NULL,
    poster TEXT,
    background TEXT,
    logo TEXT,
    description TEXT,
    release_info TEXT,
    imdb_id TEXT,
    tmdb_id INTEGER,
    tvdb_id INTEGER,
    genres TEXT,                        -- JSON array
    cast TEXT,                          -- JSON array
    director TEXT,
    writer TEXT,
    runtime TEXT,
    year INTEGER,
    rating REAL,
    videos_json TEXT,                   -- For series: seasons/episodes
    cached_at TEXT NOT NULL DEFAULT (datetime('now')),
    expires_at TEXT NOT NULL,
    FOREIGN KEY (addon_id) REFERENCES addon_manifests(id) ON DELETE CASCADE,
    UNIQUE(addon_id, content_type, content_id)
);

CREATE INDEX IF NOT EXISTS idx_addon_meta_addon ON addon_meta(addon_id);
CREATE INDEX IF NOT EXISTS idx_addon_meta_type_id ON addon_meta(content_type, content_id);
CREATE INDEX IF NOT EXISTS idx_addon_meta_tmdb ON addon_meta(tmdb_id);
CREATE INDEX IF NOT EXISTS idx_addon_meta_expires ON addon_meta(expires_at);

-- Addon streams (playable URLs)
CREATE TABLE IF NOT EXISTS addon_streams (
    id TEXT PRIMARY KEY,                -- UUID v7
    addon_id TEXT NOT NULL,
    content_type TEXT NOT NULL,         -- movie, series, tv, channel
    content_id TEXT NOT NULL,
    season INTEGER,                     -- For series
    episode INTEGER,                    -- For series
    title TEXT,                         -- Stream title (quality, source, etc.)
    url TEXT NOT NULL,                  -- Playable URL
    quality TEXT,                       -- 4K, 1080p, 720p, etc.
    codec TEXT,                         -- h264, h265, vp9, av1
    bitrate INTEGER,                    -- kbps
    size INTEGER,                       -- bytes (for cached)
    language TEXT,                      -- Audio language
    subtitles_json TEXT,                -- Available subtitles
    behavior_hints_json TEXT,           -- Stremio behavior hints
    is_cached INTEGER NOT NULL DEFAULT 0,
    cached_at TEXT NOT NULL DEFAULT (datetime('now')),
    expires_at TEXT NOT NULL,
    FOREIGN KEY (addon_id) REFERENCES addon_manifests(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_addon_streams_addon ON addon_streams(addon_id);
CREATE INDEX IF NOT EXISTS idx_addon_streams_content ON addon_streams(content_type, content_id);
CREATE INDEX IF NOT EXISTS idx_addon_streams_season_ep ON addon_streams(season, episode);
CREATE INDEX IF NOT EXISTS idx_addon_streams_quality ON addon_streams(quality);
CREATE INDEX IF NOT EXISTS idx_addon_streams_expires ON addon_streams(expires_at);

-- Addon subtitles
CREATE TABLE IF NOT EXISTS addon_subtitles (
    id TEXT PRIMARY KEY,                -- UUID v7
    addon_id TEXT NOT NULL,
    content_type TEXT NOT NULL,
    content_id TEXT NOT NULL,
    season INTEGER,
    episode INTEGER,
    language TEXT NOT NULL,             -- ISO 639-1
    url TEXT NOT NULL,                  -- Subtitle URL (vtt, srt, etc.)
    hearing_impaired INTEGER NOT NULL DEFAULT 0,
    cached_at TEXT NOT NULL DEFAULT (datetime('now')),
    expires_at TEXT NOT NULL,
    FOREIGN KEY (addon_id) REFERENCES addon_manifests(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_addon_subtitles_addon ON addon_subtitles(addon_id);
CREATE INDEX IF NOT EXISTS idx_addon_subtitles_content ON addon_subtitles(content_type, content_id);
CREATE INDEX IF NOT EXISTS idx_addon_subtitles_lang ON addon_subtitles(language);
CREATE INDEX IF NOT EXISTS idx_addon_subtitles_expires ON addon_subtitles(expires_at);