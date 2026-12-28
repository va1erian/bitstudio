//! Playing a machine in a desktop window.
//!
//! Player one: arrows, Z/X/C for A/B/C, Enter for Start. Player two: WASD and
//! 1/2/3. Keys are taken by their place on a US keyboard, so they stay
//! together on every layout. F1 opens the settings, which a line on the first
//! frames says: there the keys can be changed and tried. F2 switches the look of a cathode ray tube, F3
//! enlarging by whole factors only, F11 borderless fullscreen; F5 resets and
//! Escape quits. Game controllers play too, as [`crate::gamepad`] says.
//! Setting `RIVET_AUTOCLOSE_MS` closes the window by itself
//! after that long, for smoke tests, and opens it without taking the focus.
//!
//! A machine that fails leaves the window open with the reason on it. A save
//! that fails holds the game on a screen that says why, until Start; one that
//! fails as the window closes keeps it open until it is closed again.

mod app;
mod bindings;
mod canvas;
mod game;
mod input;
mod key_names;
mod menu;
mod menu_view;
mod message;
mod notice;
mod reminder;
#[cfg(test)]
mod save_tests;
mod settings;
mod surface;

use crate::audio::Audio;
use crate::{Machine, MachineError, SaveFile};
use app::App;
use game::Game;
pub use settings::SettingsFile;
use std::time::Duration;
use winit::event_loop::EventLoop;

/// The environment variable that closes the window after some milliseconds.
const AUTOCLOSE: &str = "RIVET_AUTOCLOSE_MS";

/// Opens a resizable window `scale` times the picture's size (1 to 8) and
/// runs `machine` in it at 60 frames a second until it is closed. Without a
/// sound device it runs silent. Logged lines go to standard output. What the game
/// saves is kept in `saves`, or forgotten without one. The keys and the look the player
/// chose are kept in `settings`. Must be called on the main thread, and only once in
/// a process.
///
/// # Errors
///
/// When the window cannot be used or the machine fails; a failure of the
/// machine is returned once the player has closed the window that shows it.
pub fn run_window(
    machine: Box<dyn Machine>,
    title: &str,
    scale: u32,
    saves: Option<SaveFile>,
    settings: SettingsFile,
) -> Result<(), MachineError> {
    let event_loop = EventLoop::new().map_err(failed)?;
    let autoclose = autoclose(std::env::var(AUTOCLOSE).ok().as_deref());
    let game = Game::new(machine, Audio::open(), saves);
    let mut app = App::new(game, title, scale.clamp(1, 8), autoclose, settings);
    event_loop.run_app(&mut app).map_err(failed)?;
    app.into_result()
}

/// A problem with the window or the graphics behind it.
fn failed(error: impl std::fmt::Display) -> MachineError {
    MachineError(format!("window: {error}"))
}

/// How long `RIVET_AUTOCLOSE_MS` asks the window to stay open.
fn autoclose(value: Option<&str>) -> Option<Duration> {
    value?.trim().parse().ok().map(Duration::from_millis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autoclose_wants_a_number() {
        assert_eq!(autoclose(Some(" 250 ")), Some(Duration::from_millis(250)));
        assert_eq!(autoclose(Some("soon")), None);
        assert_eq!(autoclose(None), None);
    }
}
