//! Building, and running the game in the window or in another emulator.

use super::form::Form;
use super::msg::{Msg, Purpose};
use super::outside::{PROGRAMS, take_file};
use super::panels;
use super::state::Studio;
use crate::game::{Command, GameSession, Options, Signal};
use crate::jobs::{BuildOutcome, BuildRequest, Export};
use crate::model::command;
use rivet_machine::keys::{self, Key};
use rivet_project::Target;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use xui::Ui;
use xui::widget::HasText;

/// How the game thread tells the window that there is news.
type Notify = Box<dyn Fn(Signal) + Send>;

/// How often the status under the game is refreshed, in frames. A page passes the whole
/// window on to the graphics card for it, 33 MB on a 4K display.
const STATUS_EVERY: u64 = if cfg!(target_arch = "wasm32") { 60 } else { 15 };

/// The running game and the build that may start it.
#[derive(Default)]
pub struct Running {
    pub(super) session: Option<GameSession>,
    /// Counts the games started, to drop the news of a stopped one.
    run: u64,
    /// What the build in progress is for, if there is one.
    pub(super) building: Option<Purpose>,
    /// Whether the build in progress is still to be run when it is done.
    pub(super) run_wanted: bool,
    /// The machine of the running game.
    target: Option<Target>,
    pub(super) paused: bool,
    held: HashSet<Key>,
    status_frame: u64,
}

impl Studio {
    pub(super) fn start_build(
        &mut self,
        targets: Vec<Target>,
        export: Option<Export>,
        purpose: Purpose,
    ) {
        let Some(project) = &self.project else {
            return;
        };
        if self.running.building.is_some() {
            self.say("A build is already running");
            return;
        }
        self.running.building = Some(purpose);
        let request = BuildRequest {
            root: project.root().to_owned(),
            targets,
            export,
            debug: purpose == Purpose::Debug,
        };
        let names: Vec<&str> = request.targets.iter().map(|t| t.title()).collect();
        self.log(format!("Building for {}…", names.join(", ")));
        self.say("Building…");
        self.builder.request(request);
    }

    pub(super) fn build_games(&mut self, all: bool, ui: &Ui<Msg>) {
        if self.save_all(ui) {
            let targets = if all {
                self.targets().list().to_vec()
            } else {
                vec![self.target()]
            };
            self.start_build(targets, None, Purpose::Build);
        }
    }

    pub(super) fn export_program(&mut self, ui: &Ui<Msg>) {
        let missing = "The player program that PC games are made of is not next to \
                       BitStudio. Build it with: cargo build -p rivet-player";
        let name = rivet_project::player_name();
        self.export(name, Export::Program, missing, ui);
    }

    pub(super) fn export_web_page(&mut self, ui: &Ui<Msg>) {
        let missing = "The player page that web games are made of is not next to \
                       BitStudio. Build it with: python tools/build_web_player.py";
        self.export(rivet_project::WEB_PLAYER, Export::Page, missing, ui);
    }

    /// Builds the PC game and makes `export` of it with the player `name`, or
    /// says it is `missing`.
    fn export(
        &mut self,
        name: impl AsRef<Path>,
        export: fn(PathBuf) -> Export,
        missing: &str,
        ui: &Ui<Msg>,
    ) {
        if self.project.is_none() {
            return;
        }
        let player = self.players.as_ref().map(|folder| folder.join(name));
        let Some(player) = player.filter(|p| rivet_files::is_file(p)) else {
            let missing = match PROGRAMS {
                true => missing,
                false => {
                    "The players that games are exported with are not loaded yet. If they do not \
                     come, load the page again."
                }
            };
            self.open_form(Form::message("Cannot export", missing), ui);
            return;
        };
        if self.save_all(ui) {
            let pc = self.targets().kind().pc();
            self.start_build(vec![pc], Some(export(player)), Purpose::Build);
        }
    }

    pub(super) fn run_game(&mut self, ui: &Ui<Msg>) {
        if self.running.building.is_some() {
            self.say("A build is already running");
        } else if self.project.is_some() && self.save_all(ui) {
            self.stop_game();
            self.open_panel(panels::GAME);
            self.running.run_wanted = true;
            self.start_build(vec![self.target()], None, Purpose::Run);
        }
    }

    pub(super) fn external_emulator(&mut self, ui: &Ui<Msg>) {
        if self.project.is_none() {
            return;
        }
        let target = self.target();
        if !target.is_console() {
            let text = "PC games are not ROMs. Choose a console as the target first.";
            self.open_form(Form::message("External emulator", text), ui);
        } else if PROGRAMS && !self.settings.emulators.contains_key(target.id()) {
            self.emulators_form(ui);
        } else if self.save_all(ui) {
            self.start_build(vec![target], None, Purpose::Emulator);
        }
    }

    pub(super) fn built(&mut self, outcome: BuildOutcome, ui: &Ui<Msg>) {
        let Some(purpose) = self.running.building.take() else {
            return;
        };
        // The project may have been closed while it was built.
        let current = self.project.as_ref().map(|p| p.root());
        if current != Some(outcome.root.as_path()) {
            return;
        }
        self.log_lines(outcome.lines);
        self.refresh_tree();
        if !outcome.problems.is_empty() {
            self.say("Build failed");
            self.set_problems(outcome.problems);
            self.widgets.bottom.get().select(0);
            if purpose == Purpose::Debug {
                self.end_debugging();
            }
            return;
        }
        self.say("Build finished");
        if let Some(image) = outcome.debug {
            if self.running.run_wanted {
                self.start_debugging(image, ui);
            }
            return;
        }
        if let Some(made) = &outcome.exported {
            self.hand_over(made);
        }
        let Some((game, path)) = outcome.games.into_iter().next() else {
            return;
        };
        let target = game.target;
        match purpose {
            Purpose::Build => self.widgets.bottom.get().select(1),
            Purpose::Run if !self.running.run_wanted => {}
            Purpose::Run => {
                self.play(target, ui, |options, notify| {
                    GameSession::start(game, options, notify)
                });
                self.say("Running");
            }
            // A debug build makes no game file, and was dealt with above.
            Purpose::Debug => {}
            Purpose::Emulator if !PROGRAMS => self.hand_over(&path),
            Purpose::Emulator => self.start_emulator(target, &path, ui),
        }
    }

    /// Makes the session that `start` starts the running game.
    pub(super) fn play(
        &mut self,
        target: Target,
        ui: &Ui<Msg>,
        start: impl FnOnce(Options, Notify) -> GameSession,
    ) {
        self.stop_sound();
        self.running.target = Some(target);
        self.running.run += 1;
        let run = self.running.run;
        let proxy = ui.proxy();
        let options = Options {
            sound: self.settings.sound,
            saves: self.project.as_ref().map(|p| p.save_file(target)),
        };
        let notify: Notify = Box::new(move |signal| {
            let _ = proxy.send(Msg::Game(run, signal));
        });
        self.running.session = Some(start(options, notify));
        self.running.paused = false;
        self.running.held.clear();
        self.widgets.pause.get().set_text("Pause");
        self.set_game_status("Starting…");
        if !self.form_open.get() {
            self.widgets.game.get().focus();
        }
    }

    /// Gives the user a file that was made.
    fn hand_over(&mut self, path: &Path) {
        if let Err(problem) = take_file(path) {
            self.log(problem);
        }
    }

    fn start_emulator(&mut self, target: Target, rom: &Path, ui: &Ui<Msg>) {
        let line = self.settings.emulators.get(target.id());
        let Some(line) = line else {
            return;
        };
        let rom = std::path::absolute(rom).unwrap_or_else(|_| rom.to_owned());
        let outcome = command::with_rom(line, &rom).and_then(|words| {
            let (program, arguments) = words.split_first().ok_or("no program")?;
            std::process::Command::new(program)
                .args(arguments)
                .spawn()
                .map_err(|e| format!("cannot start {program}: {e}"))
        });
        match outcome {
            Ok(mut child) => {
                self.log(format!("Opened {} in the emulator", rom.display()));
                // Collect the process when it ends so that it does not linger.
                std::thread::spawn(move || child.wait());
            }
            // A form being filled in is not replaced.
            Err(problem) if self.form.is_some() => self.log(problem),
            Err(problem) => self.open_form(Form::message("External emulator", &problem), ui),
        }
    }

    pub(super) fn stop_game(&mut self) {
        let cancelled =
            std::mem::take(&mut self.running.run_wanted) && self.running.building.is_some();
        if cancelled {
            self.say(if self.debugging() {
                "Debugging cancelled"
            } else {
                "Run cancelled"
            });
        }
        // Dropping the session stops the thread and waits for it.
        if self.running.session.take().is_some() {
            self.set_game_status("Stopped");
            self.say("Stopped");
        }
        self.running.held.clear();
        self.widgets.pause.get().set_text("Pause");
        self.end_debugging();
    }

    pub(super) fn pause_game(&mut self) {
        if self.running.session.is_some() && self.running.paused {
            // The game is about to be heard again.
            self.stop_sound();
        }
        let Some(session) = &self.running.session else {
            return;
        };
        self.running.paused = !self.running.paused;
        session.send(Command::Pause(self.running.paused));
        let (button, status) = if self.running.paused {
            let status = format!("Paused at frame {}", session.frames());
            ("Resume", status)
        } else {
            ("Pause", "Running".to_owned())
        };
        self.widgets.pause.get().set_text(button);
        self.say(if self.running.paused {
            "Paused"
        } else {
            "Running"
        });
        self.set_game_status(&status);
    }

    pub(super) fn step_game(&mut self) {
        if self.running.session.is_some() && !self.running.paused {
            self.pause_game();
        }
        if let Some(session) = &self.running.session {
            session.send(Command::Step);
        }
    }

    pub(super) fn reset_game(&mut self) {
        if self.debugging() {
            self.debug_restarting();
        }
        if let Some(session) = &self.running.session {
            session.send(Command::Reset);
        }
    }

    pub(super) fn screenshot(&mut self) {
        let (Some(session), Some(project), Some(target)) =
            (&self.running.session, &self.project, self.running.target)
        else {
            self.say("Run the game to take a screenshot of it");
            return;
        };
        let name = format!(
            "{}-{}-{}.png",
            project.manifest.file_name(),
            target.id(),
            session.frames()
        );
        let path = project.root().join("build").join("screenshots").join(name);
        session.send(Command::Screenshot(path));
    }

    pub(super) fn game_signal(&mut self, run: u64, signal: Signal) {
        if run != self.running.run {
            return;
        }
        // While debugging, the status under the game follows the snapshots.
        let debugging = self.debugging();
        let Some(session) = &self.running.session else {
            return;
        };
        match signal {
            Signal::Frame => {
                let (frames, speed) = (session.frames(), session.speed());
                if let Some(frame) = session.take_frame() {
                    self.widgets.game.get().show(frame);
                }
                if self.running.paused {
                    self.set_game_status(&format!("Paused at frame {frames}"));
                } else if !debugging
                    && (frames >= self.running.status_frame + STATUS_EVERY
                        || frames < self.running.status_frame)
                {
                    self.running.status_frame = frames;
                    self.set_game_status(&format!("{speed:.0} fps, frame {frames}"));
                }
            }
            Signal::Log => {
                let lines = session.take_log();
                self.log_lines(lines);
            }
            Signal::Failed(problem) => {
                let again = if debugging { "Reset" } else { "Run" };
                self.set_game_status(&format!(
                    "Stopped on an error; press {again} to start again"
                ));
                self.log(problem);
                self.widgets.bottom.get().select(1);
            }
            Signal::Unread(problem) => {
                self.log(format!("{problem}. It is copied before it is saved over."));
                self.say("The saved game could not be read");
                self.widgets.bottom.get().select(1);
            }
            Signal::Saved(Ok(path)) => {
                self.log(format!("Saved {}", path.display()));
                self.hand_over(&path);
            }
            Signal::Saved(Err(problem)) => self.log(problem),
            Signal::Debug => {
                if let Some(snapshot) = session.take_snapshot() {
                    self.show_snapshot(snapshot);
                }
            }
        }
    }

    pub(super) fn pad_key(&mut self, key: Key, down: bool) {
        if down {
            self.running.held.insert(key);
        } else {
            self.running.held.remove(&key);
        }
        self.send_pads();
    }

    pub(super) fn release_pads(&mut self) {
        self.running.held.clear();
        self.send_pads();
    }

    fn send_pads(&self) {
        if let Some(session) = &self.running.session {
            session.set_pads(keys::pads(|key| self.running.held.contains(&key)));
        }
    }
}
