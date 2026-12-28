//! What is run, and how.

use super::debug::DebugCommand;
use super::debugged::Debugged;
use super::plain::Plain;
use super::runner::{Engine, Runner};
use super::shared::{Shared, Signal};
use rivet_pc::debug::DebugImage;
use rivet_project::Game;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

/// How the game is run.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Options {
    /// Whether to open the sound device.
    pub sound: bool,
    /// The file with what the game saves; without one, nothing is kept.
    pub saves: Option<PathBuf>,
}

/// What the window asks of the game thread.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Command {
    /// Stops or goes on.
    Pause(bool),
    /// Runs one frame while paused.
    Step,
    /// Starts the program again.
    Reset,
    /// Writes the current picture as a PNG.
    Screenshot(PathBuf),
}

/// A game to be run.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) enum Program {
    /// On its machine.
    Game(Game),
    /// Under the debugger, which is told these things first.
    Debugged(Box<DebugImage>, Vec<DebugCommand>),
}

impl Program {
    /// Loads it, for its first turn to come.
    pub(super) fn start(
        self,
        options: Options,
        shared: Arc<Shared>,
        notify: Rc<dyn Fn(Signal)>,
    ) -> Result<Runner, String> {
        let engine: Box<dyn Engine> = match self {
            Program::Game(game) => {
                let machine = game.machine().map_err(|error| error.to_string())?;
                Box::new(Plain::new(machine))
            }
            Program::Debugged(image, setup) => {
                let mut debugged = Debugged::new(*image, shared.interrupt_flag());
                for command in setup {
                    debugged.debug(command);
                }
                Box::new(debugged)
            }
        };
        Ok(Runner::new(engine, options, shared, notify))
    }
}
