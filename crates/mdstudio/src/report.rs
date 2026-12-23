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
    /// The problems list, as printed.
    pub problems: Vec<String>,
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
}

/// Where the window publishes its [`State`] after every message.
pub type Report = Rc<RefCell<State>>;
