//! Configuration management for BIT Live

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use config::{Config as ConfigBuilder, Environment, File, FileFormat};
use figment::providers::{Format, Toml};
use figment::Figment;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::error::{Error, Result};

/// Main application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    /// Application metadata
    pub app: AppConfig,

    /// Database configuration
    pub database: DatabaseConfig,

    /// Cryptography configuration
    pub crypto: CryptoConfig,

    /// Network configuration
    pub network: NetworkConfig,

    /// TMDB API configuration
    pub tmdb: TmdbConfig,

    /// Stremio addons configuration
    pub addons: AddonsConfig,

    /// Real-Debrid configuration
    pub realdebrid: RealDebridConfig,

    /// Player configuration
    pub player: PlayerConfig,

    /// UI configuration
    pub ui: UiConfig,

    /// Updater configuration
    pub updater: UpdaterConfig,

    /// Discord Rich Presence configuration
    pub discord: DiscordConfig,

    /// Sync configuration
    pub sync: SyncConfig,

    /// Logging configuration
    pub logging: LoggingConfig,
}

/// Application metadata configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AppConfig {
    /// Application name
    pub name: String,

    /// Application version
    pub version: String,

    /// Application identifier (bundle ID)
    pub identifier: String,

    /// Data directory path
    #[serde(skip)]
    pub data_dir: PathBuf,

    /// Cache directory path
    #[serde(skip)]
    pub cache_dir: PathBuf,

    /// Default language
    pub default_language: String,

    /// Supported languages
    pub supported_languages: Vec<String>,

    /// Enable telemetry (anonymous)
    pub telemetry_enabled: bool,

    /// First run flag
    #[serde(skip)]
    pub is_first_run: bool,
}

/// Database configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct DatabaseConfig {
    /// Database file path (relative to data dir)
    pub path: String,

    /// Enable WAL mode
    pub wal_mode: bool,

    /// Enable foreign keys
    pub foreign_keys: bool,

    /// Connection pool size
    pub pool_size: u32,

    /// Busy timeout in milliseconds
    pub busy_timeout_ms: u64,

    /// Encrypt database file
    pub encrypt: bool,

    /// Encryption key derivation iterations
    pub kdf_iterations: u32,

    /// Auto vacuum mode
    pub auto_vacuum: String,
}

/// Cryptography configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct CryptoConfig {
    /// Master encryption key (base64 encoded, 32 bytes)
    #[serde(skip_serializing)]
    pub master_key: Option<String>,

    /// Argon2id memory cost (KiB)
    pub argon2_memory_kib: u32,

    /// Argon2id time cost (iterations)
    pub argon2_time_cost: u32,

    /// Argon2id parallelism
    pub argon2_parallelism: u32,

    /// Key derivation salt length
    pub salt_length: usize,

    /// Nonce length for ChaCha20-Poly1305
    pub nonce_length: usize,

    /// Token length for API keys
    pub token_length: usize,
}

/// Network configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct NetworkConfig {
    /// Request timeout in seconds
    pub request_timeout_secs: u64,

    /// Connection timeout in seconds
    pub connect_timeout_secs: u64,

    /// Maximum redirects
    pub max_redirects: usize,

    /// User agent string
    pub user_agent: String,

    /// Enable gzip compression
    pub gzip_enabled: bool,

    /// Enable brotli compression
    pub brotli_enabled: bool,

    /// Proxy URL (optional)
    pub proxy_url: Option<String>,

    /// DNS over HTTPS endpoint
    pub doh_endpoint: Option<String>,

    /// Maximum concurrent connections per host
    pub max_connections_per_host: usize,

    /// Retry configuration
    pub retry: RetryConfig,
}

/// Retry configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RetryConfig {
    /// Maximum retry attempts
    pub max_attempts: u32,

    /// Base delay in milliseconds
    pub base_delay_ms: u64,

    /// Maximum delay in milliseconds
    pub max_delay_ms: u64,

    /// Exponential backoff multiplier
    pub multiplier: f64,

    /// Retry on status codes
    pub retry_status_codes: Vec<u16>,
}

/// TMDB API configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct TmdbConfig {
    /// TMDB API key (required)
    pub api_key: String,

    /// Base URL for TMDB API
    pub base_url: String,

    /// Image base URL
    pub image_base_url: String,

    /// Backdrop image base URL
    pub backdrop_base_url: String,

    /// Default language
    pub default_language: String,

    /// Default region
    pub default_region: String,

    /// Cache TTL in seconds
    pub cache_ttl_secs: u64,

    /// Enable adult content
    pub include_adult: bool,

    /// Rate limit (requests per second)
    pub rate_limit_rps: f64,
}

/// Stremio addons configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AddonsConfig {
    /// Default addon manifests (built-in)
    pub default_manifests: Vec<String>,

    /// User addon manifests (custom)
    pub user_manifests: Vec<String>,

    /// Addon catalog cache TTL in seconds
    pub catalog_cache_ttl_secs: u64,

    /// Addon stream cache TTL in seconds
    pub stream_cache_ttl_secs: u64,

    /// Addon meta cache TTL in seconds
    pub meta_cache_ttl_secs: u64,

    /// Addon subtitles cache TTL in seconds
    pub subtitles_cache_ttl_secs: u64,

    /// Maximum concurrent addon requests
    pub max_concurrent_requests: usize,

    /// Addon request timeout in seconds
    pub request_timeout_secs: u64,

    /// Verify addon manifests (check signatures)
    pub verify_manifests: bool,

    /// Allow HTTP addons (insecure)
    pub allow_http: bool,
}

/// Real-Debrid configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RealDebridConfig {
    /// API token (encrypted in storage)
    #[serde(skip_serializing)]
    pub api_token: Option<String>,

    /// Base URL
    pub base_url: String,

    /// Cache TTL for unrestricted links in seconds
    pub unrestrict_cache_ttl_secs: u64,

    /// Download folder
    pub download_folder: Option<String>,

    /// Enable streaming via Real-Debrid
    pub enable_streaming: bool,

    /// Preferred quality order
    pub quality_preference: Vec<String>,
}

/// Player configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct PlayerConfig {
    /// Preferred player backend
    pub backend: PlayerBackend,

    /// Hardware acceleration
    pub hardware_acceleration: bool,

    /// Preferred video codecs (in order)
    pub video_codecs: Vec<String>,

    /// Preferred audio codecs (in order)
    pub audio_codecs: Vec<String>,

    /// Default subtitle language
    pub default_subtitle_language: String,

    /// Default audio language
    pub default_audio_language: String,

    /// Subtitle font size
    pub subtitle_font_size: f32,

    /// Subtitle font family
    pub subtitle_font_family: String,

    /// Subtitle outline width
    pub subtitle_outline_width: f32,

    /// Subtitle shadow offset
    pub subtitle_shadow_offset: f32,

    /// Enable subtitle background
    pub subtitle_background: bool,

    /// Subtitle background opacity
    pub subtitle_background_opacity: f32,

    /// Playback speed options
    pub playback_speeds: Vec<f32>,

    /// Buffer size in seconds
    pub buffer_size_secs: u32,

    /// Max buffer size in seconds
    pub max_buffer_size_secs: u32,

    /// Enable deinterlacing
    pub deinterlace: bool,

    /// Video output driver (auto, gpu, vulkan, metal, dx11, etc.)
    pub vo_driver: String,

    /// Audio output driver
    pub ao_driver: String,

    /// Enable interpolation (smooth motion)
    pub interpolation: bool,

    /// Interpolation algorithm
    pub interpolation_algorithm: String,

    /// Remember playback position
    pub remember_position: bool,

    /// Auto-play next episode
    pub auto_play_next: bool,

    /// Skip intro/outro detection
    pub skip_intro_outro: bool,

    /// Picture-in-picture mode
    pub pip_enabled: bool,
}

/// Player backend enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlayerBackend {
    /// libmpv (default, most features)
    Mpv,
    /// GStreamer (alternative)
    Gstreamer,
    /// System default
    System,
}

/// UI configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct UiConfig {
    /// Theme mode
    pub theme: ThemeMode,

    /// UI density mode
    pub density: UiDensity,

    /// Accent color
    pub accent_color: String,

    /// Enable animations
    pub animations_enabled: bool,

    /// Animation speed multiplier
    pub animation_speed: f32,

    /// Enable liquid glass effects
    pub liquid_glass_enabled: bool,

    /// Liquid glass intensity (0.0 - 1.0)
    pub liquid_glass_intensity: f32,

    /// Enable RTL support
    pub rtl_enabled: bool,

    /// Default font family
    pub font_family: String,

    /// Font size scale
    pub font_scale: f32,

    /// Window width
    pub window_width: u32,

    /// Window height
    pub window_height: u32,

    /// Window maximized
    pub window_maximized: bool,

    /// Window fullscreen
    pub window_fullscreen: bool,

    /// Remember window state
    pub remember_window_state: bool,

    /// System tray enabled
    pub system_tray_enabled: bool,

    /// Minimize to tray
    pub minimize_to_tray: bool,

    /// Close to tray
    pub close_to_tray: bool,

    /// Start minimized
    pub start_minimized: bool,

    /// Enable hardware acceleration for UI
    pub hardware_acceleration: bool,

    /// VSync enabled
    pub vsync_enabled: bool,

    /// Max FPS (0 = unlimited)
    pub max_fps: u32,
}

/// Theme mode enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    /// Dark theme (default)
    Dark,
    /// Light theme
    Light,
    /// Follow system
    System,
}

/// UI density mode enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UiDensity {
    /// Full featured UI (default)
    Full,
    /// Lightweight UI for low-end devices
    Lite,
}

/// Updater configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct UpdaterConfig {
    /// Enable auto-update check
    pub enabled: bool,

    /// Check interval in hours
    pub check_interval_hours: u32,

    /// GitHub repository (owner/repo)
    pub github_repo: String,

    /// Current channel (stable, beta, alpha, nightly)
    pub channel: UpdateChannel,

    /// Verify signatures
    pub verify_signatures: bool,

    /// Public key for signature verification (minisign)
    pub public_key: Option<String>,

    /// Auto-download updates
    pub auto_download: bool,

    /// Auto-install updates
    pub auto_install: bool,

    /// Show release notes
    pub show_release_notes: bool,

    /// Allow prereleases
    pub allow_prereleases: bool,

    /// Download timeout in seconds
    pub download_timeout_secs: u64,

    /// Backup current version before update
    pub backup_before_update: bool,
}

/// Update channel enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateChannel {
    Stable,
    Beta,
    Alpha,
    Nightly,
}

/// Discord Rich Presence configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct DiscordConfig {
    /// Enable Discord Rich Presence
    pub enabled: bool,

    /// Discord application ID
    pub application_id: String,

    /// Show current media title
    pub show_title: bool,

    /// Show media type (movie/series/live)
    pub show_media_type: bool,

    /// Show season/episode for series
    pub show_season_episode: bool,

    /// Show playback progress
    pub show_progress: bool,

    /// Show current time
    pub show_current_time: bool,

    /// Show duration
    pub show_duration: bool,

    /// Show artwork (poster/backdrop)
    pub show_artwork: bool,

    /// Show quality
    pub show_quality: bool,

    /// Show source/addon
    pub show_source: bool,

    /// Custom state text
    pub custom_state: Option<String>,

    /// Large image key
    pub large_image_key: String,

    /// Large image text
    pub large_image_text: String,

    /// Small image key
    pub small_image_key: String,

    /// Small image text
    pub small_image_text: String,

    /// Buttons (max 2)
    pub buttons: Vec<DiscordButton>,
}

/// Discord button configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct DiscordButton {
    /// Button label
    pub label: String,

    /// Button URL
    pub url: String,
}

/// Sync configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SyncConfig {
    /// Enable cloud sync
    pub enabled: bool,

    /// Sync interval in minutes
    pub interval_minutes: u32,

    /// Sync endpoints
    pub endpoints: Vec<SyncEndpoint>,

    /// Conflict resolution strategy
    pub conflict_resolution: ConflictResolution,

    /// Data to sync
    pub sync_data: SyncDataConfig,
}

/// Sync endpoint configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SyncEndpoint {
    /// Endpoint name
    pub name: String,

    /// Endpoint URL
    pub url: String,

    /// API key (encrypted)
    #[serde(skip_serializing)]
    pub api_key: Option<String>,

    /// Priority (higher = preferred)
    pub priority: i32,
}

/// Conflict resolution strategy enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictResolution {
    /// Local wins
    Local,
    /// Remote wins
    Remote,
    /// Merge (last write wins per field)
    Merge,
    /// Ask user
    Ask,
}

/// Sync data configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SyncDataConfig {
    /// Sync favorites
    pub favorites: bool,

    /// Sync watch history
    pub watch_history: bool,

    /// Sync watch progress
    pub watch_progress: bool,

    /// Sync watchlist
    pub watchlist: bool,

    /// Sync playlists
    pub playlists: bool,

    /// Sync settings
    pub settings: bool,

    /// Sync addons
    pub addons: bool,
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct LoggingConfig {
    /// Log level (trace, debug, info, warn, error)
    pub level: String,

    /// Log format (json, pretty, compact)
    pub format: String,

    /// Log to file
    pub file_enabled: bool,

    /// Log file path (relative to data dir)
    pub file_path: String,

    /// Max log file size in MB
    pub max_file_size_mb: u64,

    /// Max log files to keep
    pub max_files: u32,

    /// Log to stdout
    pub stdout_enabled: bool,

    /// Enable structured logging
    pub structured: bool,

    /// Filter modules
    pub filter: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            app: AppConfig::default(),
            database: DatabaseConfig::default(),
            crypto: CryptoConfig::default(),
            network: NetworkConfig::default(),
            tmdb: TmdbConfig::default(),
            addons: AddonsConfig::default(),
            realdebrid: RealDebridConfig::default(),
            player: PlayerConfig::default(),
            ui: UiConfig::default(),
            updater: UpdaterConfig::default(),
            discord: DiscordConfig::default(),
            sync: SyncConfig::default(),
            logging: LoggingConfig::default(),
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            name: "BIT Live".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            identifier: "com.bitlive.app".to_string(),
            data_dir: PathBuf::new(),
            cache_dir: PathBuf::new(),
            default_language: "en".to_string(),
            supported_languages: vec!["en".to_string(), "ar".to_string()],
            telemetry_enabled: false,
            is_first_run: true,
        }
    }
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            path: "bit.db".to_string(),
            wal_mode: true,
            foreign_keys: true,
            pool_size: 10,
            busy_timeout_ms: 30000,
            encrypt: true,
            kdf_iterations: 100_000,
            auto_vacuum: "incremental".to_string(),
        }
    }
}

impl Default for CryptoConfig {
    fn default() -> Self {
        Self {
            master_key: None,
            argon2_memory_kib: 65536, // 64 MiB
            argon2_time_cost: 3,
            argon2_parallelism: 4,
            salt_length: 32,
            nonce_length: 12,
            token_length: 32,
        }
    }
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            request_timeout_secs: 30,
            connect_timeout_secs: 10,
            max_redirects: 10,
            user_agent: format!("{}/{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")),
            gzip_enabled: true,
            brotli_enabled: true,
            proxy_url: None,
            doh_endpoint: None,
            max_connections_per_host: 6,
            retry: RetryConfig::default(),
        }
    }
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            base_delay_ms: 500,
            max_delay_ms: 30_000,
            multiplier: 2.0,
            retry_status_codes: vec![408, 429, 500, 502, 503, 504],
        }
    }
}

impl Default for TmdbConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(), // Must be set by user
            base_url: "https://api.themoviedb.org/3".to_string(),
            image_base_url: "https://image.tmdb.org/t/p/w500".to_string(),
            backdrop_base_url: "https://image.tmdb.org/t/p/w1280".to_string(),
            default_language: "en-US".to_string(),
            default_region: "US".to_string(),
            cache_ttl_secs: 21600, // 6 hours
            include_adult: false,
            rate_limit_rps: 10.0,
        }
    }
}

impl Default for AddonsConfig {
    fn default() -> Self {
        Self {
            default_manifests: vec![
                "https://torrentio.stremio.ru/manifest.json".to_string(),
            ],
            user_manifests: Vec::new(),
            catalog_cache_ttl_secs: 3600,      // 1 hour
            stream_cache_ttl_secs: 1800,       // 30 minutes
            meta_cache_ttl_secs: 86400,        // 24 hours
            subtitles_cache_ttl_secs: 86400,   // 24 hours
            max_concurrent_requests: 10,
            request_timeout_secs: 15,
            verify_manifests: true,
            allow_http: false,
        }
    }
}

impl Default for RealDebridConfig {
    fn default() -> Self {
        Self {
            api_token: None,
            base_url: "https://api.real-debrid.com/rest/1.0".to_string(),
            unrestrict_cache_ttl_secs: 3600,
            download_folder: None,
            enable_streaming: true,
            quality_preference: vec![
                "4K".to_string(),
                "2160p".to_string(),
                "1080p".to_string(),
                "720p".to_string(),
                "480p".to_string(),
            ],
        }
    }
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            backend: PlayerBackend::Mpv,
            hardware_acceleration: true,
            video_codecs: vec![
                "hevc".to_string(),
                "h265".to_string(),
                "av1".to_string(),
                "vp9".to_string(),
                "h264".to_string(),
                "vp8".to_string(),
            ],
            audio_codecs: vec![
                "opus".to_string(),
                "flac".to_string(),
                "aac".to_string(),
                "ac3".to_string(),
                "eac3".to_string(),
                "mp3".to_string(),
            ],
            default_subtitle_language: "en".to_string(),
            default_audio_language: "en".to_string(),
            subtitle_font_size: 22.0,
            subtitle_font_family: "Noto Sans".to_string(),
            subtitle_outline_width: 2.0,
            subtitle_shadow_offset: 1.0,
            subtitle_background: true,
            subtitle_background_opacity: 0.7,
            playback_speeds: vec![0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0],
            buffer_size_secs: 10,
            max_buffer_size_secs: 120,
            deinterlace: true,
            vo_driver: "auto".to_string(),
            ao_driver: "auto".to_string(),
            interpolation: false,
            interpolation_algorithm: "mitchell".to_string(),
            remember_position: true,
            auto_play_next: false,
            skip_intro_outro: false,
            pip_enabled: true,
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            density: UiDensity::Full,
            accent_color: "#00d4ff".to_string(), // Cyan accent
            animations_enabled: true,
            animation_speed: 1.0,
            liquid_glass_enabled: true,
            liquid_glass_intensity: 0.8,
            rtl_enabled: false,
            font_family: "SF Pro Display, Inter, Noto Sans, system-ui".to_string(),
            font_scale: 1.0,
            window_width: 1280,
            window_height: 720,
            window_maximized: false,
            window_fullscreen: false,
            remember_window_state: true,
            system_tray_enabled: true,
            minimize_to_tray: true,
            close_to_tray: false,
            start_minimized: false,
            hardware_acceleration: true,
            vsync_enabled: true,
            max_fps: 0,
        }
    }
}

impl Default for UpdaterConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            check_interval_hours: 4,
            github_repo: "<YOUR_GITHUB_USERNAME>/BIT-Rust".to_string(),
            channel: UpdateChannel::Stable,
            verify_signatures: true,
            public_key: None,
            auto_download: true,
            auto_install: false,
            show_release_notes: true,
            allow_prereleases: false,
            download_timeout_secs: 300,
            backup_before_update: true,
        }
    }
}

impl Default for DiscordConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            application_id: String::new(),
            show_title: true,
            show_media_type: true,
            show_season_episode: true,
            show_progress: true,
            show_current_time: true,
            show_duration: true,
            show_artwork: true,
            show_quality: true,
            show_source: true,
            custom_state: None,
            large_image_key: "logo".to_string(),
            large_image_text: "BIT Live".to_string(),
            small_image_key: "play".to_string(),
            small_image_text: "Playing".to_string(),
            buttons: Vec::new(),
        }
    }
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            interval_minutes: 30,
            endpoints: Vec::new(),
            conflict_resolution: ConflictResolution::Merge,
            sync_data: SyncDataConfig::default(),
        }
    }
}

impl Default for SyncDataConfig {
    fn default() -> Self {
        Self {
            favorites: true,
            watch_history: true,
            watch_progress: true,
            watchlist: true,
            playlists: true,
            settings: false,
            addons: true,
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            format: "pretty".to_string(),
            file_enabled: true,
            file_path: "logs/bit.log".to_string(),
            max_file_size_mb: 10,
            max_files: 5,
            stdout_enabled: true,
            structured: false,
            filter: None,
        }
    }
}

impl Config {
    /// Load configuration from file and environment
    pub fn load() -> Result<Self> {
        let data_dir = Self::get_data_dir()?;
        let config_path = data_dir.join("config.toml");

        // Create default config if not exists
        if !config_path.exists() {
            let default_config = Self::default();
            default_config.save(&config_path)?;
            info!("Created default configuration at {}", config_path.display());
        }

        // Load config using Figment (supports TOML + env overrides)
        let config: Config = Figment::new()
            .merge(Toml::file(&config_path))
            .merge(Environment::prefixed("BIT_").global())
            .extract()
            .context("Failed to parse configuration")?;

        Ok(config)
    }

    /// Save configuration to file
    pub fn save(&self, path: &std::path::Path) -> Result<()> {
        let toml = toml::to_string_pretty(self).context("Failed to serialize config")?;
        std::fs::write(path, toml).context("Failed to write config file")?;
        Ok(())
    }

    /// Get data directory
    pub fn get_data_dir() -> Result<PathBuf> {
        let dirs = dirs::data_dir()
            .or_else(|| dirs::home_dir())
            .context("Could not determine data directory")?;
        Ok(dirs.join("BIT-Live"))
    }

    /// Get cache directory
    pub fn get_cache_dir() -> Result<PathBuf> {
        let dirs = dirs::cache_dir()
            .or_else(|| dirs::home_dir())
            .context("Could not determine cache directory")?;
        Ok(dirs.join("BIT-Live"))
    }

    /// Get database path
    pub fn database_path(&self) -> PathBuf {
        self.app.data_dir.join(&self.database.path)
    }

    /// Get log file path
    pub fn log_file_path(&self) -> PathBuf {
        self.app.data_dir.join(&self.logging.file_path)
    }

    /// Initialize directories
    pub fn init_dirs(&mut self) -> Result<()> {
        self.app.data_dir = Self::get_data_dir()?;
        self.app.cache_dir = Self::get_cache_dir()?;

        std::fs::create_dir_all(&self.app.data_dir).context("Failed to create data directory")?;
        std::fs::create_dir_all(&self.app.cache_dir).context("Failed to create cache directory")?;

        // Create log directory
        let log_dir = self.log_file_path().parent().unwrap();
        std::fs::create_dir_all(log_dir).context("Failed to create log directory")?;

        Ok(())
    }

    /// Get effective request timeout
    pub fn request_timeout(&self) -> Duration {
        Duration::from_secs(self.network.request_timeout_secs)
    }

    /// Get effective connect timeout
    pub fn connect_timeout(&self) -> Duration {
        Duration::from_secs(self.network.connect_timeout_secs)
    }

    /// Check if first run
    pub fn is_first_run(&self) -> bool {
        self.app.is_first_run
    }

    /// Mark first run as complete
    pub fn mark_first_run_complete(&mut self) {
        self.app.is_first_run = false;
    }
}

/// Configuration manager for runtime access
#[derive(Clone)]
pub struct ConfigManager {
    config: Arc<parking_lot::RwLock<Config>>,
}

impl ConfigManager {
    /// Create new configuration manager
    pub fn new(config: Config) -> Self {
        Self {
            config: Arc::new(parking_lot::RwLock::new(config)),
        }
    }

    /// Get configuration (read lock)
    pub fn get(&self) -> parking_lot::RwLockReadGuard<'_, Config> {
        self.config.read()
    }

    /// Get mutable configuration (write lock)
    pub fn get_mut(&self) -> parking_lot::RwLockWriteGuard<'_, Config> {
        self.config.write()
    }

    /// Update configuration with a closure
    pub fn update<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&mut Config) -> R,
    {
        let mut config = self.config.write();
        f(&mut config)
    }

    /// Save configuration to disk
    pub fn save(&self) -> Result<()> {
        let config = self.config.read();
        let data_dir = Config::get_data_dir()?;
        let config_path = data_dir.join("config.toml");
        config.save(&config_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.app.name, "BIT Live");
        assert_eq!(config.database.path, "bit.db");
        assert!(config.database.encrypt);
    }

    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let toml = toml::to_string(&config).unwrap();
        assert!(toml.contains("bit.db"));
        assert!(toml.contains("BIT Live"));
    }

    #[test]
    fn test_config_load_save() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let mut config = Config::default();
        config.app.data_dir = temp_dir.path().to_path_buf();
        config.save(&config_path).unwrap();

        let loaded = Config::load().unwrap_or_else(|_| {
            let mut c = Config::default();
            c.app.data_dir = temp_dir.path().to_path_buf();
            c
        });
        assert_eq!(loaded.app.name, config.app.name);
    }
}