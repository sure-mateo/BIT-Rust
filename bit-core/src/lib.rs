//! BIT Core Library
//!
//! Core functionality for BIT Live media application including:
//! - Encrypted SQLite database with migrations
//! - Cryptography (ChaCha20-Poly1305, Argon2id, Ed25519)
//! - Configuration management
//! - TMDB API client
//! - Stremio Addon Protocol implementation
//! - Real-Debrid integration

#![warn(missing_docs, missing_debug_implementations, unused_crate_dependencies)]
#![allow(clippy::module_name_repetitions, clippy::type_complexity)]

pub mod addons;
pub mod config;
pub mod crypto;
pub mod database;
pub mod discord;
pub mod error;
pub mod models;
pub mod networking;
pub mod realdebrid;
pub mod sync;
pub mod tmdb;

pub use addons::{
    AddonCatalog, AddonManager, AddonManifest, AddonMeta, AddonStream, AddonSubtitle,
};
pub use config::Config;
pub use crypto::CryptoService;
pub use database::Database;
pub use discord::DiscordRichPresence;
pub use error::{Error, Result};
pub use models::*;
pub use realdebrid::RealDebridClient;
pub use sync::SyncService;
pub use tmdb::TmdbClient;

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Default application name
pub const APP_NAME: &str = "BIT Live";

/// Default user agent
pub const USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"));
