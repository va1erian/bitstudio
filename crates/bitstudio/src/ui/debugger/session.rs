//! A debug run: starting and ending it, the commands that go to the game, the
//! snapshots that come back and the line it is stopped at.

use crate::game::GameSession;
use crate::game::debug::{DebugCommand, Snapshot};
use crate::model::debugger::{resumable, stopped_at};
use crate::model::symbols::library;
use crate::ui::debugger::given::Given;
use crate::ui::form::Form;
use crate::ui::msg::{Msg, Purpose};
use crate::ui::panels;
use crate::ui::state::Studio;
use rivet_compiler::is_sound_file;
use rivet_pc::debug::{Breakpoint, Condition, DebugImage, Go, Reason};
use rivet_project::Project;
use std::collections::HashSet;
use xui::Ui;
use xui::backend::WidgetId;
use xui::widget::HasText;

/// How many lines around the stopped one are scrolled into view.
const CONTEXT: usize = 4;

/// What tells one stop from another.
fn stop_of(snapshot: &Snapshot) -> impl PartialEq + use<'_> {
    let line = snapshot.stack.first().map(|f| (&f.file, f.line));
    (&snapshot.stopped, line, snapshot.frames)
}

impl Studio {
    /// Every command to the debugged game goes through here. While the game
    /// is being built there is none, and its setup says the same.
    pub(super) fn debug_send(&self, command: DebugCommand) {
        if matches!(command, DebugCommand::Go(_) | DebugCommand::NextFrame) {
            self.debugger.resumed.set(true);
        }
        if let Some(session) = &self.running.session {
            session.debug(command);
        }
    }

    /// Notes that the game starts again, whose first stop may look like the
    /// one it stands at.
    pub(crate) fn debug_restarting(&mut self) {
        self.debugger.resumed.set(true);
        self.stop_sound();
    }

    /// Takes what the debugged game says about itself.
    pub(crate) fn show_snapshot(&mut self, snapshot: Snapshot) {
        if !self.debugger.active {
            return;
        }
        let resumed = self.debugger.resumed.replace(false);
        let marked = self.stop_mark();
        let old = self.debugger.snapshot.as_ref();
        let first = old.is_none();
        let new_stop = snapshot.stopped.is_some()
            && (resumed || old.is_none_or(|old| stop_of(old) != stop_of(&snapshot)));
        self.follow_in_game_panel(&snapshot);
        self.debugger.snapshot = Some(snapshot);
        self.draw_debugger();
        if self.stop_mark() != marked {
            self.show_markers();
        }
        if new_stop {
            self.show_stop();
        }
        if first {
            self.say_where_placed();
        }
    }

    /// Has the line under the game and its pause button say how it is.
    fn follow_in_game_panel(&self, snapshot: &Snapshot) {
        let status = match &snapshot.stopped {
            None => "Running".to_owned(),
            Some(Reason::Failed(_)) => "Stopped on an error; press Reset to start again".to_owned(),
            Some(_) => format!("Stopped at frame {}", snapshot.frames),
        };
        let label = self.widgets.game_status.get();
        if label.text() != status {
            self.set_game_status(&status);
        }
        let button = if resumable(snapshot) {
            "Resume"
        } else {
            "Pause"
        };
        let pause = self.widgets.pause.get();
        if pause.text() != button {
            pause.set_text(button);
        }
    }

    /// Says so when a breakpoint is not on the line it was set on.
    fn say_where_placed(&self) {
        let Some(snapshot) = &self.debugger.snapshot else {
            return;
        };
        let given = self.debugger.given.borrow();
        // One that was removed names no file, and nothing is said of it.
        let all = given.list.iter().zip(&snapshot.placed);
        let mut all = all.filter(|(asked, _)| !asked.file.is_empty());
        let Some((asked, placed)) = all.find(|(asked, placed)| **placed != Some(asked.line)) else {
            return;
        };
        let place = format!("{}:{}", asked.file, asked.line);
        self.say(&match placed {
            Some(line) => format!("The breakpoint at {place} stops at line {line}"),
            None => format!("The breakpoint at {place} has no code to stop at"),
        });
    }

    /// The file and line, counting from 1, the game is stopped at, as they are
    /// called and numbered now. None if the line was edited away.
    pub(crate) fn stop_mark(&self) -> Option<(String, usize)> {
        let frame = stopped_at(self.debugger.snapshot.as_ref()?)?;
        let moves = &self.debugger.moves;
        let line = moves.now(&frame.file, frame.line as usize)?;
        Some((moves.name(&frame.file), line))
    }

    /// Goes to a line of the running game's code, where it is now. A file that
    /// is gone is only told of.
    pub(super) fn go_to_built(&mut self, file: &str, line: usize) {
        let name = self.debugger.moves.name(file);
        // The line of one edited away is where it was.
        let line = self.debugger.moves.now(file, line).unwrap_or(line);
        if !self.gone(&name) {
            self.go_to(&name, line, 1);
        }
    }

    /// Whether there is no file `name` to show any more, which is then said.
    fn gone(&self, name: &str) -> bool {
        let open = self.tabs.iter().any(|tab| tab.name() == name);
        let kept = |project: &Project| rivet_files::is_file(&project.root().join(name));
        let gone = !open && library(name).is_none() && !self.project.as_ref().is_some_and(kept);
        if gone {
            self.say(&format!("{name} is no longer there"));
        }
        gone
    }

    /// Opens the file the game stopped in and scrolls to the line. The
    /// keyboard stays where it is, unless that was in a tab now hidden.
    fn show_stop(&mut self) {
        let Some((file, line)) = self.stop_mark() else {
            return;
        };
        if self.form_open.get() || self.gone(&file) {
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
        if self.target().is_console() {
            let text = "The debugger works with the PC target. Choose PC as the target and \
                        debug again.";
            self.open_form(Form::message("Debug", text), &ui);
            return;
        }
        if self.running.building.is_some() {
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
        // The lines of the files as they are built.
        self.debugger.moves = Default::default();
        self.debugger.given.replace(self.all_breakpoints());
        self.running.run_wanted = true;
        self.start_build(vec![self.target()], None, Purpose::Debug);
        self.draw_debugger();
    }

    /// Starts the built program, told what to watch for before its first
    /// instruction.
    pub(crate) fn start_debugging(&mut self, image: DebugImage, ui: &Ui<Msg>) {
        // Breakpoints set during the build count too.
        self.update_given();
        let mut setup = vec![
            DebugCommand::Breakpoints(self.debugger.given.borrow().list.clone()),
            DebugCommand::Watches(self.debugger.watches.clone()),
        ];
        let info = image.info();
        for (number, system) in info.systems.iter().enumerate() {
            let func = info.funcs.get(system.func.index()).and_then(Option::as_ref);
            if func.is_some_and(|f| self.debugger.system_stops.contains(&f.name)) {
                setup.push(DebugCommand::BreakOnSystem(number, true));
            }
        }
        self.play(self.targets().kind().pc(), ui, |options, notify| {
            GameSession::start_debug(image, setup, options, notify)
        });
        self.say("Debugging");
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
    }

    /// The window's breakpoints, as a game built from its files takes them.
    fn all_breakpoints(&self) -> Given {
        let mut given = Given::default();
        for b in self.breakpoints.iter() {
            given.ids.push(b.id);
            given.list.push(Breakpoint {
                file: b.file.to_owned(),
                line: u32::try_from(b.line).unwrap_or(u32::MAX),
                // The form lets only conditions in that can be read.
                condition: b.condition.and_then(|text| Condition::parse(text).ok()),
            });
        }
        given
    }

    /// Brings the list for the game up to date; true if it changed. Lines of
    /// edited code mean other statements to the running game, so that then
    /// breakpoints are only taken away.
    fn update_given(&self) -> bool {
        let now = if self.debugger.stale {
            let kept: HashSet<u64> = self.breakpoints.iter().map(|b| b.id).collect();
            let given = self.debugger.given.borrow();
            given.without_removed(|id| kept.contains(&id))
        } else {
            self.all_breakpoints()
        };
        let changed = *self.debugger.given.borrow() != now;
        self.debugger.given.replace(now);
        changed
    }

    /// Gives a debugged game the breakpoints, if they changed.
    pub(crate) fn sync_breakpoints(&self) {
        let running = self.running.session.is_some();
        if self.debugger.active && running && self.update_given() {
            let list = self.debugger.given.borrow().list.clone();
            self.debug_send(DebugCommand::Breakpoints(list));
        }
    }

    /// Notes that the file `name` changed, which may leave the running game
    /// behind.
    pub(crate) fn code_changed(&mut self, name: &str) {
        if is_code(name) {
            self.code_is_newer();
        }
    }

    /// Notes that the running game is older than the code.
    pub(crate) fn code_is_newer(&mut self) {
        if self.debugger.active && !self.debugger.stale {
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
            if go != Go::Pause {
                self.stop_sound();
            }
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
            self.stop_sound();
            self.debug_send(DebugCommand::NextFrame);
        } else {
            self.say("There is no frame to step");
        }
    }
}

/// Whether the file `name` is part of the program that is built.
pub(crate) fn is_code(name: &str) -> bool {
    name.ends_with(".rv") || is_sound_file(name)
}
