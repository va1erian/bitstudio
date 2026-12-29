//! What BitStudio needs of a web page in place of threads.
//!
//! The window of the IDE lives in the page itself, where nothing may take long. What
//! does take long runs in web workers, each the same program in a memory of its own:
//!
//! - [`Worker`] starts one and talks to it. What crosses is data, in the form of
//!   [`wire`].
//! - A worker is told its role when it starts, and [`serve`] lets a [`Role`] answer. It
//!   works in turns, as a worker that waits hears nothing.
//! - Every worker has a copy of the files. What one changes is told to the page, which
//!   tells the others and the storage, always ahead of what is said about it.
//! - [`download`], [`choose`] and [`visit`] stand for the desktop, and [`archive`]
//!   makes one file of a folder.
//! - [`Canvas`] shows a game's picture, enlarged by the browser.
//! - [`Pump`] does small work in turns in the page itself.

pub mod archive;
#[cfg(target_arch = "wasm32")]
mod canvas;
#[cfg(target_arch = "wasm32")]
mod host;
#[cfg(target_arch = "wasm32")]
mod message;
#[cfg(target_arch = "wasm32")]
mod outside;
#[cfg(target_arch = "wasm32")]
mod pump;
#[cfg(target_arch = "wasm32")]
mod role;
pub mod wire;
#[cfg(target_arch = "wasm32")]
mod worker;

#[cfg(target_arch = "wasm32")]
pub use canvas::Canvas;
#[cfg(target_arch = "wasm32")]
pub use host::{Host, open, unstored};
#[cfg(target_arch = "wasm32")]
pub use outside::{choose, download, guard, visit};
#[cfg(target_arch = "wasm32")]
pub use pump::Pump;
#[cfg(target_arch = "wasm32")]
pub use role::{Role, say, serve};
#[cfg(target_arch = "wasm32")]
pub use worker::{Heard, Worker};
