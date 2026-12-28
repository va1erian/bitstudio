//! The window that shows a figure while it moves, over the model in [`crate::figure`].

mod layout;
mod paint;
mod state;
mod watched;
mod window;

pub use window::{FigureMsg, FigureWindow, open_figure};
