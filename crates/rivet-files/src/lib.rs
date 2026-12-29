//! The files and the clock of whatever the tools run on.
//!
//! On a PC [`fs`] is `std::fs`, and [`replace`] saves a file whole or not at all. A
//! web page has no files: there [`fs`] is a tree in memory with the same functions,
//! which notes every [change](tree::Change) for the page to store and to hand to its
//! workers. `rivet` code uses [`fs`], [`is_file`], [`is_folder`], [`exists`] and
//! [`time`] of this crate, never those of `std`, which fail or panic in a page.

use std::path::Path;

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
mod replace;
#[cfg(any(test, all(target_arch = "wasm32", target_os = "unknown")))]
pub mod tree;
pub mod versions;

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub use replace::{create_new, replace};
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub use std::fs;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub use tree as fs;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub use tree::{create_new, replace};

/// `std::time`, with a clock that runs in a page, too.
pub mod time {
    pub use web_time::{Duration, Instant};
}

/// Whether `path` is a file.
pub fn is_file(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|data| data.is_file())
}

/// Whether `path` is a folder.
pub fn is_folder(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|data| data.is_dir())
}

/// Whether there is something at `path`.
pub fn exists(path: &Path) -> bool {
    fs::metadata(path).is_ok()
}
