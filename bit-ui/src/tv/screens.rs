//! TV Screens (10-foot UI)

pub mod home;
pub mod live;
pub mod movies;
pub mod series;
pub mod library;
pub mod settings;

pub use home::TvHomeScreen;
pub use live::TvLiveScreen;
pub use movies::TvMoviesScreen;
pub use series::TvSeriesScreen;
pub use library::TvLibraryScreen;
pub use settings::TvSettingsScreen;