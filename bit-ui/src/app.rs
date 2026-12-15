//! Main Application UI
//!
//! Slint-based main application with navigation, screens, and state management

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use slint::{ComponentHandle, Model, ModelRc, VecModel, Weak};
use tokio::sync::RwLock;
use tracing::{debug, info};

use bit_core::{Config, CryptoService, Database, models::*};
use bit_player::PlayerControls;

use super::account::AccountDashboard;
use super::components::{EmptyState, ErrorState, Header, LoadingIndicator, Sidebar, TabBar};
use super::navigation::NavigationController;
use super::player_ui::PlayerOverlay;
use super::screens::{
    HomeScreen, LibraryScreen, LiveScreen, MoviesScreen, SearchScreen, SeriesScreen, SettingsScreen,
};
use super::settings::SettingsManager;
use super::theme::{Theme, ThemeManager, ThemeMode, UiDensity};

/// Main application
pub struct BitApp {
    pub config: Config,
    pub db: Arc<Database>,
    pub crypto: Arc<CryptoService>,
    pub player: Arc<PlayerControls>,
    pub theme_manager: Arc<ThemeManager>,
    pub navigation: Arc<NavigationController>,
    pub settings_manager: Arc<SettingsManager>,
    pub main_window: Option<slint::Window>,
    pub user: Arc<RwLock<Option<User>>>,
}

impl BitApp {
    /// Create new BIT application
    pub async fn new(
        config: Config,
        db: Arc<Database>,
        crypto: Arc<CryptoService>,
        player: Arc<PlayerControls>,
    ) -> Result<Self> {
        // Initialize theme
        let theme = if config.ui.density == UiDensity::Lite {
            Theme::lite()
        } else {
            Theme::dark()
        };
        theme.mode = config.ui.theme;

        let theme_manager = Arc::new(ThemeManager::new(theme));
        let navigation = Arc::new(NavigationController::new());
        let settings_manager = Arc::new(SettingsManager::new(config.clone(), db.clone()));

        Ok(Self {
            config,
            db,
            crypto,
            player,
            theme_manager,
            navigation,
            settings_manager,
            main_window: None,
            user: Arc::new(RwLock::new(None)),
        })
    }

    /// Initialize UI and show main window
    pub async fn run(&mut self) -> Result<()> {
        // Load user session if exists
        self.load_session().await?;

        // Create main window using Slint
        let main_window = self.create_main_window().await?;

        // Set up window
        main_window.set_title("BIT Live");
        main_window.set_default_size(
            self.config.ui.window_width as i32,
            self.config.ui.window_height as i32,
        );

        if self.config.ui.window_maximized {
            main_window.maximize();
        }

        if self.config.ui.window_fullscreen {
            main_window.set_fullscreen(true);
        }

        // Show window
        main_window.show()?;

        self.main_window = Some(main_window.clone());

        // Start event loop
        self.run_event_loop().await?;

        Ok(())
    }

    /// Create main window with Slint UI
    async fn create_main_window(&self) -> Result<slint::Window> {
        // For now, return a basic window
        // The actual UI is defined in .slint files
        let window = slint::Window::new()?;

        // Apply theme
        let theme = self.theme_manager.current();
        let slint_theme = theme.to_slint();
        self.apply_theme_to_window(&window, &slint_theme)?;

        Ok(window)
    }

    /// Apply theme to window
    fn apply_theme_to_window(
        &self,
        window: &slint::Window,
        theme: &super::theme::SlintTheme,
    ) -> Result<()> {
        // Set CSS variables on window
        let css = theme.to_css_vars();
        // In real implementation, inject CSS into webview or apply to Slint
        debug!("Applying theme: {}", css.lines().count());
        Ok(())
    }

    /// Run main event loop
    async fn run_event_loop(&self) -> Result<()> {
        // Slint event loop
        slint::run_event_loop()?;
        Ok(())
    }

    /// Load user session
    async fn load_session(&self) -> Result<()> {
        // Check for saved session
        if let Some(token) = self.settings_manager.get_setting("auth_token").await? {
            // Validate and load user
            // This would call auth service
        }
        Ok(())
    }

    /// Set current user
    pub async fn set_user(&self, user: User) -> Result<()> {
        *self.user.write().await = Some(user.clone());
        self.settings_manager
            .set_setting("user_id", &user.id.to_string())
            .await?;
        self.navigation.set_user_logged_in(true).await;
        Ok(())
    }

    /// Clear user session
    pub async fn clear_user(&self) -> Result<()> {
        *self.user.write().await = None;
        self.settings_manager.remove_setting("auth_token").await?;
        self.settings_manager.remove_setting("user_id").await?;
        self.navigation.set_user_logged_in(false).await;
        Ok(())
    }

    /// Get current user
    pub async fn user(&self) -> Option<User> {
        self.user.read().await.clone()
    }

    /// Check if user is logged in
    pub async fn is_logged_in(&self) -> bool {
        self.user.read().await.is_some()
    }

    /// Show player overlay
    pub async fn show_player(&self, media: MediaInfo) -> Result<()> {
        self.player.load_media(media.clone()).await?;
        self.player.play().await?;

        // Show player overlay
        // In real implementation, this would show the PlayerOverlay component
        info!("Showing player for: {}", media.title);
        Ok(())
    }

    /// Navigate to screen
    pub async fn navigate(&self, screen: NavigationTarget) -> Result<()> {
        self.navigation.navigate(screen).await
    }

    /// Get theme manager
    pub fn theme(&self) -> Arc<ThemeManager> {
        self.theme_manager.clone()
    }

    /// Get navigation controller
    pub fn navigation(&self) -> Arc<NavigationController> {
        self.navigation.clone()
    }

    /// Get settings manager
    pub fn settings(&self) -> Arc<SettingsManager> {
        self.settings_manager.clone()
    }

    /// Get player controls
    pub fn player(&self) -> Arc<PlayerControls> {
        self.player.clone()
    }

    /// Get database
    pub fn database(&self) -> Arc<Database> {
        self.db.clone()
    }

    /// Get config
    pub fn config(&self) -> &Config {
        &self.config
    }
}

/// Navigation target
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NavigationTarget {
    Home,
    Live,
    Movies,
    Series,
    Library(LibraryTab),
    Search,
    Settings,
    Account,
    Player(MediaInfo),
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LibraryTab {
    Favorites,
    WatchHistory,
    Watchlist,
    Playlists,
    ContinueWatching,
}

/// Application state for UI binding
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AppState {
    pub current_screen: NavigationTarget,
    pub user: Option<User>,
    pub sidebar_open: bool,
    pub player_visible: bool,
    pub player_state: Option<PlayerState>,
    pub theme: Theme,
    pub language: String,
    pub notifications: Vec<Notification>,
    pub search_query: String,
    pub loading: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Notification {
    pub id: uuid::Uuid,
    pub type_: String,
    pub title: String,
    pub message: String,
    pub read: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlayerState {
    pub media_type: String,
    pub title: String,
    pub position: f64,
    pub duration: f64,
    pub playing: bool,
    pub volume: f32,
    pub quality: Option<String>,
    pub fullscreen: bool,
    pub pip: bool,
}

/// Global app instance for Slint callbacks
static mut APP_INSTANCE: Option<Arc<BitApp>> = None;

/// Set global app instance
pub fn set_app_instance(app: Arc<BitApp>) {
    unsafe {
        APP_INSTANCE = Some(app);
    }
}

/// Get global app instance
pub fn app_instance() -> Option<Arc<BitApp>> {
    unsafe { APP_INSTANCE.clone() }
}

/// Slint callback helpers
pub mod callbacks {
    use super::*;

    /// Handle navigation
    pub fn navigate(target: NavigationTarget) {
        if let Some(app) = app_instance() {
            let app = app.clone();
            tokio::spawn(async move {
                let _ = app.navigate(target).await;
            });
        }
    }

    /// Toggle sidebar
    pub fn toggle_sidebar() {
        if let Some(app) = app_instance() {
            let nav = app.navigation();
            tokio::spawn(async move {
                nav.toggle_sidebar().await;
            });
        }
    }

    /// Toggle player
    pub fn toggle_player() {
        if let Some(app) = app_instance() {
            let player = app.player();
            tokio::spawn(async move {
                let status = player.status().await;
                match status {
                    bit_core::models::PlaybackStatus::Playing => {
                        let _ = player.pause().await;
                    }
                    _ => {
                        let _ = player.play().await;
                    }
                }
            });
        }
    }

    /// Set theme mode
    pub fn set_theme_mode(mode: ThemeMode) {
        if let Some(app) = app_instance() {
            app.theme().set_mode(mode);
        }
    }

    /// Set density
    pub fn set_density(density: UiDensity) {
        if let Some(app) = app_instance() {
            app.theme().set_density(density);
        }
    }

    /// Set accent color
    pub fn set_accent(hex: String) {
        if let Some(app) = app_instance() {
            let accent = super::theme::AccentColor::from_hex(&hex);
            app.theme().set_accent(accent);
        }
    }

    /// Toggle RTL
    pub fn toggle_rtl() {
        if let Some(app) = app_instance() {
            let theme = app.theme();
            let current = theme.current();
            theme.set_rtl(!current.rtl_enabled);
        }
    }

    /// Logout
    pub fn logout() {
        if let Some(app) = app_instance() {
            let app = app.clone();
            tokio::spawn(async move {
                let _ = app.clear_user().await;
            });
        }
    }

    /// Show settings
    pub fn show_settings() {
        navigate(NavigationTarget::Settings);
    }

    /// Show account dashboard
    pub fn show_account() {
        navigate(NavigationTarget::Account);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_navigation_targets() {
        let targets = vec![
            NavigationTarget::Home,
            NavigationTarget::Live,
            NavigationTarget::Movies,
            NavigationTarget::Series,
            NavigationTarget::Library(LibraryTab::Favorites),
            NavigationTarget::Search,
            NavigationTarget::Settings,
            NavigationTarget::Account,
        ];
        assert_eq!(targets.len(), 8);
    }

    #[test]
    fn test_app_state_default() {
        let state = AppState::default();
        assert_eq!(state.current_screen, NavigationTarget::Home);
        assert!(!state.sidebar_open);
        assert!(!state.player_visible);
    }
}
