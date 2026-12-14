-- Migration 002: Encryption Support
-- Add encryption-related columns and tables

-- Add encryption salt to users table for per-user encryption
ALTER TABLE users ADD COLUMN encryption_salt TEXT;
ALTER TABLE users ADD COLUMN encrypted_fields TEXT DEFAULT '[]'; -- JSON array of encrypted field names

-- Create encrypted_kv table for arbitrary encrypted key-value storage
CREATE TABLE IF NOT EXISTS encrypted_kv (
    user_id TEXT NOT NULL,
    key TEXT NOT NULL,
    nonce TEXT NOT NULL,              -- Base64 encoded nonce
    ciphertext TEXT NOT NULL,         -- Base64 encoded ciphertext
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (user_id, key),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_encrypted_kv_user ON encrypted_kv(user_id);

-- Add encryption version to track schema encryption changes
CREATE TABLE IF NOT EXISTS encryption_metadata (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Initialize encryption version
INSERT OR IGNORE INTO encryption_metadata (key, value) VALUES ('version', '1');
INSERT OR IGNORE INTO encryption_metadata (key, value) VALUES ('algorithm', 'chacha20poly1305');
INSERT OR IGNORE INTO encryption_metadata (key, value) VALUES ('kdf', 'argon2id');