//! MD Studio's asset editors.
//!
//! - Pictures: [`open_picture`] edits a PNG in a window with `xui-paint`, and
//!   [`create_picture`] makes a new transparent one.
//! - Maps: [`open_map`] edits a `.map` file in a window; [`MapView`] is the
//!   same editor as a piece of a host's own layout. Its model is in [`map`].

mod error;
pub mod map;
mod mapview;
mod picture;
mod project;
mod window;

pub use error::EditorError;
pub use mapview::{
    Guide, MapFile, MapMsg, MapView, MapWindow, MapWindowMsg, Pointer, map_shortcut, open_map,
};
pub use picture::{PictureWindow, open_picture};
pub use project::{create_picture, pictures};
pub use window::EditorWindow;
