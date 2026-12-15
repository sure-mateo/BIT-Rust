//! Discord Rich Presence Integration
//!
//! Provides Discord Rich Presence support with full customization.

use std::marker::PhantomData;
use std::sync::Arc;
use std::time::Duration;

#[cfg(feature = "discord-rich-presence")]
use discord_rich_presence::{DiscordIpc, DiscordIpcClient, activity};

#[cfg(not(feature = "discord-rich-presence"))]
mod activity_stub {
    pub struct Activity;
    pub struct Timestamps;
    pub struct Assets;
    pub struct Button;
}

#[cfg(not(feature = "discord-rich-presence"))]
pub type DiscordIpc = ();

#[cfg(not(feature = "discord-rich-presence"))]
pub type DiscordIpcClient = ();

use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

use crate::config::DiscordConfig;
use crate::database::Database;
use crate::error::{Error, Result};
use crate::models::{DiscordButton, PlayerState};

/// Discord Rich Presence manager
#[cfg(feature = "discord-rich-presence")]
pub struct DiscordRichPresence {
    client: Arc<RwLock<Option<DiscordIpcClient>>>,
    config: Arc<DiscordConfig>,
    db: Arc<Database>,
    current_state: Arc<RwLock<Option<PlayerState>>>,
    connected: Arc<RwLock<bool>>,
}

#[cfg(not(feature = "discord-rich-presence"))]
pub struct DiscordRichPresence {
    config: Arc<DiscordConfig>,
    _phantom: PhantomData<()>,
}

#[cfg(feature = "discord-rich-presence")]
impl DiscordRichPresence {
    /// Create new Discord Rich Presence manager
    pub fn new(config: DiscordConfig, db: Arc<Database>) -> Self {
        Self {
            client: Arc::new(RwLock::new(None)),
            config: Arc::new(config),
            db,
            current_state: Arc::new(RwLock::new(None)),
            connected: Arc::new(RwLock::new(false)),
        }
    }

    /// Initialize and connect to Discord
    pub async fn initialize(&self, user_id: uuid::Uuid) -> Result<()> {
        if !self.config.enabled {
            return Ok(());
        }

        if self.config.application_id.is_empty() {
            return Err(Error::Discord(
                "Discord application ID not configured".to_string(),
            ));
        }

        // Load saved config from database
        if let Some(saved_config) = self.db.get_discord_config(user_id).await? {
            *self.config.as_ref() = saved_config;
        }

        self.connect().await
    }

    /// Connect to Discord IPC
    async fn connect(&self) -> Result<()> {
        if *self.connected.read().await {
            return Ok(());
        }

        let client = DiscordIpcClient::new(&self.config.application_id)
            .context("Failed to create Discord IPC client")?;

        client.connect().context("Failed to connect to Discord")?;

        *self.client.write().await = Some(client);
        *self.connected.write().await = true;

        info!("Discord Rich Presence connected");
        Ok(())
    }

    /// Disconnect from Discord
    pub async fn disconnect(&self) {
        if let Some(mut client) = self.client.write().await.take() {
            let _ = client.close();
        }
        *self.connected.write().await = false;
        info!("Discord Rich Presence disconnected");
    }

    /// Update presence with player state
    pub async fn update_presence(&self, state: PlayerState) -> Result<()> {
        if !self.config.enabled || !self.config.show_title {
            self.clear_presence().await?;
            return Ok(());
        }

        *self.current_state.write().await = Some(state.clone());

        if !*self.connected.read().await {
            return Ok(());
        }

        let activity = self.build_activity(&state).await?;

        if let Some(client) = self.client.write().await.as_mut() {
            client
                .set_activity(activity)
                .context("Failed to set Discord activity")?;
        }

        Ok(())
    }

    /// Clear presence
    pub async fn clear_presence(&self) -> Result<()> {
        *self.current_state.write().await = None;

        if !*self.connected.read().await {
            return Ok(());
        }

        if let Some(client) = self.client.write().await.as_mut() {
            client
                .clear_activity()
                .context("Failed to clear Discord activity")?;
        }

        Ok(())
    }

    /// Build Discord activity from player state
    async fn build_activity(&self, state: &PlayerState) -> Result<activity::Activity> {
        let mut act = activity::Activity::new()
            .state(self.build_state_text(state))
            .details(self.build_details_text(state));

        // Timestamps
        if state.playing && state.duration > 0.0 {
            let start = chrono::Utc::now() - chrono::Duration::seconds(state.current_time as i64);
            let end = start + chrono::Duration::seconds(state.duration as i64);
            act = act.timestamps(
                activity::Timestamps::new()
                    .start(start.timestamp() as i64)
                    .end(end.timestamp() as i64),
            );
        } else if state.playing {
            let start = chrono::Utc::now() - chrono::Duration::seconds(state.current_time as i64);
            act = act.timestamps(activity::Timestamps::new().start(start.timestamp() as i64));
        }

        // Assets
        act = act.assets(
            activity::Assets::new()
                .large_image(&self.config.large_image_key)
                .large_text(&self.config.large_image_text)
                .small_image(&self.config.small_image_key)
                .small_text(&self.config.small_image_text),
        );

        // Buttons (max 2)
        if self.config.buttons.len() >= 1 {
            act = act.buttons(vec![activity::Button::new(
                &self.config.buttons[0].label,
                &self.config.buttons[0].url,
            )]);
        }
        if self.config.buttons.len() >= 2 {
            if let Some(btns) = act.buttons.as_mut() {
                btns.push(activity::Button::new(
                    &self.config.buttons[1].label,
                    &self.config.buttons[1].url,
                ));
            }
        }

        Ok(act)
    }

    /// Build state text (shown under details)
    fn build_state_text(&self, state: &PlayerState) -> String {
        let mut parts = Vec::new();

        if self.config.show_media_type {
            let media_type = match state.media_type.as_str() {
                "movie" => "🎬 Movie",
                "series" => "📺 Series",
                "live" => "📡 Live TV",
                _ => "▶️ Playing",
            };
            parts.push(media_type.to_string());
        }

        if self.config.show_quality {
            if let Some(q) = &state.quality {
                parts.push(format!("📊 {}", q));
            }
        }

        if self.config.show_source {
            // Would need source info in state
        }

        parts.join(" • ")
    }

    /// Build details text (main line)
    fn build_details_text(&self, state: &PlayerState) -> String {
        let mut parts = Vec::new();

        if self.config.show_title {
            parts.push(state.title.clone());
        }

        if self.config.show_season_episode && state.media_type == "series" {
            // Would need season/episode in state
        }

        if parts.is_empty() {
            "BIT Live".to_string()
        } else {
            parts.join(" — ")
        }
    }

    /// Update config
    pub async fn update_config(&self, config: DiscordConfig) -> Result<()> {
        *self.config = Arc::new(config.clone());

        // Save to database (would need user_id)
        // self.db.save_discord_config(user_id, &config).await?;

        // Reconnect if application ID changed
        if self.config.enabled && self.config.application_id.is_empty() {
            self.disconnect().await;
        } else if self.config.enabled && !*self.connected.read().await {
            self.connect().await?;
        }

        // Update current presence with new config
        if let Some(state) = self.current_state.read().await.as_ref() {
            self.update_presence(state.clone()).await?;
        }

        Ok(())
    }

    /// Check if connected
    pub async fn is_connected(&self) -> bool {
        *self.connected.read().await
    }

    /// Get current config
    pub fn config(&self) -> Arc<DiscordConfig> {
        self.config.clone()
    }

    /// Reconnect
    pub async fn reconnect(&self) -> Result<()> {
        self.disconnect().await;
        self.connect().await
    }
}

#[cfg(not(feature = "discord-rich-presence"))]
impl DiscordRichPresence {
    pub fn new(config: DiscordConfig, _db: Arc<Database>) -> Self {
        Self {
            config: Arc::new(config),
            _phantom: PhantomData,
        }
    }

    pub async fn initialize(&self, _user_id: uuid::Uuid) -> Result<()> {
        Ok(())
    }

    pub async fn disconnect(&self) {}

    pub async fn update_presence(&self, _state: PlayerState) -> Result<()> {
        Ok(())
    }

    pub async fn clear_presence(&self) -> Result<()> {
        Ok(())
    }

    pub async fn update_config(&self, _config: DiscordConfig) -> Result<()> {
        Ok(())
    }

    pub async fn is_connected(&self) -> bool {
        false
    }

    pub fn config(&self) -> Arc<DiscordConfig> {
        self.config.clone()
    }

    pub async fn reconnect(&self) -> Result<()> {
        Ok(())
    }
}

/// Discord OAuth2 helper for getting user token
pub mod oauth {
    use crate::error::{Error, Result};
    use anyhow::Context;
    use reqwest::Client;
    use serde::{Deserialize, Serialize};
    use std::collections::HashMap;

    /// Discord OAuth2 configuration
    #[derive(Debug, Clone)]
    pub struct DiscordOAuthConfig {
        pub client_id: String,
        pub client_secret: String,
        pub redirect_uri: String,
        pub scopes: Vec<String>,
    }

    impl Default for DiscordOAuthConfig {
        fn default() -> Self {
            Self {
                client_id: String::new(),
                client_secret: String::new(),
                redirect_uri: "http://localhost:8080/callback".to_string(),
                scopes: vec!["identify".to_string(), "rpc".to_string()],
            }
        }
    }

    /// Discord OAuth2 client
    pub struct DiscordOAuthClient {
        http: Client,
        config: DiscordOAuthConfig,
    }

    impl DiscordOAuthClient {
        pub fn new(config: DiscordOAuthConfig) -> Self {
            Self {
                http: Client::new(),
                config,
            }
        }

        /// Get authorization URL
        pub fn authorize_url(&self, state: &str) -> String {
            let scopes = self.config.scopes.join(" ");
            format!(
                "https://discord.com/api/oauth2/authorize?client_id={}&redirect_uri={}&response_type=code&scope={}&state={}",
                self.config.client_id,
                urlencoding::encode(&self.config.redirect_uri),
                urlencoding::encode(&scopes),
                state,
            )
        }

        /// Exchange code for token
        pub async fn exchange_code(&self, code: &str) -> Result<DiscordTokenResponse> {
            let params = [
                ("client_id", self.config.client_id.as_str()),
                ("client_secret", self.config.client_secret.as_str()),
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", &self.config.redirect_uri),
            ];

            let response = self
                .http
                .post("https://discord.com/api/oauth2/token")
                .form(&params)
                .send()
                .await?;

            if !response.status().is_success() {
                return Err(Error::Discord(format!(
                    "Token exchange failed: {}",
                    response.status()
                )));
            }

            response
                .json()
                .await
                .map_err(|e| Error::Discord(e.to_string()))
        }

        /// Refresh access token
        pub async fn refresh_token(&self, refresh_token: &str) -> Result<DiscordTokenResponse> {
            let params = [
                ("client_id", self.config.client_id.as_str()),
                ("client_secret", self.config.client_secret.as_str()),
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh_token),
            ];

            let response = self
                .http
                .post("https://discord.com/api/oauth2/token")
                .form(&params)
                .send()
                .await?;

            if !response.status().is_success() {
                return Err(Error::Discord(format!(
                    "Token refresh failed: {}",
                    response.status()
                )));
            }

            response
                .json()
                .await
                .map_err(|e| Error::Discord(e.to_string()))
        }

        /// Get user info
        pub async fn get_user(&self, access_token: &str) -> Result<DiscordUser> {
            let response = self
                .http
                .get("https://discord.com/api/users/@me")
                .bearer_auth(access_token)
                .send()
                .await?;

            if !response.status().is_success() {
                return Err(Error::Discord(format!(
                    "Failed to get user: {}",
                    response.status()
                )));
            }

            response
                .json()
                .await
                .map_err(|e| Error::Discord(e.to_string()))
        }
    }

    /// Discord token response
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DiscordTokenResponse {
        pub access_token: String,
        pub token_type: String,
        pub expires_in: i64,
        pub refresh_token: String,
        pub scope: String,
    }

    /// Discord user
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DiscordUser {
        pub id: String,
        pub username: String,
        pub discriminator: String,
        pub avatar: Option<String>,
        pub bot: Option<bool>,
        pub system: Option<bool>,
        pub mfa_enabled: Option<bool>,
        pub locale: Option<String>,
        pub verified: Option<bool>,
        pub email: Option<String>,
        pub flags: Option<i32>,
        pub premium_type: Option<i32>,
        pub public_flags: Option<i32>,
    }

    use urlencoding;
}

/// Discord Webhook for notifications
pub mod webhook {
    use crate::error::{Error, Result};
    use anyhow::Context;
    use reqwest::Client;
    use serde::{Deserialize, Serialize};

    /// Discord webhook client
    pub struct DiscordWebhook {
        http: Client,
        url: String,
    }

    impl DiscordWebhook {
        pub fn new(url: String) -> Self {
            Self {
                http: Client::new(),
                url,
            }
        }

        /// Send simple message
        pub async fn send(&self, content: &str) -> Result<()> {
            let payload = WebhookPayload {
                content: Some(content.to_string()),
                embeds: None,
                username: None,
                avatar_url: None,
            };
            self.execute(payload).await
        }

        /// Send embed
        pub async fn send_embed(&self, embed: WebhookEmbed) -> Result<()> {
            let payload = WebhookPayload {
                content: None,
                embeds: Some(vec![embed]),
                username: None,
                avatar_url: None,
            };
            self.execute(payload).await
        }

        /// Execute webhook
        async fn execute(&self, payload: WebhookPayload) -> Result<()> {
            let response = self.http.post(&self.url).json(&payload).send().await?;

            if !response.status().is_success() {
                return Err(Error::Discord(format!(
                    "Webhook failed: {}",
                    response.status()
                )));
            }
            Ok(())
        }
    }

    #[derive(Debug, Serialize)]
    struct WebhookPayload {
        content: Option<String>,
        embeds: Option<Vec<WebhookEmbed>>,
        username: Option<String>,
        avatar_url: Option<String>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct WebhookEmbed {
        pub title: Option<String>,
        pub description: Option<String>,
        pub url: Option<String>,
        pub color: Option<i32>,
        pub fields: Option<Vec<WebhookField>>,
        pub author: Option<WebhookAuthor>,
        pub footer: Option<WebhookFooter>,
        pub timestamp: Option<String>,
        pub image: Option<WebhookImage>,
        pub thumbnail: Option<WebhookImage>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct WebhookField {
        pub name: String,
        pub value: String,
        pub inline: Option<bool>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct WebhookAuthor {
        pub name: String,
        pub url: Option<String>,
        pub icon_url: Option<String>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct WebhookFooter {
        pub text: String,
        pub icon_url: Option<String>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct WebhookImage {
        pub url: String,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_discord_oauth_url() {
        let config = oauth::DiscordOAuthConfig {
            client_id: "12345".to_string(),
            client_secret: "secret".to_string(),
            redirect_uri: "http://localhost:8080/callback".to_string(),
            scopes: vec!["identify".to_string()],
        };
        let client = oauth::DiscordOAuthClient::new(config);
        let url = client.authorize_url("test_state");
        assert!(url.contains("client_id=12345"));
        assert!(url.contains("scope=identify"));
    }
}