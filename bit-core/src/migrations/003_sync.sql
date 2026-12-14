-- Migration 003: Sync Tables
-- Cloud synchronization support

-- Sync state per endpoint
CREATE TABLE IF NOT EXISTS sync_state (
    user_id TEXT NOT NULL,
    endpoint TEXT NOT NULL,             -- Endpoint identifier
    data_json TEXT NOT NULL,            -- Serialized sync data
    version INTEGER NOT NULL DEFAULT 0, -- Incrementing version for conflict detection
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (user_id, endpoint),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_sync_state_user ON sync_state(user_id);

-- Sync conflicts log
CREATE TABLE IF NOT EXISTS sync_conflicts (
    id TEXT PRIMARY KEY,                -- UUID v7
    user_id TEXT NOT NULL,
    endpoint TEXT NOT NULL,
    entity_type TEXT NOT NULL,          -- favorites, watch_progress, etc.
    entity_id TEXT NOT NULL,            -- Entity identifier
    local_data TEXT,                    -- Local version JSON
    remote_data TEXT,                   -- Remote version JSON
    resolution TEXT,                    -- 'local', 'remote', 'merge', 'pending'
    resolved_at TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_sync_conflicts_user ON sync_conflicts(user_id);
CREATE INDEX IF NOT EXISTS idx_sync_conflicts_status ON sync_conflicts(resolution);

-- Sync endpoints configuration
CREATE TABLE IF NOT EXISTS sync_endpoints (
    id TEXT PRIMARY KEY,                -- UUID v7
    user_id TEXT NOT NULL,
    name TEXT NOT NULL,
    url TEXT NOT NULL,
    api_key_encrypted TEXT,             -- Encrypted API key
    priority INTEGER NOT NULL DEFAULT 0,
    enabled INTEGER NOT NULL DEFAULT 1,
    sync_interval_minutes INTEGER NOT NULL DEFAULT 30,
    conflict_resolution TEXT NOT NULL DEFAULT 'merge', -- local, remote, merge, ask
    sync_data_json TEXT NOT NULL DEFAULT '{}', -- JSON of what to sync
    last_sync_at TEXT,
    last_sync_status TEXT,              -- success, error, partial
    last_sync_error TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_sync_endpoints_user ON sync_endpoints(user_id);
CREATE INDEX IF NOT EXISTS idx_sync_endpoints_enabled ON sync_endpoints(enabled);