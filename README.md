# BIT Live

A Stremio-like media application built in Rust with Liquid Glass UI, supporting Live TV, Movies, Series, and Addons across all platforms.

## Features

### 🎬 Media Support
- **Live TV Channels** - M3U playlists, XTREAM codes, built-in channels
- **Movies & Series** - TMDB integration with metadata, posters, trailers
- **Stremio Addons** - Full addon protocol support (catalog, meta, stream, subtitles)
- **Real-Debrid** - Premium link generation and torrent streaming

### 📱 Multi-Platform
| Platform | Status | Formats |
|----------|--------|---------|
| Windows | ✅ | EXE, MSIX, Portable ZIP |
| macOS | ✅ | DMG, App Bundle |
| Linux | ✅ | AppImage, DEB, RPM, tar.gz |
| Android | ✅ | APK, AAB |
| Android TV | ✅ | Leanback APK |
| iOS | 🔜 | Coming soon |

### 🎨 UI/UX
- **Liquid Glass Theme** - iOS 26 inspired glassmorphism design
- **Dark/Light Mode** - System-aware theme switching
- **Full/Lite Density** - Lite mode for low-end devices
- **RTL Support** - Full Arabic/Hebrew RTL layout
- **iOS-like Navigation** - Swipe gestures, tab bars, hero animations
- **10-foot UI** - Android TV optimized with DPAD navigation

### 🎮 Player
- **libmpv Backend** - Hardware acceleration, all codecs
- **Quality Selection** - Auto/Manual quality switching
- **Speed Control** - 0.25x to 3x playback speed
- **Audio/Subtitle Tracks** - Multiple languages, external subtitles
- **Picture-in-Picture** - Floating player window
- **Gesture Controls** - Mobile swipe gestures for seek/volume

### ☁️ Cloud & Sync
- **Encrypted SQLite** - Local database with ChaCha20-Poly1305
- **Cloud Sync** - Favorites, watch history, progress, watchlists
- **Discord Rich Presence** - Customizable what's playing display
- **Auto-Updater** - GitHub Releases with signature verification

### 🔒 Security
- **End-to-End Encryption** - Argon2id key derivation, ChaCha20-Poly1305
- **Signature Verification** - Minisign for update verification
- **No Telemetry** - Privacy-first, no tracking
- **Secure Storage** - Encrypted API keys, tokens

## Quick Start

### Prerequisites
- Rust 1.78+ (MSVC on Windows)
- System dependencies:
  - **Windows**: LLVM, MPV, GStreamer
  - **macOS**: MPV, GStreamer (via Homebrew)
  - **Linux**: `libsqlite3-dev`, `libssl-dev`, `libmpv-dev`, `gstreamer1.0-dev`
  - **Android**: Android SDK 34, NDK r26c

### Build
```bash
# Clone repository
git clone https://github.com/<username>/BIT-Rust.git
cd BIT-Rust

# Build for current platform
cargo build --release --bin bit-live

# Build for specific platform
cargo build --release --bin bit-live --features desktop   # Windows/macOS/Linux
cargo build --release --bin bit-live --features mobile    # Android
cargo build --release --bin bit-live --features tv        # Android TV
```

### Run
```bash
# Run application
./target/release/bit-live

# Headless mode (background tasks only)
./target/release/bit-live --headless

# Check for updates
./target/release/bit-live --check-updates
```

### Configuration
On first run, a default config is created at:
- **Windows**: `%APPDATA%\BIT-Live\config.toml`
- **macOS**: `~/Library/Application Support/BIT-Live/config.toml`
- **Linux**: `~/.local/share/BIT-Live/config.toml`

Required settings:
```toml
[tmdb]
api_key = "your_tmdb_api_key"  # Get from themoviedb.org/settings/api
```

## Architecture

```
BIT-Rust/
├── bit-core/          # Core library: DB, crypto, networking, TMDB, addons, Real-Debrid
├── bit-player/        # Player abstraction: libmpv, GStreamer, controls
├── bit-ui/            # Slint UI: Liquid Glass theme, screens, components
├── bit-updater/       # Auto-updater: GitHub Releases, verification, install
├── bit-tv/            # Android TV: Leanback, input, playback, recommendations
└── bit-app/           # Main binary: Tauri integration, CLI
```

### Key Technologies
| Layer | Technology |
|-------|------------|
| Language | Rust 2024 Edition |
| UI Framework | Slint (declarative, native) |
| Database | SQLite + sqlx (async, type-safe) |
| Crypto | ChaCha20-Poly1305, Argon2id, Ed25519, X25519 |
| Networking | reqwest + tower (retries, rate limiting, caching) |
| Player | libmpv (primary), GStreamer (fallback) |
| Desktop | Tauri 2 (webview, system integration) |
| Mobile | Native Rust + JNI (Android) |
| TV | Leanback-style focus navigation |
| CI/CD | GitHub Actions (multi-platform) |

## Configuration

See `config.example.toml` for all available options.

Key sections:
- **app** - Application metadata, data directories
- **database** - SQLite path, encryption, pool settings
- **crypto** - Master key, Argon2id parameters
- **network** - Timeouts, proxy, retry policy
- **tmdb** - API key, cache TTL, rate limits
- **addons** - Default manifests, cache settings
- **realdebrid** - API token, quality preferences
- **player** - Backend, codecs, subtitle/audio defaults
- **ui** - Theme, density, accent color, glass effects
- **updater** - GitHub repo, channel, signature verification
- **discord** - Rich Presence configuration
- **sync** - Cloud sync endpoints, conflict resolution

## Adding Addons

1. Open Settings → Content Sources → Stremio Addons
2. Click "Add Addon"
3. Enter manifest URL (e.g., `https://torrentio.stremio.ru/manifest.json`)
4. Addon will be validated and added

Built-in: Torrentio (pre-configured)

## Development

### Running Tests
```bash
cargo test --workspace --all-features
```

### Linting
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

### Generating Documentation
```bash
cargo doc --workspace --all-features --no-deps
```

## License

MIT OR Apache-2.0

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests and linting
5. Submit a PR

## Acknowledgments

- [Stremio](https://www.stremio.com/) - Inspiration for addon protocol
- [MPV](https://mpv.io/) - Excellent media player backend
- [Slint](https://slint.dev/) - Beautiful native UI framework
- [Tauri](https://tauri.app/) - Desktop app framework
- [TMDB](https://www.themoviedb.org/) - Movie/TV metadata
- [Real-Debrid](https://real-debrid.com/) - Premium link generation

---

**BIT Live** - Your media, your way. 🦀