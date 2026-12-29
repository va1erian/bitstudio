//! BitStudio's asset editors.
//!
//! An [`Asset`] is a file of the project in its editor, in a window or in a widget of the
//! host's; the user can move it from one to the other.
//!
//! - Pictures: a PNG file, edited with `xui-paint`.
//! - Maps: a `.map` file, over the model in [`map`].
//! - Levels: a `.level` file, over [`level`].
//! - Meshes: a `.mesh` file, over [`mesh`].
//! - Figures: a `.figure` file, which is only shown, while it moves; the editor follows the
//!   program that writes it.

mod asset;
pub mod catalog;
mod error;
mod figure;
mod figureview;
mod file_window;
mod history;
pub mod level;
mod levelview;
pub mod map;
mod mapview;
pub mod mesh;
mod meshview;
mod picture;
mod project;
mod tab;
mod widgets;
mod window;

pub use asset::{Asset, OnMove};
pub use error::EditorError;
pub use figureview::{FigureMsg, FigureWindow};
pub use file_window::{FileView, FileWindow, ViewUi, WindowMsg};
pub use levelview::{
    LevelFile, LevelMsg, LevelView, LevelWindow, LevelWindowMsg, LevelWork, PlacedMsg, SettingMsg,
    level_shortcut,
};
pub use mapview::{
    Guide, MapFile, MapMsg, MapView, MapWindow, MapWindowMsg, MapWork, ThingMsg, map_shortcut,
};
pub use meshview::{
    MeshFile, MeshMsg, MeshView, MeshWindow, MeshWindowMsg, MeshWork, PanelMsg, mesh_shortcut,
};
pub use picture::PictureWindow;
pub use project::pictures;
pub use tab::{EditorTab, TabHooks};
pub use widgets::Pointer;
pub use window::{EditorCommand, EditorWindow};
