//! What the window and the thread of a debugged game tell each other.

use rivet_pc::debug::{Breakpoint, Entity, Frame, Go, Reason, System, Variable, Watch};
use serde::{Deserialize, Serialize};

/// What the window asks of the debugger.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum DebugCommand {
    /// Goes on, makes a step or pauses.
    Go(Go),
    /// Goes on to the end of the frame, unless something stops it before.
    NextFrame,
    /// Takes the place of all breakpoints.
    Breakpoints(Vec<Breakpoint>),
    /// Takes the place of all watches.
    Watches(Vec<Watch>),
    /// Stops, or no longer, when the system with this number starts.
    BreakOnSystem(usize, bool),
    /// Shows the locals and watches of this frame of the stack.
    Select(usize),
}

/// The state of a debugged program at one moment.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    /// Why it is stopped; none while it runs.
    pub stopped: Option<Reason>,
    /// The frames run since the start.
    pub frames: u64,
    /// The open functions, the innermost first.
    pub stack: Vec<Frame>,
    /// The frame of the stack that `locals` and `watches` are seen from.
    pub selected: usize,
    /// The names seen in that frame.
    pub locals: Vec<Variable>,
    /// The variables outside functions.
    pub globals: Vec<Variable>,
    /// The value of each watch, or why it has none.
    pub watches: Vec<Result<Variable, String>>,
    /// The entities that exist.
    pub entities: Vec<Entity>,
    /// The names of all components.
    pub components: Vec<String>,
    /// The systems, in the order they run.
    pub systems: Vec<System>,
    /// The line each breakpoint really is on, or none where there is no code.
    pub placed: Vec<Option<u32>>,
}
