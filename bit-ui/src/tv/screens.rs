//! TV Screens (10-foot UI)

pub mod home;
pub mod library;
pub mod live;
pub mod movies;
pub mod series;
pub mod settings;

pub use home::TvHomeScreen;
pub use library::TvLibraryScreen;
pub use live::TvLiveScreen;
pub use movies::TvMoviesScreen;
pub use series::TvSeriesScreen;
pub use settings::TvSettingsScreen;
