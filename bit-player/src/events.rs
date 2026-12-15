//! Player event handling

use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::RwLock;
use tokio::sync::mpsc;
use tracing::debug;
use uuid::Uuid;

use super::player_trait::{PlayerEvent, PlayerEventListener};

/// Event handler for player events
pub struct PlayerEventHandler {
    listeners: Arc<RwLock<HashMap<Uuid, Box<dyn PlayerEventListener>>>>,
    event_tx: mpsc::UnboundedSender<PlayerEvent>,
    event_rx: Arc<RwLock<Option<mpsc::UnboundedReceiver<PlayerEvent>>>>,
}

impl PlayerEventHandler {
    /// Create new event handler
    pub fn new() -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        Self {
            listeners: Arc::new(RwLock::new(HashMap::new())),
            event_tx: tx,
            event_rx: Arc::new(RwLock::new(Some(rx))),
        }
    }

    /// Add event listener
    pub fn add_listener(&self, listener: Box<dyn PlayerEventListener>) {
        let id = listener.id();
        self.listeners.write().insert(id, listener);
    }

    /// Remove event listener
    pub fn remove_listener(&self, listener_id: Uuid) {
        self.listeners.write().remove(&listener_id);
    }

    /// Emit event to all listeners
    pub async fn emit(&self, event: PlayerEvent) {
        // Send to channel for async processing
        let _ = self.event_tx.send(event.clone());

        // Also call listeners directly
        let listeners = self.listeners.read();
        for listener in listeners.values() {
            listener.on_event(event.clone()).await;
        }
    }

    /// Start event processing loop
    pub fn start_processing(&self) -> Option<mpsc::UnboundedReceiver<PlayerEvent>> {
        self.event_rx.write().take()
    }

    /// Get sender for external event emission
    pub fn sender(&self) -> mpsc::UnboundedSender<PlayerEvent> {
        self.event_tx.clone()
    }
}

impl Default for PlayerEventHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Event processor for handling events in background
pub struct EventProcessor {
    rx: mpsc::UnboundedReceiver<PlayerEvent>,
    handlers: Vec<Box<dyn EventHandler>>,
}

#[async_trait::async_trait]
pub trait EventHandler: Send + Sync {
    async fn handle(&self, event: PlayerEvent);
}

impl EventProcessor {
    pub fn new(rx: mpsc::UnboundedReceiver<PlayerEvent>) -> Self {
        Self {
            rx,
            handlers: Vec::new(),
        }
    }

    pub fn add_handler(&mut self, handler: Box<dyn EventHandler>) {
        self.handlers.push(handler);
    }

    pub async fn run(mut self) {
        while let Some(event) = self.rx.recv().await {
            for handler in &self.handlers {
                handler.handle(event.clone()).await;
            }
        }
    }
}

/// Logger event handler
pub struct LoggerEventHandler;

#[async_trait::async_trait]
impl EventHandler for LoggerEventHandler {
    async fn handle(&self, event: PlayerEvent) {
        debug!("Player event: {:?}", event);
    }
}

/// State persistence event handler
pub struct PersistenceEventHandler {
    db: Arc<crate::bit_core::Database>,
    user_id: uuid::Uuid,
}

impl PersistenceEventHandler {
    pub fn new(db: Arc<crate::bit_core::Database>, user_id: uuid::Uuid) -> Self {
        Self { db, user_id }
    }
}

#[async_trait::async_trait]
impl EventHandler for PersistenceEventHandler {
    async fn handle(&self, event: PlayerEvent) {
        use crate::bit_core::models::WatchProgress;

        match event {
            PlayerEvent::PositionChanged { position, duration } => {
                if let Some(media_id) = self.get_current_media_id() {
                    // Save watch progress periodically
                    if position > 0.0 && duration > 0.0 {
                        let progress = WatchProgress {
                            user_id: self.user_id,
                            media_type: self.get_media_type(),
                            tmdb_id: self.get_tmdb_id(),
                            title: self.get_title(),
                            poster: self.get_poster(),
                            season: self.get_season(),
                            episode: self.get_episode(),
                            episode_title: self.get_episode_title(),
                            current_time: position,
                            duration,
                            updated_at: chrono::Utc::now(),
                        };
                        let _ = self.db.save_watch_progress(&progress).await;
                    }
                }
            }
            PlayerEvent::Stopped { position } => {
                // Save final position
            }
            PlayerEvent::Ended => {
                // Mark as completed
            }
            _ => {}
        }
    }

    fn get_current_media_id(&self) -> Option<String> {
        None // Would need access to player state
    }

    fn get_media_type(&self) -> String {
        "movie".to_string()
    }

    fn get_tmdb_id(&self) -> i32 {
        0
    }

    fn get_title(&self) -> String {
        String::new()
    }

    fn get_poster(&self) -> Option<String> {
        None
    }

    fn get_season(&self) -> i32 {
        1
    }

    fn get_episode(&self) -> i32 {
        1
    }

    fn get_episode_title(&self) -> Option<String> {
        None
    }
}

/// Discord Rich Presence event handler
pub struct DiscordEventHandler {
    discord: Arc<crate::bit_core::DiscordRichPresence>,
}

impl DiscordEventHandler {
    pub fn new(discord: Arc<crate::bit_core::DiscordRichPresence>) -> Self {
        Self { discord }
    }
}

#[async_trait::async_trait]
impl EventHandler for DiscordEventHandler {
    async fn handle(&self, event: PlayerEvent) {
        match event {
            PlayerEvent::Started { .. }
            | PlayerEvent::Resumed { .. }
            | PlayerEvent::Paused { .. } => {
                // Update Discord presence
                if let Some(state) = self.get_player_state().await {
                    let _ = self.discord.update_presence(state).await;
                }
            }
            PlayerEvent::Stopped { .. } | PlayerEvent::Ended => {
                let _ = self.discord.clear_presence().await;
            }
            _ => {}
        }
    }

    async fn get_player_state(&self) -> Option<crate::bit_core::models::PlayerState> {
        None // Would need access to player
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_event_handler() {
        let handler = PlayerEventHandler::new();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();

        handler
            .emit(PlayerEvent::Started {
                media_id: "test".to_string(),
            })
            .await;

        // Event should be sent to channel
        assert!(rx.try_recv().is_ok());
    }
}
