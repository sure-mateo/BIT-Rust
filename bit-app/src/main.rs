//! BIT Live - Main Application Entry Point

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use clap::Parser;
use figment::Figment;
use figment::providers::{Env, Format, Toml};
use tokio::sync::RwLock;
use tracing::{error, info, warn};
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use bit_core::{Config, CryptoService, Database};
use bit_player::{PlayerControls, PlayerFactory};
use bit_tv::TvFactory;
use bit_ui::{BitApp, UiFactory};
use bit_updater::{BitUpdater, UpdaterFactory};

/// Command line arguments
#[derive(Parser, Debug)]
#[command(
    name = "bit-live",
    version,
    about = "BIT Live - Stremio-like media application"
)]
struct Args {
    /// Configuration file path
    #[arg(short, long)]
    config: Option<String>,

    /// Run in headless mode (no UI)
    #[arg(long)]
    headless: bool,

    /// Run as TV interface
    #[arg(long)]
    tv: bool,

    /// Run as mobile interface
    #[arg(long)]
    mobile: bool,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,

    /// Check for updates and exit
    #[arg(long)]
    check_updates: bool,

    /// Run database migrations and exit
    #[arg(long)]
    migrate: bool,

    /// Export default config and exit
    #[arg(long)]
    export_config: bool,
}

/// Application state
struct AppState {
    config: Config,
    db: Arc<Database>,
    crypto: Arc<CryptoService>,
    player: Arc<PlayerControls>,
    app: Option<BitApp>,
    updater: Option<BitUpdater>,
    tv_interface: Option<Arc<bit_tv::TvInterface>>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Initialize logging
    init_logging(args.debug);

    info!("Starting BIT Live v{}", env!("CARGO_PKG_VERSION"));
    info!("Built with Rust {}", env!("CARGO_PKG_VERSION"));

    // Load configuration
    let config = load_config(&args)?;

    // Initialize crypto
    let crypto = Arc::new(CryptoService::new(config.crypto.clone())?);
    if !crypto.has_master_key() {
        let key = crypto.generate_master_key()?;
        info!("Generated new master encryption key");
        // Save to config (would persist)
    }

    // Initialize database
    let db = Arc::new(Database::new(&config, crypto.clone()).await?);
    info!("Database initialized");

    // Run migrations if requested
    if args.migrate {
        info!("Running database migrations...");
        // Migrations run automatically in Database::new
        return Ok(());
    }

    // Export default config if requested
    if args.export_config {
        export_default_config(&config)?;
        return Ok(());
    }

    // Initialize player
    let player = Arc::new(PlayerFactory::create(&config, db.clone(), crypto.clone()).await?);
    info!("Player initialized: {:?}", config.player.backend);

    // Initialize UI or TV interface
    let app_state = AppState {
        config: config.clone(),
        db: db.clone(),
        crypto: crypto.clone(),
        player: player.clone(),
        app: None,
        updater: None,
        tv_interface: None,
    };

    // Initialize updater
    let mut updater = UpdaterFactory::create(&config.updater).await?;
    app_state.updater = Some(updater);

    // Check for updates if requested
    if args.check_updates {
        check_for_updates(&mut app_state).await?;
        return Ok(());
    }

    // Start background tasks
    start_background_tasks(&app_state).await;

    // Run appropriate interface
    if args.tv || config.ui.density == bit_core::config::UiDensity::Lite {
        run_tv_interface(&app_state).await?;
    } else if args.mobile {
        run_mobile_interface(&app_state).await?;
    } else if args.headless {
        run_headless(&app_state).await?;
    } else {
        run_desktop_interface(&app_state).await?;
    }

    Ok(())
}

/// Initialize logging
fn init_logging(debug: bool) {
    let filter = if debug {
        EnvFilter::new(
            "debug,bit_core=debug,bit_player=debug,bit_ui=debug,bit_updater=debug,bit_tv=debug",
        )
    } else {
        EnvFilter::new(
            "info,bit_core=info,bit_player=info,bit_ui=info,bit_updater=info,bit_tv=info",
        )
    };

    tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_target(true)
                .with_thread_ids(true)
                .with_file(true)
                .with_line_number(true),
        )
        .with(filter)
        .init();
}

/// Load configuration
fn load_config(args: &Args) -> Result<Config> {
    let mut figment = Figment::new();

    if let Some(config_path) = &args.config {
        figment = figment.merge(Toml::file(config_path));
    } else {
        // Try default locations
        let data_dir = Config::get_data_dir()?;
        let config_path = data_dir.join("config.toml");
        if config_path.exists() {
            figment = figment.merge(Toml::file(&config_path));
        }
    }

    figment = figment.merge(Env::prefixed("BIT_").global());

    let config: Config = figment.extract()?;

    // Initialize directories
    let mut config = config;
    config.init_dirs()?;

    Ok(config)
}

/// Export default configuration
fn export_default_config(config: &Config) -> Result<()> {
    let toml = toml::to_string_pretty(config)?;
    println!("{}", toml);
    Ok(())
}

/// Check for updates
async fn check_for_updates(state: &mut AppState) -> Result<()> {
    info!("Checking for updates...");

    if let Some(updater) = &mut state.updater {
        match updater.check_updates().await {
            Ok(Some(release)) => {
                info!(
                    "Update available: {} -> {}",
                    updater.current_version(),
                    release.version
                );
                println!(
                    "Update available: {} -> {}",
                    updater.current_version(),
                    release.version
                );
                println!("Release notes: {}", release.body.unwrap_or_default());
            }
            Ok(None) => {
                info!("No updates available");
                println!(
                    "You are on the latest version ({})",
                    updater.current_version()
                );
            }
            Err(e) => {
                error!("Failed to check for updates: {}", e);
                return Err(e);
            }
        }
    }

    Ok(())
}

/// Start background tasks
async fn start_background_tasks(state: &AppState) {
    let db = state.db.clone();
    let crypto = state.crypto.clone();
    let config = state.config.clone();

    // Auto-update checker
    if config.updater.enabled {
        let updater_config = config.updater.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(
                updater_config.check_interval_hours as u64 * 3600,
            ));
            loop {
                interval.tick().await;
                info!("Running scheduled update check...");
                // Would run update check here
            }
        });
    }

    // Database maintenance
    let db_maintenance = db.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(3600)); // Every hour
        loop {
            interval.tick().await;
            if let Err(e) = db_maintenance.analyze().await {
                warn!("Database analyze failed: {}", e);
            }
        }
    });

    // Cache cleanup
    let cache_config = config.addons.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(3600));
        loop {
            interval.tick().await;
            // Clean expired cache entries
        }
    });

    // Sync service
    if config.sync.enabled {
        // Sync would be started here
    }
}

/// Run desktop interface
async fn run_desktop_interface(state: &AppState) -> Result<()> {
    info!("Starting desktop interface...");

    let mut app = BitApp::new(
        state.config.clone(),
        state.db.clone(),
        state.crypto.clone(),
        state.player.clone(),
    )
    .await?;

    app.run().await?;

    Ok(())
}

/// Run TV interface
async fn run_tv_interface(state: &AppState) -> Result<()> {
    info!("Starting TV interface...");

    let tv_interface = TvFactory::create_tv_interface(&state.config);
    state.tv_interface = Some(tv_interface.clone());

    // Build leanback rows
    tv_interface.set_screen(bit_tv::TvScreen::Home);

    // Run TV event loop
    // This would integrate with Android TV leanback or similar
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

/// Run mobile interface
async fn run_mobile_interface(state: &AppState) -> Result<()> {
    info!("Starting mobile interface...");

    // Mobile would use a different UI setup
    // For now, fall back to desktop
    run_desktop_interface(state).await
}

/// Run headless mode
async fn run_headless(state: &AppState) -> Result<()> {
    info!("Running in headless mode...");

    // Just keep running for background tasks
    loop {
        tokio::time::sleep(Duration::from_secs(60)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_args_parsing() {
        let args = Args::try_parse_from(["bit-live", "--debug"]);
        assert!(args.is_ok());
        assert!(args.unwrap().debug);
    }
}
