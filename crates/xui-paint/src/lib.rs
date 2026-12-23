#![forbid(unsafe_code)]

//! The picture editor of BitStudio, built on [`xui_core`].
//!
//! - [`model`] is pure logic: layers, selections, paint tools, file formats and
//!   a byte-bounded undo history. It uses no widget or backend type, so it is
//!   tested with no `Ui`.
//! - [`view`] is the xui glue: a [`view::PaintApp`] with a menu bar, a tool
//!   options bar, a tool grid, the canvas and its panels, mapping input events
//!   and Paint.NET's keyboard shortcuts to [`view::Msg`] and from there into
//!   the model.
//! - [`storage`] is where the host puts a picture; the crate itself opens no
//!   file.
//!
//! The crate names no backend: the host picks one. `GAPS.md` lists the xui
//! limitations worked around here, which comments cite as "xui gap: Gn".

pub mod model;
pub mod render;
pub mod storage;
pub mod view;
pub mod viewport;

pub use model::{Bitmap, Model, Tool};
pub use storage::{MemoryStorage, Storage};
pub use view::{Msg, Observer, PaintApp, SystemClipboard};

/// The default canvas width in pixels.
pub const DEFAULT_WIDTH: u32 = 320;
/// The default canvas height in pixels.
pub const DEFAULT_HEIGHT: u32 = 240;
/// The largest canvas side in pixels.
pub const MAX_CANVAS_SIDE: u32 = 16384;
/// The byte cap on the undo/redo history (64 MiB).
pub const HISTORY_BYTES: usize = 64 * 1024 * 1024;
