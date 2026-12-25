//! A debug run: starting and ending it, the commands that go to the game, the
//! snapshots that come back and the line it is stopped at.

use crate::game::debug::{DebugCommand, Snapshot};
use crate::model::debugger::{resumable, stopped_at};
use crate::ui::form::Form;
use crate::ui::panels;
use crate::ui::state::Studio;
use rivet_compiler::is_sound_file;
use rivet_pc::debug::{Breakpoint, Condition, Go, Reason};
use rivet_project::Target;
use xui::backend::WidgetId;

/// How many commands are remembered.
const REMEMBERED: usize = 64;

/// How many lines around the stopped one are scrolled into view.
const CONTEXT: usize = 4;

/// What tells one stop from another.
fn stop_of(snapshot: &Snapshot) -> impl PartialEq + use<'_> {
    let line = snapshot.stack.first().map(|f| (&f.file, f.line));
    (&snapshot.stopped, line, snapshot.frames)
}

impl Studio {
    /// Every command to the debugged game goes through here.
    pub(crate) fn debug_send(&self, command: DebugCommand) {
        if matches!(command, DebugCommand::Go(_) | DebugCommand::NextFrame) {
            self.debugger.resumed.set(true);
        }
        let mut sent = self.debugger.sent.borrow_mut();
        sent.push(command);
        let excess = sent.len().saturating_sub(REMEMBERED);
        sent.drain(..excess);
    }

    /// Takes what the debugged game says about itself. News of a run that has
    /// ended is dropped.
    pub(crate) fn show_snapshot(&mut self, snapshot: Snapshot) {
        if !self.debugger.active {
            return;
        }
        let resumed = self.debugger.resumed.replace(false);
        let old = self.debugger.snapshot.as_ref();
        let marked = old.and_then(marked);
        let new_stop = snapshot.stopped.is_some()
            && (resumed || old.is_none_or(|old| stop_of(old) != stop_of(&snapshot)));
        self.debugger.snapshot = Some(snapshot);
        self.draw_debugger();
        if self.stop_mark() != marked.as_ref().map(|(file, line)| (&**file, *line)) {
            self.show_markers();
        }
        if new_stop {
            self.show_stop();
        }
    }

    /// The file and line, counting from 1, the game is stopped at.
    pub(crate) fn stop_mark(&self) -> Option<(&str, usize)> {
        let frame = stopped_at(self.debugger.snapshot.as_ref()?)?;
        Some((&frame.file, frame.line as usize))
    }

    /// Opens the file the game stopped in and scrolls to the line. The
    /// keyboard stays where it is, unless that was in a tab now hidden.
    fn show_stop(&mut self) {
        let Some((file, line)) = self.stop_mark() else {
            return;
        };
        let file = file.to_owned();
        if self.form_open.get() {
            return;
        }
        let holder = self.ui.focus_holder();
        let tab = self.current_index();
        if !self.open_text(&file) {
            return;
        }
        self.show_face(false);
        if let Some(page) = self.current_text() {
            let editor = page.editor.get();
            let line = line.saturating_sub(1);
            editor.goto(line.saturating_sub(CONTEXT), 0);
            editor.goto(line + CONTEXT, 0);
            editor.goto(line, 0);
        }
        self.show_caret();
        if let Some(holder) = holder.filter(|&id| tab == self.current_index() || self.beside(id)) {
            self.ui.focus(holder);
        }
    }

    /// Whether `id` is a widget beside the editors, which stays in view when
    /// another tab is shown.
    fn beside(&self, id: WidgetId) -> bool {
        id == self.widgets.game.get().view_id() || self.widgets.debugger.holds(id)
    }

    /// Saves, and starts a debug run of the PC game.
    pub(crate) fn debug_game(&mut self) {
        if self.project.is_none() {
            return;
        }
        let ui = self.ui.clone();
        if self.target() != Target::Pc {
            let text = "The debugger works with the PC target. Choose PC as the target and \
                        debug again.";
            self.open_form(Form::message("Debug", text), &ui);
            return;
        }
        if self.running.building {
            self.say("A build is already running");
            return;
        }
        if !self.save_all(&ui) {
            return;
        }
        self.stop_game();
        self.open_panel(panels::GAME);
        self.open_panel(panels::DEBUGGER);
        self.debugger.active = true;
        self.say("Debugging");
        // The thread that builds and runs the game is to be started here; what
        // is sent next is its first orders.
        let breakpoints = self.debug_breakpoints();
        self.debugger.breakpoints.replace(breakpoints.clone());
        self.debug_send(DebugCommand::Breakpoints(breakpoints));
        self.debug_send(DebugCommand::Watches(self.debugger.watches.clone()));
        self.draw_debugger();
    }

    /// Ends the debug run, if one is on.
    pub(crate) fn end_debugging(&mut self) {
        if !std::mem::take(&mut self.debugger.active) {
            return;
        }
        self.debugger.snapshot = None;
        self.debugger.stale = false;
        self.debugger.resumed.set(false);
        self.draw_debugger();
        self.show_markers();
        self.say("Stopped");
    }

    fn debug_breakpoints(&self) -> Vec<Breakpoint> {
        let all = self.breakpoints.iter().map(|b| Breakpoint {
            file: b.file.to_owned(),
            line: u32::try_from(b.line).unwrap_or(u32::MAX),
            // The form lets only conditions in that can be read.
            condition: b.condition.and_then(|text| Condition::parse(text).ok()),
        });
        all.collect()
    }

    /// Gives a debugged game the breakpoints, if they changed.
    pub(crate) fn sync_breakpoints(&self) {
        // Lines of edited code mean other statements to the running game.
        if !self.debugger.active || self.debugger.stale {
            return;
        }
        let breakpoints = self.debug_breakpoints();
        if *self.debugger.breakpoints.borrow() != breakpoints {
            self.debugger.breakpoints.replace(breakpoints.clone());
            self.debug_send(DebugCommand::Breakpoints(breakpoints));
        }
    }

    /// Notes that the file `name` changed, which may leave the running game
    /// behind.
    pub(crate) fn code_changed(&mut self, name: &str) {
        let code = name.ends_with(".rv") || is_sound_file(name);
        if code && self.debugger.active && !self.debugger.stale {
            self.debugger.stale = true;
            self.draw_debugger();
        }
    }

    /// Goes on, steps or pauses; says why when that cannot be done.
    pub(crate) fn debug_go(&mut self, go: Go) {
        let Some(snapshot) = self.debugger.snapshot.as_ref() else {
            self.say("Nothing is being debugged");
            return;
        };
        let possible = match go {
            Go::Pause => snapshot.stopped.is_none(),
            _ => resumable(snapshot),
        };
        if possible {
            self.debug_send(DebugCommand::Go(go));
        } else if go == Go::Pause {
            self.say("The game is stopped already");
        } else {
            self.say("The game is not stopped where it can go on");
        }
    }

    /// Whether a debugged game waits to be told to go on.
    pub(crate) fn debug_stopped(&self) -> bool {
        self.debugger.snapshot.as_ref().is_some_and(resumable)
    }

    /// Whether a debug run is on.
    pub(crate) fn debugging(&self) -> bool {
        self.debugger.active
    }

    /// Runs a debugged game to the end of its frame.
    pub(crate) fn debug_frame(&mut self) {
        let snapshot = self.debugger.snapshot.as_ref();
        if snapshot.is_some_and(|s| !matches!(s.stopped, Some(Reason::Failed(_)))) {
            self.debug_send(DebugCommand::NextFrame);
        } else {
            self.say("There is no frame to step");
        }
    }
}

/// The stopped line of a snapshot, owned.
fn marked(snapshot: &Snapshot) -> Option<(String, usize)> {
    let frame = stopped_at(snapshot)?;
    Some((frame.file.clone(), frame.line as usize))
}
