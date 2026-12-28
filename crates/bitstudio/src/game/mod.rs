//! The running game.

pub mod debug;
#[cfg(test)]
mod debug_tests;
mod debugged;
#[cfg_attr(target_arch = "wasm32", path = "web.rs")]
#[cfg_attr(not(target_arch = "wasm32"), path = "thread.rs")]
mod link;
mod plain;
mod program;
mod runner;
mod session;
mod shared;
#[cfg(test)]
mod step_tests;

#[cfg(target_arch = "wasm32")]
pub(crate) use link::role;
pub use program::{Command, Options};
pub use session::GameSession;
pub use shared::{Frame, Signal};
