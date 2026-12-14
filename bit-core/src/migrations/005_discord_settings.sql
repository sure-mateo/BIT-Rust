-- Migration 005: Discord Rich Presence & Settings
-- Discord integration and additional settings

-- Discord Rich Presence configuration per user
CREATE TABLE IF NOT EXISTS discord_config (
    user_id TEXT PRIMARY KEY,           -- UUID v7
    config_json TEXT NOT NULL,          -- Full DiscordConfig JSON
    enabled INTEGER NOT NULL DEFAULT 0, -- Boolean
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- User sessions (for remember me, device tracking)
CREATE TABLE IF NOT EXISTS user_sessions (
    id TEXT PRIMARY KEY,                -- UUID v7
    user_id TEXT NOT NULL,
    device_name TEXT,                   -- User-friendly device name
    device_type TEXT,                   -- desktop, mobile, tv, web
    platform TEXT,                      -- windows, macos, linux, android, ios
    app_version TEXT,
    ip_address TEXT,
    user_agent TEXT,
    refresh_token_hash TEXT,            -- Hashed refresh token
    expires_at TEXT NOT NULL,
    last_used_at TEXT NOT NULL DEFAULT (datetime('now')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_user_sessions_user ON user_sessions(user_id);
CREATE INDEX IF NOT EXISTS idx_user_sessions_expires ON user_sessions(expires_at);
CREATE INDEX IF NOT EXISTS idx_user_sessions_refresh ON user_sessions(refresh_token_hash);

-- API tokens (for external access, mobile apps, etc.)
CREATE TABLE IF NOT EXISTS api_tokens (
    id TEXT PRIMARY KEY,                -- UUID v7
    user_id TEXT NOT NULL,
    name TEXT NOT NULL,                 -- User-defined name
    token_hash TEXT NOT NULL UNIQUE,    -- Hashed token (Argon2id)
    token_prefix TEXT NOT NULL,         -- First 8 chars for identification
    scopes TEXT NOT NULL DEFAULT 'read', -- Comma-separated: read, write, sync, admin
    expires_at TEXT,
    last_used_at TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_api_tokens_user ON api_tokens(user_id);
CREATE INDEX IF NOT EXISTS idx_api_tokens_prefix ON api_tokens(token_prefix);

-- Notifications
CREATE TABLE IF NOT EXISTS notifications (
    id TEXT PRIMARY KEY,                -- UUID v7
    user_id TEXT NOT NULL,
    type TEXT NOT NULL,                 -- info, warning, error, update, new_episode, etc.
    title TEXT NOT NULL,
    message TEXT NOT NULL,
    data_json TEXT,                     -- Additional data (action URLs, etc.)
    read INTEGER NOT NULL DEFAULT 0,    -- Boolean
    archived INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_notifications_user ON notifications(user_id);
CREATE INDEX IF NOT EXISTS idx_notifications_read ON notifications(read);
CREATE INDEX IF NOT EXISTS idx_notifications_created ON notifications(created_at);

-- App updates history
CREATE TABLE IF NOT EXISTS update_history (
    id TEXT PRIMARY KEY,                -- UUID v7
    version TEXT NOT NULL,
    channel TEXT NOT NULL,              -- stable, beta, alpha, nightly
    download_url TEXT,
    signature TEXT,                     -- Minisign signature
    changelog TEXT,
    status TEXT NOT NULL,               -- downloaded, installed, failed, rolled_back
    error_message TEXT,
    installed_at TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_update_history_version ON update_history(version);
CREATE INDEX IF NOT EXISTS idx_update_history_status ON update_history(status);

-- Crash reports (local, opt-in)
CREATE TABLE IF NOT EXISTS crash_reports (
    id TEXT PRIMARY KEY,                -- UUID v7
    user_id TEXT,                       -- Optional, can be anonymous
    app_version TEXT NOT NULL,
    os TEXT NOT NULL,
    arch TEXT NOT NULL,
    exception_type TEXT,
    exception_message TEXT,
    stack_trace TEXT,
    context_json TEXT,                  -- App state at crash
    submitted INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_crash_reports_version ON crash_reports(app_version);
CREATE INDEX IF NOT EXISTS idx_crash_reports_submitted ON crash_reports(submitted);