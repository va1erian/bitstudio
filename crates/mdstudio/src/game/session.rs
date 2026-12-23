//! One run of a game on its own thread, at 60 frames a second.

use super::shared::{Frame, Shared, Signal};
use crate::jobs::panic_message;
use rivet_machine::audio::Audio;
use rivet_machine::pace::Pacer;
use rivet_machine::{Machine, Pad, picture_png};
use rivet_project::Game;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How the game is run.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// Whether to open the sound device.
    pub sound: bool,
}

/// What the window asks of the game thread.
#[derive(Clone, Debug)]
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

/// A running game. Dropping it stops the thread and waits for it.
pub struct GameSession {
    commands: Option<Sender<Command>>,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl GameSession {
    /// Starts `game`; `notify` is called on the game thread.
    pub fn start(
        game: Game,
        options: Options,
        notify: impl Fn(Signal) + Send + 'static,
    ) -> GameSession {
        let (commands, inbox) = mpsc::channel();
        let shared = Arc::new(Shared::default());
        let worker = shared.clone();
        let thread = std::thread::spawn(move || {
            contained(&notify, || match game.machine() {
                Ok(machine) => Runner {
                    machine,
                    sound: options.sound.then(Audio::open).flatten(),
                    shared: worker,
                    notify: &notify,
                    paused: false,
                    failed: false,
                    frames: 0,
                }
                .run(&inbox),
                Err(error) => notify(Signal::Failed(error.to_string())),
            });
        });
        GameSession {
            commands: Some(commands),
            shared,
            thread: Some(thread),
        }
    }

    /// Sends a command. Does nothing when the thread has ended.
    pub fn send(&self, command: Command) {
        if let Some(commands) = &self.commands {
            let _ = commands.send(command);
        }
    }

    /// Holds the buttons of the two pads.
    pub fn set_pads(&self, pads: [Pad; 2]) {
        self.shared.set_pads(pads);
    }

    /// The newest picture not yet taken.
    pub fn take_frame(&self) -> Option<Frame> {
        self.shared.take_frame()
    }

    /// The log lines not yet taken.
    pub fn take_log(&self) -> Vec<String> {
        self.shared.take_log()
    }

    /// Frames run since the start or the last reset.
    pub fn frames(&self) -> u64 {
        self.shared.frames()
    }

    /// The measured speed in frames per second.
    pub fn speed(&self) -> f32 {
        self.shared.speed()
    }
}

impl Drop for GameSession {
    fn drop(&mut self) {
        // Closing the channel is what ends the loop.
        self.commands = None;
        if let Some(thread) = self.thread.take() {
            // The thread only panics if `notify` does.
            let _ = thread.join();
        }
    }
}

/// Runs `work`, reporting a panic of the machine as a failure of the game.
fn contained(notify: &dyn Fn(Signal), work: impl FnOnce()) {
    if let Err(panic) = catch_unwind(AssertUnwindSafe(work)) {
        let message = panic_message(panic.as_ref());
        notify(Signal::Failed(format!("the machine crashed: {message}")));
    }
}

struct Runner<'a> {
    machine: Box<dyn Machine>,
    sound: Option<Audio>,
    shared: Arc<Shared>,
    notify: &'a dyn Fn(Signal),
    paused: bool,
    failed: bool,
    frames: u64,
}

impl Runner<'_> {
    fn run(mut self, commands: &Receiver<Command>) {
        let mut pacer = Pacer::new(Instant::now());
        let mut samples = Vec::new();
        let mut measured = (Instant::now(), 0_u64);
        loop {
            let waiting = self.paused || self.failed;
            let command = if waiting {
                match commands.recv_timeout(Duration::from_millis(100)) {
                    Ok(command) => Some(command),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            } else {
                match commands.try_recv() {
                    Ok(command) => Some(command),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => return,
                }
            };
            if let Some(command) = command {
                self.obey(command, &mut samples);
                // A frame stepped or a pause lifted starts a new schedule.
                pacer = Pacer::new(Instant::now());
                measured = (Instant::now(), self.frames);
                continue;
            }
            if self.paused || self.failed {
                self.shared.set_speed(0.0);
                continue;
            }
            self.frame(&mut samples);
            std::thread::sleep(pacer.wait(Instant::now()));
            let elapsed = measured.0.elapsed();
            if elapsed >= Duration::from_millis(500) {
                let run = self.frames - measured.1;
                self.shared.set_speed(run as f32 / elapsed.as_secs_f32());
                measured = (Instant::now(), self.frames);
            }
        }
    }

    fn obey(&mut self, command: Command, samples: &mut Vec<[f32; 2]>) {
        match command {
            Command::Pause(paused) => self.paused = paused,
            Command::Step if self.paused && !self.failed => self.frame(samples),
            Command::Step => {}
            Command::Reset => {
                self.machine.reset();
                self.failed = false;
                self.frames = 0;
                self.shared.set_frames(0);
                if self.paused {
                    self.publish();
                }
            }
            Command::Screenshot(path) => {
                let outcome = save(self.machine.as_ref(), &path).map(|()| path);
                (self.notify)(Signal::Saved(outcome));
            }
        }
    }

    fn frame(&mut self, samples: &mut Vec<[f32; 2]>) {
        let outcome = self.machine.step(self.shared.pads());
        if self.shared.put_log(self.machine.take_log()) {
            (self.notify)(Signal::Log);
        }
        match outcome {
            Ok(()) => {
                self.frames += 1;
                self.shared.set_frames(self.frames);
                self.machine.take_audio(samples);
                if let Some(sound) = &self.sound {
                    sound.push(samples);
                }
                samples.clear();
                self.publish();
            }
            Err(error) => {
                self.failed = true;
                (self.notify)(Signal::Failed(error.to_string()));
            }
        }
    }

    fn publish(&self) {
        let (width, height) = self.machine.size();
        let frame = Frame {
            width,
            height,
            rgba: self.machine.picture().to_vec(),
        };
        if self.shared.put_frame(frame) {
            (self.notify)(Signal::Frame);
        }
    }
}

fn save(machine: &dyn Machine, path: &Path) -> Result<(), String> {
    let png = picture_png(machine).map_err(|e| e.to_string())?;
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, png).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempFolder;
    use rivet_project::{TEMPLATES, Target};
    use std::cell::RefCell;

    fn wait(until: impl Fn() -> bool) {
        let start = Instant::now();
        while !until() {
            assert!(start.elapsed() < Duration::from_secs(20), "timed out");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_game_runs_pauses_steps_and_saves_a_screenshot() {
        let folder = TempFolder::new("session");
        let project = TEMPLATES[0].create(folder.path(), "T").unwrap();
        let game = project.build(Target::Pc).unwrap();
        let (send, signals) = mpsc::channel();
        let session = GameSession::start(game, Options::default(), move |signal| {
            let _ = send.send(signal);
        });
        wait(|| session.frames() > 3);
        assert!(session.take_frame().is_some());
        session.send(Command::Pause(true));
        let shot = folder.path().join("shots/a.png");
        session.send(Command::Screenshot(shot.clone()));
        wait(|| {
            signals
                .try_iter()
                .any(|s| s == Signal::Saved(Ok(shot.clone())))
        });
        let paused_at = session.frames();
        session.send(Command::Step);
        wait(|| session.frames() == paused_at + 1);
        session.send(Command::Reset);
        wait(|| session.frames() == 0);
        assert!(shot.is_file());
    }

    #[test]
    fn a_failing_program_reports_its_line() {
        let folder = TempFolder::new("failing");
        let project = TEMPLATES[1].create(folder.path(), "T").unwrap();
        let source = "resource a: [u8; 2] = [0; 2];\nresource i: u16 = 7;\n\
                      system s {\n a[i] = 1;\n}\n";
        std::fs::write(folder.path().join("src/main.rv"), source).unwrap();
        let game = project.build(Target::Pc).unwrap();
        let (send, signals) = mpsc::channel();
        let _session = GameSession::start(game, Options::default(), move |signal| {
            let _ = send.send(signal);
        });
        let failure = signals
            .iter()
            .find_map(|s| match s {
                Signal::Failed(message) => Some(message),
                _ => None,
            })
            .unwrap();
        assert!(failure.starts_with("src/main.rv:4: "), "{failure}");
    }

    #[test]
    fn a_crash_of_the_machine_is_a_failure_of_the_game() {
        let told = RefCell::new(Vec::new());
        contained(&|signal| told.borrow_mut().push(signal), || {
            panic!("bad opcode")
        });
        let failed = Signal::Failed("the machine crashed: bad opcode".into());
        assert_eq!(told.into_inner(), [failed]);
    }
}
