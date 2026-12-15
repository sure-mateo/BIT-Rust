//! Navigation Controller

use std::collections::VecDeque;
use std::sync::Arc;

use anyhow::Result;
use parking_lot::RwLock;
use tokio::sync::broadcast;
use tracing::debug;

use super::{AppState, NavigationTarget};
use crate::theme::ThemeManager;

/// Navigation controller managing screen stack and history
pub struct NavigationController {
    current: Arc<RwLock<NavigationTarget>>,
    history: Arc<RwLock<VecDeque<NavigationTarget>>>,
    max_history: usize,
    sidebar_open: Arc<RwLock<bool>>,
    user_logged_in: Arc<RwLock<bool>>,
    theme_manager: Arc<ThemeManager>,
    event_tx: broadcast::Sender<NavigationEvent>,
}

/// Navigation event
#[derive(Debug, Clone)]
pub enum NavigationEvent {
    Navigated {
        from: NavigationTarget,
        to: NavigationTarget,
    },
    SidebarToggled {
        open: bool,
    },
    UserLoginChanged {
        logged_in: bool,
    },
    BackRequested,
    ForwardRequested,
}

impl NavigationController {
    /// Create new navigation controller
    pub fn new() -> Self {
        let (event_tx, _) = broadcast::channel(100);
        Self {
            current: Arc::new(RwLock::new(NavigationTarget::Home)),
            history: Arc::new(RwLock::new(VecDeque::new())),
            max_history: 50,
            sidebar_open: Arc::new(RwLock::new(false)),
            user_logged_in: Arc::new(RwLock::new(false)),
            theme_manager: Arc::new(ThemeManager::new(crate::theme::Theme::dark())),
            event_tx,
        }
    }

    /// Navigate to target
    pub async fn navigate(&self, target: NavigationTarget) -> Result<()> {
        let from = self.current.read().clone();

        // Don't navigate to same screen
        if from == target {
            return Ok(());
        }

        // Add to history
        {
            let mut history = self.history.write();
            history.push_back(from.clone());
            if history.len() > self.max_history {
                history.pop_front();
            }
        }

        // Update current
        *self.current.write() = target.clone();

        // Emit event
        let _ = self.event_tx.send(NavigationEvent::Navigated {
            from,
            to: target.clone(),
        });

        debug!("Navigated from {:?} to {:?}", from, target);
        Ok(())
    }

    /// Go back in history
    pub async fn go_back(&self) -> Result<bool> {
        let mut history = self.history.write();
        if let Some(previous) = history.pop_back() {
            *self.current.write() = previous.clone();
            let _ = self.event_tx.send(NavigationEvent::BackRequested);
            debug!("Navigated back to {:?}", previous);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Go forward (not implemented with simple stack)
    pub async fn go_forward(&self) -> Result<bool> {
        // Would need forward stack
        let _ = self.event_tx.send(NavigationEvent::ForwardRequested);
        Ok(false)
    }

    /// Get current screen
    pub fn current(&self) -> NavigationTarget {
        self.current.read().clone()
    }

    /// Get history
    pub fn history(&self) -> Vec<NavigationTarget> {
        self.history.read().iter().cloned().collect()
    }

    /// Check if can go back
    pub fn can_go_back(&self) -> bool {
        !self.history.read().is_empty()
    }

    /// Toggle sidebar
    pub async fn toggle_sidebar(&self) -> Result<()> {
        let mut open = self.sidebar_open.write();
        *open = !*open;
        let _ = self
            .event_tx
            .send(NavigationEvent::SidebarToggled { open: *open });
        Ok(())
    }

    /// Set sidebar open state
    pub async fn set_sidebar_open(&self, open: bool) -> Result<()> {
        *self.sidebar_open.write() = open;
        let _ = self.event_tx.send(NavigationEvent::SidebarToggled { open });
        Ok(())
    }

    /// Check if sidebar is open
    pub fn is_sidebar_open(&self) -> bool {
        *self.sidebar_open.read()
    }

    /// Set user logged in state
    pub async fn set_user_logged_in(&self, logged_in: bool) -> Result<()> {
        *self.user_logged_in.write() = logged_in;
        let _ = self
            .event_tx
            .send(NavigationEvent::UserLoginChanged { logged_in });
        Ok(())
    }

    /// Check if user is logged in
    pub fn is_user_logged_in(&self) -> bool {
        *self.user_logged_in.read()
    }

    /// Subscribe to navigation events
    pub fn subscribe(&self) -> broadcast::Receiver<NavigationEvent> {
        self.event_tx.subscribe()
    }

    /// Clear history
    pub fn clear_history(&self) {
        self.history.write().clear();
    }

    /// Replace current without adding to history
    pub async fn replace(&self, target: NavigationTarget) -> Result<()> {
        *self.current.write() = target.clone();
        let _ = self.event_tx.send(NavigationEvent::Navigated {
            from: target.clone(),
            to: target,
        });
        Ok(())
    }

    /// Reset to home
    pub async fn reset_to_home(&self) -> Result<()> {
        self.history.write().clear();
        *self.current.write() = NavigationTarget::Home;
        Ok(())
    }
}

impl Default for NavigationController {
    fn default() -> Self {
        Self::new()
    }
}

/// Navigation stack for complex flows
pub struct NavigationStack {
    stack: Arc<RwLock<Vec<NavigationTarget>>>,
    max_size: usize,
}

impl NavigationStack {
    pub fn new(max_size: usize) -> Self {
        Self {
            stack: Arc::new(RwLock::new(Vec::new())),
            max_size,
        }
    }

    pub fn push(&self, target: NavigationTarget) {
        let mut stack = self.stack.write();
        stack.push(target);
        if stack.len() > self.max_size {
            stack.remove(0);
        }
    }

    pub fn pop(&self) -> Option<NavigationTarget> {
        self.stack.write().pop()
    }

    pub fn peek(&self) -> Option<NavigationTarget> {
        self.stack.read().last().cloned()
    }

    pub fn current(&self) -> Option<NavigationTarget> {
        self.peek()
    }

    pub fn previous(&self) -> Option<NavigationTarget> {
        let stack = self.stack.read();
        if stack.len() >= 2 {
            Some(stack[stack.len() - 2].clone())
        } else {
            None
        }
    }

    pub fn clear(&self) {
        self.stack.write().clear();
    }

    pub fn len(&self) -> usize {
        self.stack.read().len()
    }

    pub fn is_empty(&self) -> bool {
        self.stack.read().is_empty()
    }
}

/// Deep link handler
pub struct DeepLinkHandler {
    navigation: Arc<NavigationController>,
}

impl DeepLinkHandler {
    pub fn new(navigation: Arc<NavigationController>) -> Self {
        Self { navigation }
    }

    /// Handle deep link URL
    pub async fn handle_url(&self, url: &str) -> Result<bool> {
        let parsed = url::Url::parse(url)?;

        // bitlive:// scheme
        if parsed.scheme() == "bitlive" {
            return self.handle_bitlive_scheme(&parsed).await;
        }

        // https://bitlive.app/... scheme
        if parsed.host_str() == Some("bitlive.app") || parsed.host_str() == Some("bitlive.com") {
            return self.handle_web_scheme(&parsed).await;
        }

        Ok(false)
    }

    async fn handle_bitlive_scheme(&self, url: &url::Url) -> Result<bool> {
        match url.path() {
            "/live" => self.navigation.navigate(NavigationTarget::Live).await?,
            "/movies" => self.navigation.navigate(NavigationTarget::Movies).await?,
            "/series" => self.navigation.navigate(NavigationTarget::Series).await?,
            "/library" => {
                self.navigation
                    .navigate(NavigationTarget::Library(super::LibraryTab::Favorites))
                    .await?
            }
            "/search" => self.navigation.navigate(NavigationTarget::Search).await?,
            "/settings" => self.navigation.navigate(NavigationTarget::Settings).await?,
            "/account" => self.navigation.navigate(NavigationTarget::Account).await?,
            "/player" => {
                // Parse query params for media info
                if let Some(media) = self.parse_media_from_query(url.query()) {
                    self.navigation
                        .navigate(NavigationTarget::Player(media))
                        .await?;
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    async fn handle_web_scheme(&self, url: &url::Url) -> Result<bool> {
        // Similar to bitlive scheme
        self.handle_bitlive_scheme(url).await
    }

    fn parse_media_from_query(&self, query: Option<&str>) -> Option<super::MediaInfo> {
        let query = query?;
        let params: std::collections::HashMap<_, _> =
            url::form_urlencoded::parse(query.as_bytes()).collect();

        let media_type = params.get("type")?.as_str();
        let id = params.get("id")?.as_str();
        let title = params.get("title").map(|s| s.as_str()).unwrap_or("Unknown");

        Some(super::MediaInfo {
            id: format!("{}_{}", media_type, id),
            media_type: media_type.to_string(),
            title: title.to_string(),
            stream_url: params
                .get("url")
                .map(|s| s.as_str())
                .unwrap_or("")
                .to_string(),
            duration: params
                .get("duration")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.0),
            width: 0,
            height: 0,
            video_codec: String::new(),
            audio_codec: String::new(),
            bitrate: 0,
            framerate: 0.0,
            aspect_ratio: String::new(),
            audio_tracks: vec![],
            subtitle_tracks: vec![],
            chapters: vec![],
            qualities: vec![],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_navigation() {
        let nav = NavigationController::new();
        assert_eq!(nav.current(), NavigationTarget::Home);

        nav.navigate(NavigationTarget::Movies).await.unwrap();
        assert_eq!(nav.current(), NavigationTarget::Movies);
        assert!(nav.can_go_back());

        nav.go_back().await.unwrap();
        assert_eq!(nav.current(), NavigationTarget::Home);
    }

    #[tokio::test]
    async fn test_sidebar() {
        let nav = NavigationController::new();
        assert!(!nav.is_sidebar_open());

        nav.toggle_sidebar().await.unwrap();
        assert!(nav.is_sidebar_open());

        nav.toggle_sidebar().await.unwrap();
        assert!(!nav.is_sidebar_open());
    }

    #[tokio::test]
    async fn test_deep_link() {
        let nav = Arc::new(NavigationController::new());
        let handler = DeepLinkHandler::new(nav.clone());

        handler.handle_url("bitlive://movies").await.unwrap();
        assert_eq!(nav.current(), NavigationTarget::Movies);

        handler.handle_url("bitlive://live").await.unwrap();
        assert_eq!(nav.current(), NavigationTarget::Live);
    }
}
