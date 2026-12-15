//! Data models for BIT Live

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// User model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub stream_source_url: String,
    pub stream_addons: String, // JSON array
    pub realdebrid_key: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_login_at: Option<DateTime<Utc>>,
}

/// Favorite channel
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Favorite {
    pub id: Uuid,
    pub user_id: Uuid,
    pub channel_id: i64,
    pub created_at: DateTime<Utc>,
}

/// Watch history entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchHistory {
    pub id: Uuid,
    pub user_id: Uuid,
    pub channel_id: i64,
    pub watched_at: DateTime<Utc>,
}

/// Watch progress for movies/series
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchProgress {
    pub user_id: Uuid,
    pub media_type: String, // "movie" or "series"
    pub tmdb_id: i32,
    pub title: String,
    pub poster: Option<String>,
    pub season: i32,
    pub episode: i32,
    pub episode_title: Option<String>,
    pub current_time: f64, // seconds
    pub duration: f64,     // seconds
    pub updated_at: DateTime<Utc>,
}

/// Watchlist item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchlistItem {
    pub id: Uuid,
    pub user_id: Uuid,
    pub media_type: String, // "movie" or "series"
    pub tmdb_id: i32,
    pub title: String,
    pub poster: Option<String>,
    pub rating: f64, // 0-10
    pub created_at: DateTime<Utc>,
}

/// Playlist
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Playlist channel
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistChannel {
    pub id: Uuid,
    pub playlist_id: Uuid,
    pub channel_id: i64,
    pub position: i32,
    pub added_at: DateTime<Utc>,
}

/// Live TV Channel
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Channel {
    pub id: i64,
    pub name: String,
    pub stream_url: String,
    pub cover_image: Option<String>,
    pub category: Option<String>,
    pub tvg_id: Option<String>,
    pub group_title: Option<String>,
    pub language: Option<String>,
    pub country: Option<String>,
    pub is_nsfw: bool,
    pub quality: Option<String>,
    pub codec: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Channel {
    /// Get display category name
    pub fn category_name(&self) -> String {
        self.category
            .clone()
            .unwrap_or_else(|| "General".to_string())
    }

    /// Check if channel is likely working (has stream URL)
    pub fn has_stream(&self) -> bool {
        !self.stream_url.trim().is_empty()
    }

    /// Get quality label
    pub fn quality_label(&self) -> String {
        self.quality.clone().unwrap_or_else(|| "Auto".to_string())
    }
}

/// Channel category with icon
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelCategory {
    pub slug: String,
    pub name: String,
    pub icon: String,
    pub count: i64,
}

/// Addon manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddonManifest {
    pub id: Uuid,
    pub name: String,
    pub url: String,
    pub manifest_json: String,
    pub is_default: bool,
    pub enabled: bool,
    pub added_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_fetched_at: Option<DateTime<Utc>>,
}

impl AddonManifest {
    /// Parse manifest JSON
    pub fn parse_manifest(&self) -> Result<StremioManifest, serde_json::Error> {
        serde_json::from_str(&self.manifest_json)
    }
}

/// Stremio manifest structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioManifest {
    pub id: String,
    pub version: String,
    pub name: String,
    pub description: Option<String>,
    pub resources: Vec<String>,
    pub types: Vec<String>,
    pub id_prefixes: Option<Vec<String>>,
    pub catalogs: Option<Vec<StremioCatalog>>,
    pub behavior_hints: Option<StremioBehaviorHints>,
}

/// Stremio catalog
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioCatalog {
    pub type_: String,
    pub id: String,
    pub name: String,
    pub extra: Option<Vec<StremioExtra>>,
    pub genres: Option<Vec<String>>,

    #[serde(rename = "type")]
    pub type_field: Option<String>,
}

/// Stremio extra field
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioExtra {
    pub name: String,
    pub is_required: Option<bool>,
    pub options: Option<Vec<String>>,
    pub options_limit: Option<i32>,
}

/// Stremio behavior hints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioBehaviorHints {
    pub adult: Option<bool>,
    pub p2p: Option<bool>,
    pub configurable: Option<bool>,
    pub configuration_required: Option<bool>,
}

/// Addon catalog (cached)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddonCatalog {
    pub id: Uuid,
    pub addon_id: Uuid,
    pub type_: String,
    pub id_prefix: Option<String>,
    pub name: String,
    pub genre: Option<String>, // JSON array
    pub extra_json: Option<String>,
    pub cached_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

/// Addon meta (movie/series/channel metadata)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddonMeta {
    pub id: Uuid,
    pub addon_id: Uuid,
    pub content_type: String,
    pub content_id: String,
    pub name: String,
    pub poster: Option<String>,
    pub background: Option<String>,
    pub logo: Option<String>,
    pub description: Option<String>,
    pub release_info: Option<String>,
    pub imdb_id: Option<String>,
    pub tmdb_id: Option<i32>,
    pub tvdb_id: Option<i32>,
    pub genres: Option<String>, // JSON array
    pub cast: Option<String>,   // JSON array
    pub director: Option<String>,
    pub writer: Option<String>,
    pub runtime: Option<String>,
    pub year: Option<i32>,
    pub rating: Option<f64>,
    pub videos_json: Option<String>, // For series: seasons/episodes
    pub cached_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

impl AddonMeta {
    /// Parse genres JSON
    pub fn genres(&self) -> Vec<String> {
        self.genres
            .as_ref()
            .and_then(|g| serde_json::from_str(g).ok())
            .unwrap_or_default()
    }

    /// Parse cast JSON
    pub fn cast(&self) -> Vec<String> {
        self.cast
            .as_ref()
            .and_then(|c| serde_json::from_str(c).ok())
            .unwrap_or_default()
    }

    /// Parse videos JSON (seasons/episodes)
    pub fn videos(&self) -> Vec<AddonVideo> {
        self.videos_json
            .as_ref()
            .and_then(|v| serde_json::from_str(v).ok())
            .unwrap_or_default()
    }
}

/// Addon video (season/episode)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddonVideo {
    pub season: i32,
    pub episode: i32,
    pub title: String,
    pub overview: Option<String>,
    pub released: Option<String>,
    pub thumbnail: Option<String>,
}

/// Addon stream
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddonStream {
    pub id: Uuid,
    pub addon_id: Uuid,
    pub content_type: String,
    pub content_id: String,
    pub season: Option<i32>,
    pub episode: Option<i32>,
    pub title: Option<String>,
    pub url: String,
    pub quality: Option<String>,
    pub codec: Option<String>,
    pub bitrate: Option<i64>,
    pub size: Option<i64>,
    pub language: Option<String>,
    pub subtitles_json: Option<String>,
    pub behavior_hints_json: Option<String>,
    pub is_cached: bool,
    pub cached_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

impl AddonStream {
    /// Parse subtitles
    pub fn subtitles(&self) -> Vec<AddonSubtitle> {
        self.subtitles_json
            .as_ref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default()
    }

    /// Parse behavior hints
    pub fn behavior_hints(&self) -> Option<StremioBehaviorHints> {
        self.behavior_hints_json
            .as_ref()
            .and_then(|b| serde_json::from_str(b).ok())
    }
}

/// Addon subtitle
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddonSubtitle {
    pub id: Uuid,
    pub addon_id: Uuid,
    pub content_type: String,
    pub content_id: String,
    pub season: Option<i32>,
    pub episode: Option<i32>,
    pub language: String,
    pub url: String,
    pub hearing_impaired: bool,
    pub cached_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

/// TMDB Models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbMovie {
    pub id: i32,
    pub title: String,
    pub original_title: String,
    pub overview: String,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub release_date: Option<String>,
    pub vote_average: f64,
    pub vote_count: i32,
    pub popularity: f64,
    pub adult: bool,
    pub genre_ids: Vec<i32>,
    pub original_language: String,
    pub video: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbMovieDetail {
    #[serde(flatten)]
    pub base: TmdbMovie,
    pub belongs_to_collection: Option<TmdbCollection>,
    pub budget: i64,
    pub genres: Vec<TmdbGenre>,
    pub homepage: Option<String>,
    pub imdb_id: Option<String>,
    pub origin_country: Vec<String>,
    pub production_companies: Vec<TmdbCompany>,
    pub production_countries: Vec<TmdbCountry>,
    pub revenue: i64,
    pub runtime: Option<i32>,
    pub status: String,
    pub tagline: Option<String>,
    pub spoken_languages: Vec<TmdbLanguage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbSeries {
    pub id: i32,
    pub name: String,
    pub original_name: String,
    pub overview: String,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub first_air_date: Option<String>,
    pub vote_average: f64,
    pub vote_count: i32,
    pub popularity: f64,
    pub genre_ids: Vec<i32>,
    pub original_language: String,
    pub origin_country: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbSeriesDetail {
    #[serde(flatten)]
    pub base: TmdbSeries,
    pub created_by: Vec<TmdbCreator>,
    pub episode_run_time: Vec<i32>,
    pub genres: Vec<TmdbGenre>,
    pub homepage: Option<String>,
    pub in_production: bool,
    pub languages: Vec<String>,
    pub last_air_date: Option<String>,
    pub last_episode_to_air: Option<TmdbEpisode>,
    pub next_episode_to_air: Option<TmdbEpisode>,
    pub networks: Vec<TmdbNetwork>,
    pub number_of_episodes: i32,
    pub number_of_seasons: i32,
    pub production_companies: Vec<TmdbCompany>,
    pub production_countries: Vec<TmdbCountry>,
    pub seasons: Vec<TmdbSeason>,
    pub status: String,
    pub tagline: Option<String>,
    pub spoken_languages: Vec<TmdbLanguage>,
    pub episode_run_time: Vec<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbSeason {
    pub id: i32,
    pub season_number: i32,
    pub name: String,
    pub overview: String,
    pub poster_path: Option<String>,
    pub air_date: Option<String>,
    pub episode_count: i32,
    pub vote_average: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbEpisode {
    pub id: i32,
    pub season_number: i32,
    pub episode_number: i32,
    pub name: String,
    pub overview: String,
    pub still_path: Option<String>,
    pub air_date: Option<String>,
    pub vote_average: f64,
    pub vote_count: i32,
    pub runtime: Option<i32>,
    pub show_id: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbGenre {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbCollection {
    pub id: i32,
    pub name: String,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbCompany {
    pub id: i32,
    pub name: String,
    pub logo_path: Option<String>,
    pub origin_country: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbCountry {
    pub iso_3166_1: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbLanguage {
    pub iso_639_1: String,
    pub name: String,
    pub english_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbCreator {
    pub id: i32,
    pub name: String,
    pub credit_id: String,
    pub gender: Option<i32>,
    pub profile_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbNetwork {
    pub id: i32,
    pub name: String,
    pub logo_path: Option<String>,
    pub origin_country: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbSearchResult<T> {
    pub page: i32,
    pub results: Vec<T>,
    pub total_pages: i32,
    pub total_results: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbConfiguration {
    pub images: TmdbImages,
    pub change_keys: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmdbImages {
    pub base_url: String,
    pub secure_base_url: String,
    pub backdrop_sizes: Vec<String>,
    pub logo_sizes: Vec<String>,
    pub poster_sizes: Vec<String>,
    pub profile_sizes: Vec<String>,
    pub still_sizes: Vec<String>,
}

/// Real-Debrid Models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealDebridUser {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub points: i64,
    pub locale: String,
    pub avatar: String,
    pub type_: String,
    pub premium: i64,
    pub expiration: String,

    #[serde(rename = "type")]
    pub type_field: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealDebridTorrent {
    pub id: String,
    pub filename: String,
    pub original_filename: String,
    pub hash: String,
    pub bytes: i64,
    pub original_bytes: i64,
    pub host: String,
    pub split: i32,
    pub progress: f64,
    pub status: String,
    pub added: String,
    pub files: Vec<RealDebridFile>,
    pub links: Vec<String>,
    pub ended: Option<String>,
    pub speed: i64,
    pub seeders: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealDebridFile {
    pub id: i64,
    pub path: String,
    pub bytes: i64,
    pub selected: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealDebridUnrestrict {
    pub id: String,
    pub filename: String,
    pub filesize: i64,
    pub link: String,
    pub host: String,
    pub chunks: i32,
    pub crc: String,
    pub download: String,
    pub streaming: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealDebridTorrents {
    pub torrents: Vec<RealDebridTorrent>,
}

/// Sync Models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncState {
    pub user_id: Uuid,
    pub endpoint: String,
    pub data: SyncData,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SyncData {
    pub favorites: Vec<Favorite>,
    pub watch_history: Vec<WatchHistory>,
    pub watch_progress: Vec<WatchProgress>,
    pub watchlist: Vec<WatchlistItem>,
    pub playlists: Vec<Playlist>,
    pub playlist_channels: Vec<PlaylistChannel>,
    pub settings: HashMap<String, String>,
    pub addons: Vec<AddonManifest>,
    pub discord_config: Option<DiscordConfig>,
}

/// Discord Rich Presence config
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DiscordConfig {
    pub enabled: bool,
    pub application_id: String,
    pub show_title: bool,
    pub show_media_type: bool,
    pub show_season_episode: bool,
    pub show_progress: bool,
    pub show_current_time: bool,
    pub show_duration: bool,
    pub show_artwork: bool,
    pub show_quality: bool,
    pub show_source: bool,
    pub custom_state: Option<String>,
    pub large_image_key: String,
    pub large_image_text: String,
    pub small_image_key: String,
    pub small_image_text: String,
    pub buttons: Vec<DiscordButton>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordButton {
    pub label: String,
    pub url: String,
}

/// Player state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    pub media_type: String, // "live", "movie", "series"
    pub title: String,
    pub stream_url: String,
    pub current_time: f64,
    pub duration: f64,
    pub playing: bool,
    pub volume: f32,
    pub muted: bool,
    pub speed: f32,
    pub quality: Option<String>,
    pub selected_audio: Option<String>,
    pub selected_subtitle: Option<String>,
    pub available_qualities: Vec<String>,
    pub available_audio: Vec<AudioTrack>,
    pub available_subtitles: Vec<SubtitleTrack>,
    pub aspect_ratio: Option<String>,
    pub fullscreen: bool,
    pub pip: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioTrack {
    pub id: String,
    pub name: String,
    pub language: String,
    pub codec: String,
    pub channels: i32,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleTrack {
    pub id: String,
    pub name: String,
    pub language: String,
    pub codec: String,
    pub hearing_impaired: bool,
    pub selected: bool,
    pub external: bool,
}

/// UI Theme
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub mode: ThemeMode,
    pub accent_color: String,
    pub background: String,
    pub surface: String,
    pub surface_variant: String,
    pub primary: String,
    pub on_primary: String,
    pub secondary: String,
    pub on_secondary: String,
    pub outline: String,
    pub shadow: String,
    pub glass_bg: String,
    pub glass_border: String,
    pub glass_shadow: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

/// App State (for UI)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub user: Option<User>,
    pub current_page: String,
    pub sidebar_open: bool,
    pub player_open: bool,
    pub player_state: Option<PlayerState>,
    pub theme: Theme,
    pub language: String,
    pub notifications: Vec<Notification>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: Uuid,
    pub type_: String,
    pub title: String,
    pub message: String,
    pub read: bool,
    pub created_at: DateTime<Utc>,
}

/// Search result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub channels: Vec<Channel>,
    pub movies: Vec<TmdbMovie>,
    pub series: Vec<TmdbSeries>,
    pub addon_streams: Vec<AddonStream>,
}

/// Media item (unified for UI)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaItem {
    pub id: String,
    pub type_: MediaType,
    pub title: String,
    pub poster: Option<String>,
    pub backdrop: Option<String>,
    pub year: Option<i32>,
    pub rating: Option<f64>,
    pub genre: Vec<String>,
    pub description: Option<String>,
    pub tmdb_id: Option<i32>,
    pub addon_id: Option<Uuid>,
    pub stream_url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaType {
    Movie,
    Series,
    Live,
    Channel,
}

impl MediaItem {
    pub fn from_movie(movie: &TmdbMovieDetail) -> Self {
        Self {
            id: format!("movie_{}", movie.id),
            type_: MediaType::Movie,
            title: movie.title.clone(),
            poster: movie.poster_path.clone(),
            backdrop: movie.backdrop_path.clone(),
            year: movie
                .release_date
                .as_ref()
                .and_then(|d| d.split('-').next())
                .and_then(|y| y.parse().ok()),
            rating: Some(movie.vote_average),
            genre: movie.genres.iter().map(|g| g.name.clone()).collect(),
            description: Some(movie.overview.clone()),
            tmdb_id: Some(movie.id),
            addon_id: None,
            stream_url: None,
        }
    }

    pub fn from_series(series: &TmdbSeriesDetail) -> Self {
        Self {
            id: format!("series_{}", series.id),
            type_: MediaType::Series,
            title: series.name.clone(),
            poster: series.poster_path.clone(),
            backdrop: series.backdrop_path.clone(),
            year: series
                .first_air_date
                .as_ref()
                .and_then(|d| d.split('-').next())
                .and_then(|y| y.parse().ok()),
            rating: Some(series.vote_average),
            genre: series.genres.iter().map(|g| g.name.clone()).collect(),
            description: Some(series.overview.clone()),
            tmdb_id: Some(series.id),
            addon_id: None,
            stream_url: None,
        }
    }

    pub fn from_channel(channel: &Channel) -> Self {
        Self {
            id: format!("channel_{}", channel.id),
            type_: MediaType::Channel,
            title: channel.name.clone(),
            poster: channel.cover_image.clone(),
            backdrop: None,
            year: None,
            rating: None,
            genre: vec![channel.category_name()],
            description: None,
            tmdb_id: None,
            addon_id: None,
            stream_url: Some(channel.stream_url.clone()),
        }
    }
}

/// Settings categories for UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsCategory {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub sections: Vec<SettingsSection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsSection {
    pub id: String,
    pub name: String,
    pub items: Vec<SettingsItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsItem {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub type_: SettingsItemType,
    pub value: serde_json::Value,
    pub options: Option<Vec<SettingsOption>>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub requires_restart: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingsItemType {
    Bool,
    String,
    Int,
    Float,
    Select,
    MultiSelect,
    Color,
    File,
    Directory,
    Password,
    Action,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsOption {
    pub value: serde_json::Value,
    pub label: String,
}

/// Default categories
pub fn default_categories() -> Vec<ChannelCategory> {
    vec![
        ChannelCategory {
            slug: "all".to_string(),
            name: "All".to_string(),
            icon: "grid".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "sports".to_string(),
            name: "Sports".to_string(),
            icon: "futbol".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "news".to_string(),
            name: "News".to_string(),
            icon: "newspaper".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "movies".to_string(),
            name: "Movies".to_string(),
            icon: "film".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "series".to_string(),
            name: "Series".to_string(),
            icon: "tv".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "kids".to_string(),
            name: "Kids".to_string(),
            icon: "child".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "documentary".to_string(),
            name: "Documentary".to_string(),
            icon: "globe".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "religious".to_string(),
            name: "Religious".to_string(),
            icon: "mosque".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "educational".to_string(),
            name: "Educational".to_string(),
            icon: "graduation-cap".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "entertainment".to_string(),
            name: "Entertainment".to_string(),
            icon: "sparkles".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "general".to_string(),
            name: "General".to_string(),
            icon: "tv".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "music".to_string(),
            name: "Music".to_string(),
            icon: "music".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "science".to_string(),
            name: "Science".to_string(),
            icon: "atom".to_string(),
            count: 0,
        },
        ChannelCategory {
            slug: "shopping".to_string(),
            name: "Shopping".to_string(),
            icon: "shopping-bag".to_string(),
            count: 0,
        },
    ]
}

/// Default languages
pub fn default_languages() -> Vec<(String, String)> {
    vec![
        ("ar".to_string(), "Arabic".to_string()),
        ("en".to_string(), "English".to_string()),
        ("fr".to_string(), "French".to_string()),
        ("es".to_string(), "Spanish".to_string()),
        ("de".to_string(), "German".to_string()),
        ("tr".to_string(), "Turkish".to_string()),
        ("it".to_string(), "Italian".to_string()),
        ("pt".to_string(), "Portuguese".to_string()),
        ("ru".to_string(), "Russian".to_string()),
        ("hi".to_string(), "Hindi".to_string()),
        ("zh".to_string(), "Chinese".to_string()),
        ("ja".to_string(), "Japanese".to_string()),
        ("ko".to_string(), "Korean".to_string()),
    ]
}

/// Default countries
pub fn default_countries() -> Vec<(String, String)> {
    vec![
        ("SA".to_string(), "Saudi Arabia".to_string()),
        ("AE".to_string(), "UAE".to_string()),
        ("EG".to_string(), "Egypt".to_string()),
        ("MA".to_string(), "Morocco".to_string()),
        ("DZ".to_string(), "Algeria".to_string()),
        ("TN".to_string(), "Tunisia".to_string()),
        ("JO".to_string(), "Jordan".to_string()),
        ("LB".to_string(), "Lebanon".to_string()),
        ("QA".to_string(), "Qatar".to_string()),
        ("KW".to_string(), "Kuwait".to_string()),
        ("BH".to_string(), "Bahrain".to_string()),
        ("OM".to_string(), "Oman".to_string()),
        ("US".to_string(), "United States".to_string()),
        ("GB".to_string(), "United Kingdom".to_string()),
        ("FR".to_string(), "France".to_string()),
        ("DE".to_string(), "Germany".to_string()),
        ("TR".to_string(), "Turkey".to_string()),
        ("IN".to_string(), "India".to_string()),
    ]
}
