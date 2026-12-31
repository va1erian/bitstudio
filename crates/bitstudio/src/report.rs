//! A summary of what the window shows, for tests.

use serde::Serialize;
use std::cell::RefCell;
use std::rc::Rc;

/// What the window shows now.
#[derive(Clone, Debug, Default, Serialize)]
pub struct State {
    /// The open project's title.
    pub project: Option<String>,
    /// The explorer's files and folders.
    pub files: Vec<String>,
    /// The open tabs: name and whether closing it loses something.
    pub tabs: Vec<(String, bool)>,
    /// The selected tab's name.
    pub current: Option<String>,
    /// The line and column of the caret, from 1, in a tab with a text.
    pub caret: Option<(usize, usize)>,
    /// The title of the guide's page, while the guide is open.
    pub guide: Option<String>,
    /// Whether the guide has a window of its own.
    pub guide_detached: bool,
    /// The keys of the panels that are open.
    pub panels: Vec<String>,
    /// How high the editors are, in design units.
    pub editors_height: f32,
    /// The problems list, as printed.
    pub problems: Vec<String>,
    /// The breakpoints, as `file:line`, with ` if condition` when they have
    /// one.
    pub breakpoints: Vec<String>,
    /// Why the open form refused what was typed.
    pub form_error: Option<String>,
    /// What the pause button under the game is called.
    pub pause_button: String,
    /// The line under the game.
    pub game_status: String,
    /// What the status bar says about the last action.
    pub status: String,
    /// The Debugger panel.
    pub debugger: DebugState,
    /// The rows of the memory page.
    pub memory: Vec<[String; 4]>,
    /// How many checks have finished.
    pub checks: u64,
    /// Whether a check is waiting or running.
    pub checking: bool,
    /// The console's lines.
    pub console: Vec<String>,
    /// The title of the open form.
    pub form: Option<String>,
    /// Whether a build is running.
    pub building: bool,
    /// Frames the running game has shown, or none when nothing runs.
    pub frames: Option<u64>,
    /// The songs and effects listed, while a Sound face is shown.
    pub pieces: Option<Vec<String>>,
    /// What is chosen on it.
    pub sound: Option<String>,
    /// What the line above it says.
    pub remark: Option<String>,
    /// The song, effect or instrument that plays and the frames it has played.
    pub playing: Option<(String, u64)>,
    /// The WAV file that plays and the sample it has come to.
    pub recording: Option<(String, usize)>,
}

/// What the Debugger panel shows.
#[derive(Clone, Debug, Default, Serialize)]
pub struct DebugState {
    /// The lines that say how the game is.
    pub state: Vec<String>,
    /// The calls, as `name file:line`.
    pub calls: Vec<String>,
    /// The call marked in that list.
    pub call: Option<usize>,
    /// The rows of the variables that are in view or can be scrolled to,
    /// indented by their depth.
    pub variables: Vec<String>,
    /// The watches, each starting with `[x]` or `[ ]`.
    pub watches: Vec<String>,
    /// The selected watch.
    pub watch: Option<usize>,
    /// Why the last watch was not added.
    pub problem: String,
    /// The rows of the entities, like those of the variables.
    pub entities: Vec<String>,
    /// The selected row of the entities.
    pub entity: Option<String>,
    /// The rows of the systems, cells joined by `|`, starting with `*` when
    /// the game stops at the system.
    pub systems: Vec<String>,
    /// The line marked as the one the game is stopped at, as `file:line`.
    pub marked: Option<String>,
}

/// Where the window publishes its [`State`] after every message.
pub type Report = Rc<RefCell<State>>;
