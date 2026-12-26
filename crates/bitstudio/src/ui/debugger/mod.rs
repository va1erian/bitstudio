//! The Debugger panel and the window's side of a debugged game.
//!
//! A debug run builds and starts the program ([`Studio::debug_game`]); every
//! command goes to it through `debug_send`, and what it says comes back as
//! snapshots, given to [`Studio::show_snapshot`].

mod given;
mod layout;
mod report;
mod session;
mod show;

pub(super) use layout::{Widgets, panel};
pub(super) use session::is_code;

use super::state::Studio;
use crate::game::debug::{DebugCommand, Snapshot};
use crate::model::debugger::{CallRow, Node, Opened, SystemRow, watches};
use crate::model::moves::Moves;
use given::Given;
use rivet_pc::debug::Watch;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

/// Something done on the Debugger panel.
#[derive(Clone, Debug)]
pub enum DebuggerMsg {
    /// A row of the variables was opened or closed.
    VariableToggled(usize, bool),
    /// A row of the entities was opened or closed.
    EntityToggled(usize, bool),
    /// A call was chosen.
    CallChosen(usize),
    /// The text of the watch input changed.
    WatchTyped(String),
    /// Return was pressed; it adds a watch when the input has the keyboard.
    Enter,
    /// Watch what the input says.
    WatchAdd,
    /// The box of a watch was ticked or cleared.
    WatchTicked(usize, bool),
    /// Remove the selected watch.
    WatchRemove,
    /// Remove every watch.
    WatchRemoveAll,
    /// The component whose entities alone are shown; row 0 is all of them.
    EntityFilter(usize),
    /// A row of the systems was chosen.
    SystemChosen(usize),
    /// Stop, or no longer, when the selected row's system begins.
    SystemTicked(bool),
}

/// What the widgets of the panel show now, so that only changes reach them.
#[derive(Default)]
struct Shown {
    state: Vec<String>,
    /// Whether going on, and whether pausing, is possible.
    buttons: Option<(bool, bool)>,
    calls: Vec<CallRow>,
    /// The call marked in the list.
    call: Option<usize>,
    variables: Vec<Node>,
    watches: Vec<Node>,
    /// The names in the chooser, once it is made.
    components: Option<Vec<String>>,
    entities: Vec<Node>,
    systems: Vec<SystemRow>,
    /// The label and state of the box under the systems.
    system_box: Option<(String, bool, bool)>,
    problem: String,
}

/// What the window knows about debugging.
#[derive(Default)]
pub(super) struct Debugger {
    /// Whether a debug run is on: snapshots are shown until it ends.
    active: bool,
    snapshot: Option<Snapshot>,
    /// The names of the systems to stop at.
    system_stops: BTreeSet<String>,
    given: RefCell<Given>,
    /// Where the lines of the built files are now.
    moves: Moves,
    watches: Vec<Watch>,
    /// Whether code was edited since the build.
    stale: bool,
    /// Set when the game was told to go on, so that the next stop is shown
    /// even if it looks like the last one.
    resumed: Cell<bool>,
    variables_opened: Opened,
    entities_opened: Opened,
    /// The component the entities are filtered by.
    filter: Option<String>,
    /// The text in the watch input.
    typed: String,
    /// Why the last watch was not added.
    problem: String,
    shown: Shown,
}

impl Debugger {
    /// Follows a change of a file's text, so that a line of the running game
    /// is still found in it.
    pub(super) fn text_edited(&mut self, file: &str, old: &str, new: &str) {
        if self.active {
            self.moves.edited(file, old, new);
        }
    }

    /// Follows a file or folder that was renamed.
    pub(super) fn renamed(&mut self, from: &str, to: &str) {
        if self.active {
            self.moves.renamed(from, to);
        }
    }
}

impl Studio {
    pub(super) fn debugger_message(&mut self, message: DebuggerMsg) {
        let debugger = &mut self.debugger;
        match message {
            DebuggerMsg::VariableToggled(row, open) => {
                if let Some(node) = debugger.shown.variables.get_mut(row) {
                    debugger.variables_opened.set(node, open);
                    node.open = open;
                }
            }
            DebuggerMsg::EntityToggled(row, open) => {
                if let Some(node) = debugger.shown.entities.get_mut(row) {
                    debugger.entities_opened.set(node, open);
                    node.open = open;
                }
            }
            DebuggerMsg::CallChosen(row) => self.choose_call(row),
            DebuggerMsg::WatchTyped(text) => debugger.typed = text,
            DebuggerMsg::Enter => {
                let input = self.widgets.debugger.watch_input.get().id();
                if self.ui.focus_holder() == Some(input) {
                    self.add_watch();
                }
            }
            DebuggerMsg::WatchAdd => self.add_watch(),
            DebuggerMsg::WatchTicked(row, on) => self.tick_watch(row, on),
            DebuggerMsg::WatchRemove => self.remove_watch(),
            DebuggerMsg::WatchRemoveAll => self.remove_all_watches(),
            DebuggerMsg::EntityFilter(row) => {
                let names = debugger.shown.components.as_deref().unwrap_or_default();
                debugger.filter = row.checked_sub(1).and_then(|i| names.get(i)).cloned();
                self.draw_debugger();
            }
            DebuggerMsg::SystemChosen(row) => self.choose_system(row),
            DebuggerMsg::SystemTicked(on) => self.tick_system(on),
        }
    }

    /// Goes to the line of a call and asks to see its variables.
    fn choose_call(&mut self, row: usize) {
        let Some(snapshot) = &self.debugger.snapshot else {
            return;
        };
        let Some(frame) = snapshot.stack.get(row) else {
            return;
        };
        let (file, line) = (frame.file.clone(), frame.line as usize);
        self.debug_send(DebugCommand::Select(row));
        self.go_to_built(&file, line);
    }

    fn add_watch(&mut self) {
        let debugger = &mut self.debugger;
        match watches::add(&mut debugger.watches, &debugger.typed) {
            Ok(()) => {
                debugger.typed.clear();
                debugger.problem.clear();
                self.widgets.debugger.clear_input();
                self.watches_changed();
            }
            Err(problem) => {
                debugger.problem = problem;
                self.draw_debugger();
            }
        }
    }

    fn tick_watch(&mut self, row: usize, on: bool) {
        if let Some(watch) = self.debugger.watches.get_mut(row) {
            watch.stop = on;
            // The tree has ticked the box already.
            if let Some(node) = self.debugger.shown.watches.get_mut(row) {
                node.checked = on;
            }
            self.watches_changed();
        }
    }

    fn remove_watch(&mut self) {
        let selected = self.widgets.debugger.watches.get().selected();
        let debugger = &mut self.debugger;
        let Some(row) = selected.filter(|&row| row < debugger.watches.len()) else {
            return;
        };
        debugger.watches.remove(row);
        if let Some(snapshot) = &mut debugger.snapshot
            && row < snapshot.watches.len()
        {
            // The values stay beside their watches until the next snapshot.
            drop(snapshot.watches.remove(row));
        }
        self.watches_changed();
    }

    fn remove_all_watches(&mut self) {
        self.debugger.watches.clear();
        if let Some(snapshot) = &mut self.debugger.snapshot {
            snapshot.watches.clear();
        }
        self.watches_changed();
    }

    fn watches_changed(&mut self) {
        if self.debugger.active {
            self.debug_send(DebugCommand::Watches(self.debugger.watches.clone()));
        }
        self.draw_debugger();
    }

    /// Goes to the query or system of a row of the table.
    fn choose_system(&mut self, row: usize) {
        let Some(system) = self.debugger.shown.systems.get(row) else {
            return;
        };
        let (file, line) = (system.file.clone(), system.line as usize);
        self.draw_debugger();
        self.go_to_built(&file, line);
    }

    fn tick_system(&mut self, on: bool) {
        let selected = self.widgets.debugger.systems.get().selected();
        let row = selected.and_then(|row| self.debugger.shown.systems.get(row));
        let Some(system) = row.map(|row| row.system) else {
            return;
        };
        // The box has changed by itself.
        if let Some((_, checked, _)) = &mut self.debugger.shown.system_box {
            *checked = on;
        }
        if let Some(snapshot) = &mut self.debugger.snapshot
            && let Some(found) = snapshot.systems.get_mut(system)
        {
            found.breaks = on;
            if on {
                self.debugger.system_stops.insert(found.name.clone());
            } else {
                self.debugger.system_stops.remove(&found.name);
            }
        }
        self.debug_send(DebugCommand::BreakOnSystem(system, on));
        self.draw_debugger();
    }

    /// Forgets the watches and what was open, with the project.
    pub(super) fn forget_debugging(&mut self) {
        self.debugger.watches.clear();
        self.debugger.system_stops.clear();
        self.debugger.variables_opened = Opened::default();
        self.debugger.entities_opened = Opened::default();
        self.debugger.filter = None;
        self.debugger.problem.clear();
        self.debugger.typed.clear();
        self.widgets.debugger.clear_input();
        self.draw_debugger();
    }
}
