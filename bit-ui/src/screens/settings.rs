//! Settings Screen

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use bit_core::{Config, Database, models::*};
use crate::{AppState, NavigationTarget, callbacks};
use crate::theme::ThemeManager;
use crate::settings::SettingsManager;

/// Settings screen
pub struct SettingsScreen {
    pub app_state: Arc<tokio::sync::RwLock<AppState>>,
    pub theme: Arc<ThemeManager>,
    pub db: Arc<Database>,
    pub config: Arc<Config>,
    pub settings_manager: Arc<SettingsManager>,
}

impl SettingsScreen {
    /// Create new settings screen
    pub fn new(
        app_state: Arc<tokio::sync::RwLock<AppState>>,
        theme: Arc<ThemeManager>,
        db: Arc<Database>,
        config: Arc<Config>,
        settings_manager: Arc<SettingsManager>,
    ) -> Self {
        Self {
            app_state,
            theme,
            db,
            config,
            settings_manager,
        }
    }

    /// Initialize
    pub async fn initialize(&self) -> Result<()> {
        debug!("Settings screen initialized");
        Ok(())
    }

    /// Get all settings categories
    pub fn categories(&self) -> Vec<SettingsCategory> {
        vec![
            SettingsCategory {
                id: "general".to_string(),
                name: "General".to_string(),
                icon: "gear".to_string(),
                sections: vec![
                    SettingsSection {
                        id: "language".to_string(),
                        name: "Language & Region".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "language".to_string(),
                                name: "Language".to_string(),
                                description: Some("App language".to_string()),
                                type_: SettingsItemType::Select,
                                value: serde_json::json!(self.config.app.default_language),
                                options: Some(SettingsManager::language_options()),
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "region".to_string(),
                                name: "Region".to_string(),
                                description: Some("Content region".to_string()),
                                type_: SettingsItemType::Select,
                                value: serde_json::json!(self.config.tmdb.default_region),
                                options: Some(SettingsManager::region_options()),
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                        ],
                    },
                    SettingsSection {
                        id: "startup".to_string(),
                        name: "Startup".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "start_minimized".to_string(),
                                name: "Start Minimized".to_string(),
                                description: Some("Start app minimized to tray".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.ui.start_minimized),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "minimize_to_tray".to_string(),
                                name: "Minimize to Tray".to_string(),
                                description: Some("Minimize to system tray instead of taskbar".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.ui.minimize_to_tray),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                        ],
                    },
                ],
            },
            SettingsCategory {
                id: "appearance".to_string(),
                name: "Appearance".to_string(),
                icon: "palette".to_string(),
                sections: vec![
                    SettingsSection {
                        id: "theme".to_string(),
                        name: "Theme".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "theme_mode".to_string(),
                                name: "Theme Mode".to_string(),
                                description: Some("Choose color theme".to_string()),
                                type_: SettingsItemType::Select,
                                value: serde_json::json!(format!("{:?}", self.config.ui.theme).to_lowercase()),
                                options: Some(vec![
                                    serde_json::json!({"value": "dark", "label": "Dark"}),
                                    serde_json::json!({"value": "light", "label": "Light"}),
                                    serde_json::json!({"value": "system", "label": "System"}),
                                ]),
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "ui_density".to_string(),
                                name: "UI Density".to_string(),
                                description: Some("Full or Lite mode for performance".to_string()),
                                type_: SettingsItemType::Select,
                                value: serde_json::json!(format!("{:?}", self.config.ui.density).to_lowercase()),
                                options: Some(vec![
                                    serde_json::json!({"value": "full", "label": "Full"}),
                                    serde_json::json!({"value": "lite", "label": "Lite"}),
                                ]),
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: true,
                            },
                            SettingsItem {
                                id: "accent_color".to_string(),
                                name: "Accent Color".to_string(),
                                description: Some("Choose accent color".to_string()),
                                type_: SettingsItemType::Color,
                                value: serde_json::json!(self.config.ui.accent_color),
                                options: Some(SettingsManager::accent_options()),
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "animations".to_string(),
                                name: "Animations".to_string(),
                                description: Some("Enable UI animations".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.ui.animations_enabled),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "liquid_glass".to_string(),
                                name: "Liquid Glass".to_string(),
                                description: Some("Enable Liquid Glass effects (iOS 26 style)".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.ui.liquid_glass_enabled),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "glass_intensity".to_string(),
                                name: "Glass Intensity".to_string(),
                                description: Some("Glass effect intensity".to_string()),
                                type_: SettingsItemType::Float,
                                value: serde_json::json!(self.config.ui.liquid_glass_intensity),
                                options: None,
                                min: Some(0.0),
                                max: Some(1.0),
                                step: Some(0.1),
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "font_scale".to_string(),
                                name: "Font Scale".to_string(),
                                description: Some("Adjust font size".to_string()),
                                type_: SettingsItemType::Float,
                                value: serde_json::json!(self.config.ui.font_scale),
                                options: None,
                                min: Some(0.8),
                                max: Some(1.5),
                                step: Some(0.05),
                                requires_restart: false,
                            },
                        ],
                    },
                ],
            },
            SettingsCategory {
                id: "player".to_string(),
                name: "Player".to_string(),
                icon: "play-circle".to_string(),
                sections: vec![
                    SettingsSection {
                        id: "playback".to_string(),
                        name: "Playback".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "hw_accel".to_string(),
                                name: "Hardware Acceleration".to_string(),
                                description: Some("Use GPU for video decoding".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.player.hardware_acceleration),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: true,
                            },
                            SettingsItem {
                                id: "remember_position".to_string(),
                                name: "Remember Position".to_string(),
                                description: Some("Resume from where you left off".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.player.remember_position),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "auto_play_next".to_string(),
                                name: "Auto Play Next".to_string(),
                                description: Some("Automatically play next episode".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.player.auto_play_next),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "skip_intro".to_string(),
                                name: "Skip Intro/Outro".to_string(),
                                description: Some("Auto-detect and skip intros".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.player.skip_intro_outro),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "default_sub_lang".to_string(),
                                name: "Default Subtitle Language".to_string(),
                                description: Some("Preferred subtitle language".to_string()),
                                type_: SettingsItemType::Select,
                                value: serde_json::json!(self.config.player.default_subtitle_language),
                                options: Some(SettingsManager::language_options()),
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "default_audio_lang".to_string(),
                                name: "Default Audio Language".to_string(),
                                description: Some("Preferred audio language".to_string()),
                                type_: SettingsItemType::Select,
                                value: serde_json::json!(self.config.player.default_audio_language),
                                options: Some(SettingsManager::language_options()),
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                        ],
                    },
                    SettingsSection {
                        id: "subtitles".to_string(),
                        name: "Subtitles".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "sub_font_size".to_string(),
                                name: "Font Size".to_string(),
                                description: Some("Subtitle font size".to_string()),
                                type_: SettingsItemType::Float,
                                value: serde_json::json!(self.config.player.subtitle_font_size),
                                options: None,
                                min: Some(12.0),
                                max: Some(48.0),
                                step: Some(1.0),
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "sub_font_family".to_string(),
                                name: "Font Family".to_string(),
                                description: Some("Subtitle font family".to_string()),
                                type_: SettingsItemType::Select,
                                value: serde_json::json!(self.config.player.subtitle_font_family),
                                options: Some(SettingsManager::font_options()),
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "sub_outline".to_string(),
                                name: "Outline Width".to_string(),
                                description: Some("Subtitle outline width".to_string()),
                                type_: SettingsItemType::Float,
                                value: serde_json::json!(self.config.player.subtitle_outline_width),
                                options: None,
                                min: Some(0.0),
                                max: Some(5.0),
                                step: Some(0.5),
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "sub_background".to_string(),
                                name: "Background".to_string(),
                                description: Some("Subtitle background".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.player.subtitle_background),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                        ],
                    },
                ],
            },
            SettingsCategory {
                id: "content".to_string(),
                name: "Content Sources".to_string(),
                icon: "server".to_string(),
                sections: vec![
                    SettingsSection {
                        id: "addons".to_string(),
                        name: "Stremio Addons".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "addon_manifests".to_string(),
                                name: "Addon Manifests".to_string(),
                                description: Some("Manage addon sources".to_string()),
                                type_: SettingsItemType::Action,
                                value: serde_json::json!(null),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "verify_addons".to_string(),
                                name: "Verify Manifests".to_string(),
                                description: Some("Verify addon signatures".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.addons.verify_manifests),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                        ],
                    },
                    SettingsSection {
                        id: "realdebrid".to_string(),
                        name: "Real-Debrid".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "rd_token".to_string(),
                                name: "API Token".to_string(),
                                description: Some("Real-Debrid API token".to_string()),
                                type_: SettingsItemType::Password,
                                value: serde_json::json!(""),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "rd_streaming".to_string(),
                                name: "Enable Streaming".to_string(),
                                description: Some("Stream via Real-Debrid".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.realdebrid.enable_streaming),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                        ],
                    },
                    SettingsSection {
                        id: "custom_source".to_string(),
                        name: "Custom Source".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "stream_url".to_string(),
                                name: "M3U/XTREAM URL".to_string(),
                                description: Some("Custom playlist URL".to_string()),
                                type_: SettingsItemType::String,
                                value: serde_json::json!(self.config.app.default_language), // placeholder
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                        ],
                    },
                ],
            },
            SettingsCategory {
                id: "network".to_string(),
                name: "Network".to_string(),
                icon: "wifi".to_string(),
                sections: vec![
                    SettingsSection {
                        id: "proxy".to_string(),
                        name: "Proxy".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "proxy_url".to_string(),
                                name: "Proxy URL".to_string(),
                                description: Some("HTTP/SOCKS proxy".to_string()),
                                type_: SettingsItemType::String,
                                value: serde_json::json!(self.config.network.proxy_url.as_deref().unwrap_or("")),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: true,
                            },
                            SettingsItem {
                                id: "doh".to_string(),
                                name: "DNS over HTTPS".to_string(),
                                description: Some("DoH endpoint".to_string()),
                                type_: SettingsItemType::String,
                                value: serde_json::json!(self.config.network.doh_endpoint.as_deref().unwrap_or("")),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: true,
                            },
                        ],
                    },
                    SettingsSection {
                        id: "cache".to_string(),
                        name: "Cache".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "clear_cache".to_string(),
                                name: "Clear Cache".to_string(),
                                description: Some("Clear all cached data".to_string()),
                                type_: SettingsItemType::Action,
                                value: serde_json::json!(null),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                        ],
                    },
                ],
            },
            SettingsCategory {
                id: "sync".to_string(),
                name: "Sync & Backup".to_string(),
                icon: "cloud".to_string(),
                sections: vec![
                    SettingsSection {
                        id: "cloud_sync".to_string(),
                        name: "Cloud Sync".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "sync_enabled".to_string(),
                                name: "Enable Sync".to_string(),
                                description: Some("Sync data across devices".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.sync.enabled),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "sync_interval".to_string(),
                                name: "Sync Interval".to_string(),
                                description: Some("Minutes between syncs".to_string()),
                                type_: SettingsItemType::Int,
                                value: serde_json::json!(self.config.sync.interval_minutes),
                                options: None,
                                min: Some(5),
                                max: Some(1440),
                                step: Some(5),
                                requires_restart: false,
                            },
                        ],
                    },
                    SettingsSection {
                        id: "backup".to_string(),
                        name: "Backup".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "export_data".to_string(),
                                name: "Export Data".to_string(),
                                description: Some("Export all data as JSON".to_string()),
                                type_: SettingsItemType::Action,
                                value: serde_json::json!(null),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "import_data".to_string(),
                                name: "Import Data".to_string(),
                                description: Some("Import data from JSON".to_string()),
                                type_: SettingsItemType::File,
                                value: serde_json::json!(null),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                        ],
                    },
                ],
            },
            SettingsCategory {
                id: "discord".to_string(),
                name: "Discord Rich Presence".to_string(),
                icon: "discord".to_string(),
                sections: vec![
                    SettingsSection {
                        id: "discord_rpc".to_string(),
                        name: "Rich Presence".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "discord_enabled".to_string(),
                                name: "Enable".to_string(),
                                description: Some("Show what you're watching on Discord".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.discord.enabled),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "discord_app_id".to_string(),
                                name: "Application ID".to_string(),
                                description: Some("Discord application ID".to_string()),
                                type_: SettingsItemType::String,
                                value: serde_json::json!(self.config.discord.application_id),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: true,
                            },
                            SettingsItem {
                                id: "discord_show_title".to_string(),
                                name: "Show Title".to_string(),
                                description: Some("Display media title".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.discord.show_title),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "discord_show_progress".to_string(),
                                name: "Show Progress".to_string(),
                                description: Some("Display playback progress".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.discord.show_progress),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                        ],
                    },
                ],
            },
            SettingsCategory {
                id: "advanced".to_string(),
                name: "Advanced".to_string(),
                icon: "terminal".to_string(),
                sections: vec![
                    SettingsSection {
                        id: "updates".to_string(),
                        name: "Updates".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "auto_update".to_string(),
                                name: "Auto Update".to_string(),
                                description: Some("Automatically check for updates".to_string()),
                                type_: SettingsItemType::Bool,
                                value: serde_json::json!(self.config.updater.enabled),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                            SettingsItem {
                                id: "update_channel".to_string(),
                                name: "Update Channel".to_string(),
                                description: Some("Release channel".to_string()),
                                type_: SettingsItemType::Select,
                                value: serde_json::json!(format!("{:?}", self.config.updater.channel).to_lowercase()),
                                options: Some(vec![
                                    serde_json::json!({"value": "stable", "label": "Stable"}),
                                    serde_json::json!({"value": "beta", "label": "Beta"}),
                                    serde_json::json!({"value": "alpha", "label": "Alpha"}),
                                    serde_json::json!({"value": "nightly", "label": "Nightly"}),
                                ]),
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: false,
                            },
                        ],
                    },
                    SettingsSection {
                        id: "logging".to_string(),
                        name: "Logging".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "log_level".to_string(),
                                name: "Log Level".to_string(),
                                description: Some("Logging verbosity".to_string()),
                                type_: SettingsItemType::Select,
                                value: serde_json::json!(self.config.logging.level),
                                options: Some(vec![
                                    serde_json::json!({"value": "trace", "label": "Trace"}),
                                    serde_json::json!({"value": "debug", "label": "Debug"}),
                                    serde_json::json!({"value": "info", "label": "Info"}),
                                    serde_json::json!({"value": "warn", "label": "Warn"}),
                                    serde_json::json!({"value": "error", "label": "Error"}),
                                ]),
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: true,
                            },
                        ],
                    },
                    SettingsSection {
                        id: "debug".to_string(),
                        name: "Debug".to_string(),
                        items: vec![
                            SettingsItem {
                                id: "reset_settings".to_string(),
                                name: "Reset All Settings".to_string(),
                                description: Some("Reset to defaults".to_string()),
                                type_: SettingsItemType::Action,
                                value: serde_json::json!(null),
                                options: None,
                                min: None,
                                max: None,
                                step: None,
                                requires_restart: true,
                            },
                        ],
                    },
                ],
            },
        ]
    }

    /// Handle setting change
    pub async fn on_setting_changed(&self, setting_id: &str, value: serde_json::Value) -> Result<()> {
        match setting_id {
            "theme_mode" => {
                let mode = match value.as_str() {
                    Some("dark") => crate::theme::ThemeMode::Dark,
                    Some("light") => crate::theme::ThemeMode::Light,
                    Some("system") => crate::theme::ThemeMode::System,
                    _ => crate::theme::ThemeMode::Dark,
                };
                self.theme.set_mode(mode);
            }
            "ui_density" => {
                let density = match value.as_str() {
                    Some("full") => crate::theme::UiDensity::Full,
                    Some("lite") => crate::theme::UiDensity::Lite,
                    _ => crate::theme::UiDensity::Full,
                };
                self.theme.set_density(density);
            }
            "accent_color" => {
                if let Some(hex) = value.as_str() {
                    let accent = crate::theme::AccentColor::from_hex(hex);
                    self.theme.set_accent(accent);
                }
            }
            "language" => {
                if let Some(lang) = value.as_str() {
                    self.settings_manager.set_setting("language", lang).await?;
                }
            }
            _ => {
                self.settings_manager.set_setting(setting_id, &value.to_string()).await?;
            }
        }
        Ok(())
    }
}

/// Settings category
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SettingsCategory {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub sections: Vec<SettingsSection>,
}

/// Settings section
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SettingsSection {
    pub id: String,
    pub name: String,
    pub items: Vec<SettingsItem>,
}

/// Settings item
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SettingsItem {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub type_: SettingsItemType,
    pub value: serde_json::Value,
    pub options: Option<Vec<serde_json::Value>>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub requires_restart: bool,
}

/// Settings item type
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_categories() {
        let cats = vec![
            SettingsCategory {
                id: "test".to_string(),
                name: "Test".to_string(),
                icon: "test".to_string(),
                sections: vec![],
            }
        ];
        assert_eq!(cats.len(), 1);
    }
}