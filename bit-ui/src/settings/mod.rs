//! Settings Manager

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use bit_core::{Config, Database};

/// Settings manager for handling user preferences
pub struct SettingsManager {
    pub config: Arc<tokio::sync::RwLock<Config>>,
    pub db: Arc<Database>,
    pub theme: Arc<ThemeManager>,
}

impl SettingsManager {
    /// Create new settings manager
    pub fn new(config: Config, db: Arc<Database>) -> Self {
        let theme = Arc::new(ThemeManager::new(bit_ui::theme::Theme::dark()));
        Self {
            config: Arc::new(tokio::sync::RwLock::new(config)),
            db,
            theme,
        }
    }

    /// Get setting value
    pub async fn get_setting(&self, key: &str) -> Result<Option<String>> {
        // Try user settings first, then global
        // Simplified for now
        Ok(None)
    }

    /// Set setting value
    pub async fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        // Save to database
        // Update config if needed
        debug!("Setting {} = {}", key, value);
        Ok(())
    }

    /// Remove setting
    pub async fn remove_setting(&self, key: &str) -> Result<()> {
        debug!("Removing setting {}", key);
        Ok(())
    }

    /// Get all settings
    pub async fn get_all_settings(&self) -> Result<Vec<(String, String)>> {
        Ok(vec![])
    }

    /// Language options
    pub fn language_options() -> Vec<serde_json::Value> {
        vec![
            serde_json::json!({"value": "en", "label": "English"}),
            serde_json::json!({"value": "ar", "label": "العربية"}),
            serde_json::json!({"value": "fr", "label": "Français"}),
            serde_json::json!({"value": "es", "label": "Español"}),
            serde_json::json!({"value": "de", "label": "Deutsch"}),
            serde_json::json!({"value": "it", "label": "Italiano"}),
            serde_json::json!({"value": "pt", "label": "Português"}),
            serde_json::json!({"value": "ru", "label": "Русский"}),
            serde_json::json!({"value": "tr", "label": "Türkçe"}),
            serde_json::json!({"value": "hi", "label": "हिन्दी"}),
            serde_json::json!({"value": "zh", "label": "中文"}),
            serde_json::json!({"value": "ja", "label": "日本語"}),
            serde_json::json!({"value": "ko", "label": "한국어"}),
        ]
    }

    /// Region options
    pub fn region_options() -> Vec<serde_json::Value> {
        vec![
            serde_json::json!({"value": "US", "label": "United States"}),
            serde_json::json!({"value": "SA", "label": "Saudi Arabia"}),
            serde_json::json!({"value": "AE", "label": "UAE"}),
            serde_json::json!({"value": "EG", "label": "Egypt"}),
            serde_json::json!({"value": "GB", "label": "United Kingdom"}),
            serde_json::json!({"value": "FR", "label": "France"}),
            serde_json::json!({"value": "DE", "label": "Germany"}),
            serde_json::json!({"value": "IN", "label": "India"}),
            serde_json::json!({"value": "TR", "label": "Turkey"}),
        ]
    }

    /// Accent color options
    pub fn accent_options() -> Vec<serde_json::Value> {
        vec![
            serde_json::json!({"value": "#00d4ff", "label": "Cyan", "name": "Cyan"}),
            serde_json::json!({"value": "#007aff", "label": "Blue", "name": "Blue"}),
            serde_json::json!({"value": "#af52de", "label": "Purple", "name": "Purple"}),
            serde_json::json!({"value": "#ff2d92", "label": "Pink", "name": "Pink"}),
            serde_json::json!({"value": "#ff3b30", "label": "Red", "name": "Red"}),
            serde_json::json!({"value": "#ff9f0a", "label": "Orange", "name": "Orange"}),
            serde_json::json!({"value": "#ffcc00", "label": "Yellow", "name": "Yellow"}),
            serde_json::json!({"value": "#34c759", "label": "Green", "name": "Green"}),
            serde_json::json!({"value": "#00c7be", "label": "Mint", "name": "Mint"}),
        ]
    }

    /// Font options
    pub fn font_options() -> Vec<serde_json::Value> {
        vec![
            serde_json::json!({"value": "Noto Sans", "label": "Noto Sans"}),
            serde_json::json!({"value": "Inter", "label": "Inter"}),
            serde_json::json!({"value": "SF Pro Display", "label": "SF Pro Display"}),
            serde_json::json!({"value": "Roboto", "label": "Roboto"}),
            serde_json::json!({"value": "Open Sans", "label": "Open Sans"}),
            serde_json::json!({"value": "Lato", "label": "Lato"}),
            serde_json::json!({"value": "Poppins", "label": "Poppins"}),
            serde_json::json!({"value": "Cairo", "label": "Cairo (Arabic)"}),
            serde_json::json!({"value": "Tajawal", "label": "Tajawal (Arabic)"}),
        ]
    }

    /// Reset all settings
    pub async fn reset_all(&self) -> Result<()> {
        // Reset config to defaults
        // Clear database settings
        debug!("Resetting all settings");
        Ok(())
    }

    /// Export settings as JSON
    pub async fn export_settings(&self) -> Result<String> {
        let config = self.config.read().await;
        let json = serde_json::to_string_pretty(&*config)?;
        Ok(json)
    }

    /// Import settings from JSON
    pub async fn import_settings(&self, json: &str) -> Result<()> {
        let config: Config = serde_json::from_str(json)?;
        *self.config.write().await = config;
        debug!("Settings imported");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_options() {
        let options = SettingsManager::language_options();
        assert!(!options.is_empty());
        assert!(options.iter().any(|o| o["value"] == "en"));
        assert!(options.iter().any(|o| o["value"] == "ar"));
    }

    #[test]
    fn test_accent_options() {
        let options = SettingsManager::accent_options();
        assert!(!options.is_empty());
    }
}
