//! Player UI Components

pub mod audio_menu;
pub mod controls;
pub mod gesture_handler;
pub mod overlay;
pub mod picture_in_picture;
pub mod playlist;
pub mod quality_menu;
pub mod subtitle_menu;

pub use audio_menu::AudioMenu;
pub use controls::PlayerControlsWidget;
pub use gesture_handler::GestureHandler;
pub use overlay::PlayerOverlay;
pub use picture_in_picture::PictureInPicture;
pub use playlist::PlaylistWidget;
pub use quality_menu::QualityMenu;
pub use subtitle_menu::SubtitleMenu;
