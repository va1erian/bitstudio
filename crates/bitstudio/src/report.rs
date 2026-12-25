//! A summary of what the window shows, for tests.

use std::cell::RefCell;
use std::rc::Rc;

/// What the window shows now.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The open project's title.
    pub project: Option<String>,
    /// The explorer's files and folders.
    pub files: Vec<String>,
    /// The open tabs: name and whether unsaved.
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
    /// The problems list, as printed.
    pub problems: Vec<String>,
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
}

/// Where the window publishes its [`State`] after every message.
pub type Report = Rc<RefCell<State>>;
