//! Screen components for BIT Live UI

pub mod home;
pub mod live;
pub mod movies;
pub mod series;
pub mod library;
pub mod search;
pub mod settings;

pub use home::HomeScreen;
pub use live::LiveScreen;
pub use movies::MoviesScreen;
pub use series::SeriesScreen;
pub use library::LibraryScreen;
pub use search::SearchScreen;
pub use settings::SettingsScreen;