//! One run of a game on its own thread, at 60 frames a second.

use super::debug::{DebugCommand, Snapshot};
use super::debugged::Debugged;
use super::plain::Plain;
use super::runner::{Engine, Order, Runner, contained};
use super::shared::{Frame, Shared, Signal};
use rivet_machine::Pad;
use rivet_pc::debug::DebugImage;
use rivet_project::Game;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

/// How the game is run.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Whether to open the sound device.
    pub sound: bool,
    /// The file with what the game saves; without one, nothing is kept.
    pub saves: Option<PathBuf>,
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
    orders: Option<Sender<Order>>,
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
        GameSession::spawn(notify, move |orders, shared, notify| match game.machine() {
            Ok(machine) => {
                let mut plain = Plain::new(machine);
                Runner::new(&mut plain, options, shared, notify).run(orders);
            }
            Err(error) => notify(Signal::Failed(error.to_string())),
        })
    }

    /// Starts `image` under the debugger. `setup` is obeyed before the first
    /// instruction runs, so that breakpoints in `on start` work.
    pub fn start_debug(
        image: DebugImage,
        setup: Vec<DebugCommand>,
        options: Options,
        notify: impl Fn(Signal) + Send + 'static,
    ) -> GameSession {
        GameSession::spawn(notify, move |orders, shared, notify| {
            let mut debugged = Debugged::new(image, shared.interrupt_flag());
            for command in setup {
                debugged.debug(command);
            }
            Runner::new(&mut debugged, options, shared, notify).run(orders);
        })
    }

    /// Runs `work` on a new thread, with what connects it to the session.
    fn spawn<N: Fn(Signal) + Send + 'static>(
        notify: N,
        work: impl FnOnce(&Receiver<Order>, Arc<Shared>, &dyn Fn(Signal)) + Send + 'static,
    ) -> GameSession {
        let (orders, inbox) = mpsc::channel();
        let shared = Arc::new(Shared::default());
        let worker = shared.clone();
        let thread = std::thread::spawn(move || {
            contained(&notify, || work(&inbox, worker, &notify));
        });
        GameSession {
            orders: Some(orders),
            shared,
            thread: Some(thread),
        }
    }

    /// Sends a command. Does nothing when the thread has ended.
    pub fn send(&self, command: Command) {
        self.order(Order::Game(command));
    }

    /// Sends a command to the debugger; a plain game ignores it.
    pub fn debug(&self, command: DebugCommand) {
        self.order(Order::Debug(command));
    }

    fn order(&self, order: Order) {
        if let Some(orders) = &self.orders {
            let _ = orders.send(order);
            self.shared.interrupt();
        }
    }

    /// The newest snapshot of a debugged program not yet taken.
    pub fn take_snapshot(&self) -> Option<Snapshot> {
        self.shared.take_snapshot()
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
        self.orders = None;
        self.shared.interrupt();
        if let Some(thread) = self.thread.take() {
            // The thread only panics if `notify` does.
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::debug_tests::image;
    use crate::testing::TempFolder;
    use rivet_project::{TEMPLATES, Target};
    use std::cell::RefCell;
    use std::path::Path;
    use std::time::{Duration, Instant};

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

    /// Adds one to a number that it saves.
    const RUNS: &str = "let mut runs: u8 = 0;\non start {\n\
                        if save.open(0, 1) { runs = save.byte(0); }\n\
                        save.begin(0, 1); save.byte(runs + 1); save.end();\n}\n";

    /// Starts something that plays [`RUNS`] three times, and looks into the file.
    fn check_runs(saves: &Path, start: impl Fn(Options) -> GameSession) {
        for run in 1..=3 {
            let session = start(Options {
                saves: Some(saves.to_owned()),
                ..Options::default()
            });
            wait(|| session.frames() > 5);
            drop(session);
            let bytes = std::fs::read(saves).unwrap();
            // Every other run writes the second copy of the slot.
            let copy = if run % 2 == 1 { 0 } else { 1360 };
            assert_eq!(bytes[copy + 8], run);
        }
    }

    /// Consoles too, which hand over what is saved only when they are stopped.
    #[test]
    fn what_a_game_saved_is_there_in_the_next_run() {
        let folder = TempFolder::new("saved");
        let project = TEMPLATES[1].create(folder.path(), "T").unwrap();
        std::fs::write(folder.path().join("src/main.rv"), RUNS).unwrap();
        for target in Target::FLAT {
            check_runs(&project.save_file(target), |options| {
                GameSession::start(project.build(target).unwrap(), options, |_| ())
            });
        }
    }

    #[test]
    fn what_a_debugged_game_saved_is_there_in_the_next_run() {
        let folder = TempFolder::new("saved-debug");
        check_runs(&folder.path().join("a.sav"), |options| {
            GameSession::start_debug(image(RUNS), Vec::new(), options, |_| ())
        });
    }

    #[test]
    fn a_failing_program_reports_its_line() {
        let folder = TempFolder::new("failing");
        let project = TEMPLATES[1].create(folder.path(), "T").unwrap();
        let source = "let mut a: [u8; 2] = [0; 2];\nlet mut i: u16 = 7;\n\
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
