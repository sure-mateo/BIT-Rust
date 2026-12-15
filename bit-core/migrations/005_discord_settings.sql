CREATE TABLE IF NOT EXISTS discord_config (
    user_id TEXT PRIMARY KEY,
    config_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
