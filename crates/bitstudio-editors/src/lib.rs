//! BitStudio's asset editors.
//!
//! - Pictures: a [`Picture`] is a PNG edited with `xui-paint`, in a window or
//!   in a widget of the host's; the user can move it from one to the other.
//! - Maps: [`open_map`] edits a `.map` file in a window; [`MapView`] is the
//!   same editor as a piece of a host's own layout. Its model is in [`map`].

pub mod catalog;
mod error;
mod file_window;
pub mod level;
mod levelview;
pub mod map;
mod mapview;
mod picture;
mod project;
mod widgets;
mod window;

pub use error::EditorError;
pub use file_window::{FileView, FileWindow, ViewUi, WindowMsg};
pub use levelview::{
    LevelFile, LevelMsg, LevelView, LevelWindow, LevelWindowMsg, PlacedMsg, SettingMsg,
    level_shortcut, open_level,
};
pub use mapview::{
    Guide, MapFile, MapMsg, MapView, MapWindow, MapWindowMsg, ThingMsg, map_shortcut, open_map,
};
pub use picture::{OnMove, Picture, PictureCommand, PictureTab, PictureWindow, TabHooks};
pub use project::pictures;
pub use widgets::Pointer;
pub use window::EditorWindow;
