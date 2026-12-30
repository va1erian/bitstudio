//! The mesh editor's widgets, over the model in [`crate::mesh`].

mod disk;
mod file;
mod grip;
mod layout;
mod paint;
mod panel;
mod sheet;
mod state;
mod swatches;
mod view;
mod window;

pub use file::MeshFile;
pub use panel::PanelMsg;
pub use view::{MeshMsg, MeshView, MeshWork, mesh_shortcut};
pub use window::{MeshWindow, MeshWindowMsg};
