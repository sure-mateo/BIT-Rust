//! Player UI Components

pub mod overlay;
pub mod controls;
pub mod quality_menu;
pub mod audio_menu;
pub mod subtitle_menu;
pub mod playlist;
pub mod picture_in_picture;
pub mod gesture_handler;

pub use overlay::PlayerOverlay;
pub use controls::PlayerControlsWidget;
pub use quality_menu::QualityMenu;
pub use audio_menu::AudioMenu;
pub use subtitle_menu::SubtitleMenu;
pub use playlist::PlaylistWidget;
pub use picture_in_picture::PictureInPicture;
pub use gesture_handler::GestureHandler;