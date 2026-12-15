//! Error types for BIT Core

use thiserror::Error;

/// Result type alias for BIT Core
pub type Result<T> = std::result::Result<T, Error>;

/// Main error type for BIT Core
#[derive(Error, Debug)]
pub enum Error {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Configuration error: {0}")]
    Config(#[from] config::ConfigError),

    #[error("Cryptography error: {0}")]
    Crypto(String),

    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("TMDB API error: {0}")]
    Tmdb(String),

    #[error("Stremio addon error: {0}")]
    Addon(String),

    #[error("Real-Debrid error: {0}")]
    RealDebrid(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("UUID error: {0}")]
    Uuid(#[from] uuid::Error),

    #[error("URL parse error: {0}")]
    UrlParse(#[from] url::ParseError),

    #[error("Migration error: {0}")]
    Migration(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Rate limited: retry after {retry_after:?} seconds")]
    RateLimited { retry_after: Option<u64> },

    #[error("Player error: {0}")]
    Player(String),

    #[error("Updater error: {0}")]
    Updater(String),

    #[error("Discord RPC error: {0}")]
    Discord(String),

    #[error("Sync error: {0}")]
    Sync(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl Error {
    /// Check if error is retryable
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Error::Network(_)
                | Error::RateLimited { .. }
                | Error::Tmdb(_)
                | Error::Addon(_)
                | Error::RealDebrid(_)
        )
    }

    /// Get error code for logging/metrics
    pub fn code(&self) -> &'static str {
        match self {
            Error::Database(_) => "DATABASE_ERROR",
            Error::Config(_) => "CONFIG_ERROR",
            Error::Crypto(_) => "CRYPTO_ERROR",
            Error::Network(_) => "NETWORK_ERROR",
            Error::Tmdb(_) => "TMDB_ERROR",
            Error::Addon(_) => "ADDON_ERROR",
            Error::RealDebrid(_) => "REALDEBRID_ERROR",
            Error::Serialization(_) => "SERIALIZATION_ERROR",
            Error::Io(_) => "IO_ERROR",
            Error::Uuid(_) => "UUID_ERROR",
            Error::UrlParse(_) => "URL_PARSE_ERROR",
            Error::Migration(_) => "MIGRATION_ERROR",
            Error::Validation(_) => "VALIDATION_ERROR",
            Error::NotFound(_) => "NOT_FOUND",
            Error::Unauthorized(_) => "UNAUTHORIZED",
            Error::RateLimited { .. } => "RATE_LIMITED",
            Error::Player(_) => "PLAYER_ERROR",
            Error::Updater(_) => "UPDATER_ERROR",
            Error::Discord(_) => "DISCORD_ERROR",
            Error::Sync(_) => "SYNC_ERROR",
            Error::Internal(_) => "INTERNAL_ERROR",
        }
    }
}

/// Convert anyhow::Error to BIT Error
impl From<anyhow::Error> for Error {
    fn from(err: anyhow::Error) -> Self {
        Error::Internal(err.to_string())
    }
}

/// Convert Box<dyn std::error::Error> to BIT Error
impl From<Box<dyn std::error::Error + Send + Sync>> for Error {
    fn from(err: Box<dyn std::error::Error + Send + Sync>) -> Self {
        Error::Internal(err.to_string())
    }
}
