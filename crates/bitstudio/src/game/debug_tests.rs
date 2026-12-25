//! A debugged game on its thread, with real programs and no sound.

use super::debug::{DebugCommand, Snapshot};
use super::debugged::Debugged;
use super::runner::{Engine, Ran};
use super::shared::Shared;
use super::{Command, GameSession, Options, Signal};
use crate::testing::TempFolder;
use rivet_machine::Pad;
use rivet_pc::debug::{Breakpoint, DebugImage, Go, Path, Reason, Watch};
use rivet_project::TEMPLATES;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

const PROGRAM: &str = "\
let mut n: u16 = 0;
on start {
    log(7);
}
system count {
    n += 1;
    log(n as i32);
}
";
/// The lines of `log(7)` and of `n += 1`.
const START: u32 = 3;
const COUNT: u32 = 6;

pub(super) fn image(source: &str) -> DebugImage {
    let folder = TempFolder::new("debug-session");
    let project = TEMPLATES[1].create(folder.path(), "T").unwrap();
    std::fs::write(folder.path().join("src/main.rv"), source).unwrap();
    project.build_debug().unwrap()
}

fn at(line: u32) -> DebugCommand {
    DebugCommand::Breakpoints(vec![Breakpoint {
        file: "src/main.rv".into(),
        line,
        condition: None,
    }])
}

fn watch(path: &str) -> DebugCommand {
    DebugCommand::Watches(vec![Watch {
        path: Path::parse(path).unwrap(),
        stop: false,
    }])
}

struct Debugging {
    session: GameSession,
    signals: Receiver<Signal>,
}

fn start(source: &str, setup: Vec<DebugCommand>) -> Debugging {
    let (send, signals) = mpsc::channel();
    let session = GameSession::start_debug(image(source), setup, Options::default(), move |s| {
        let _ = send.send(s);
    });
    Debugging { session, signals }
}

impl Debugging {
    /// The next snapshot that `wanted` accepts.
    fn snapshot(&self, wanted: impl Fn(&Snapshot) -> bool) -> Snapshot {
        let start = Instant::now();
        loop {
            if let Some(snapshot) = self.session.take_snapshot()
                && wanted(&snapshot)
            {
                return snapshot;
            }
            assert!(
                start.elapsed() < Duration::from_secs(20),
                "no such snapshot"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn stopped(&self) -> Snapshot {
        self.snapshot(|s| s.stopped.is_some())
    }

    fn running(&self) -> Snapshot {
        self.snapshot(|s| s.stopped.is_none())
    }

    fn send(&self, command: DebugCommand) {
        self.session.debug(command);
    }
}

fn value(snapshot: &Snapshot) -> String {
    snapshot.watches[0].as_ref().unwrap().value.clone()
}

fn settle() {
    std::thread::sleep(Duration::from_millis(250));
}

#[test]
fn a_breakpoint_of_the_setup_stops_in_on_start() {
    let debugging = start(PROGRAM, vec![at(START), watch("n")]);
    let snapshot = debugging.stopped();
    assert_eq!(snapshot.stopped, Some(Reason::Breakpoint(0)));
    assert_eq!(snapshot.placed, [Some(START)]);
    assert_eq!(snapshot.stack[0].line, START);
    assert_eq!((snapshot.frames, snapshot.selected), (0, 0));
    assert_eq!(value(&snapshot), "0");
    assert_eq!(snapshot.systems[0].name, "count");
    assert!(snapshot.components.iter().any(|c| c == "Pos"));
    settle();
    assert_eq!(debugging.session.frames(), 0);
    assert_eq!(debugging.session.speed(), 0.0);
    // Nothing changes, so nothing is told again.
    assert_eq!(debugging.session.take_snapshot(), None);
}

#[test]
fn every_command_while_stopped_brings_a_snapshot() {
    let debugging = start(PROGRAM, vec![at(COUNT)]);
    debugging.stopped();
    debugging.send(watch("n"));
    assert_eq!(value(&debugging.stopped()), "0");
    debugging.send(DebugCommand::Select(9));
    assert_eq!(debugging.stopped().selected, 0);
    debugging.send(DebugCommand::BreakOnSystem(0, true));
    assert!(debugging.stopped().systems[0].breaks);
    debugging.send(at(1000));
    assert_eq!(debugging.stopped().placed, [None]);
    debugging.session.send(Command::Pause(true));
    let still = debugging.stopped();
    assert_eq!(still.stopped, Some(Reason::Breakpoint(0)));
}

#[test]
fn going_on_stops_again_and_next_frame_runs_one() {
    let debugging = start(PROGRAM, vec![at(COUNT), watch("n")]);
    let first = debugging.stopped();
    debugging.send(DebugCommand::Go(Go::Continue));
    // A running snapshot may come between the two stops.
    let second = debugging.stopped();
    assert_eq!(second.frames, first.frames + 1);
    assert_eq!(second.stopped, Some(Reason::Breakpoint(0)));
    assert_eq!(value(&second), "1");
    debugging.send(at(1000));
    debugging.stopped();
    debugging.send(DebugCommand::NextFrame);
    let next = debugging.stopped();
    assert_eq!(next.stopped, Some(Reason::Step));
    assert_eq!(next.frames, second.frames + 1);
    assert_eq!((value(&next).as_str(), next.stack[0].line), ("2", COUNT));
    debugging.session.send(Command::Step);
    let after = debugging.stopped();
    assert_eq!(after.frames, next.frames + 1);
    debugging.session.send(Command::Pause(false));
    let running = debugging.running();
    assert!(running.frames >= after.frames);
}

#[test]
fn a_running_program_is_shown_only_when_the_last_look_was_taken() {
    let debugging = start(PROGRAM, vec![watch("n")]);
    let first = debugging.running();
    let later = debugging.snapshot(|s| s.frames > first.frames);
    assert!(later.stopped.is_none());
    // Not taken: the thread neither replaces it nor tells again. Waiting for
    // frames and not for time holds on a busy computer too.
    while debugging.session.frames() < later.frames + 60 {
        std::thread::sleep(Duration::from_millis(5));
    }
    // One signal for each of the three snapshots there have been. They are
    // counted from the start, as a signal may come after its snapshot is taken.
    let told = debugging.signals.try_iter();
    assert!(told.filter(|s| *s == Signal::Debug).count() <= 3);
    let waiting = debugging.session.take_snapshot().unwrap();
    assert!(waiting.frames < later.frames + 30, "{}", waiting.frames);
}

#[test]
fn pause_stops_a_running_program_and_continue_goes_on() {
    let debugging = start(PROGRAM, Vec::new());
    debugging.snapshot(|s| s.frames > 2);
    debugging.session.send(Command::Pause(true));
    let paused = debugging.stopped();
    assert_eq!(paused.stopped, Some(Reason::Pause));
    debugging.send(DebugCommand::Go(Go::Continue));
    debugging.snapshot(|s| s.frames > paused.frames + 2);
    debugging.send(DebugCommand::Go(Go::Pause));
    assert_eq!(debugging.stopped().stopped, Some(Reason::Pause));
}

#[test]
fn pause_and_step_at_once_make_one_step() {
    let debugging = start(PROGRAM, Vec::new());
    debugging.snapshot(|s| s.frames > 2);
    // What the window's Step button sends to a running game.
    debugging.session.send(Command::Pause(true));
    debugging.session.send(Command::Step);
    let stepped = debugging.snapshot(|s| s.stopped == Some(Reason::Step));
    settle();
    assert_eq!(debugging.session.frames(), stepped.frames);
}

#[test]
fn a_program_without_statements_runs_until_there_is_one() {
    let debugging = start("on start {\n    log(1);\n}\n", Vec::new());
    debugging.running();
    debugging.send(DebugCommand::Go(Go::Pause));
    let frames = debugging.session.frames();
    let later = debugging.snapshot(|s| s.frames > frames + 5);
    assert_eq!(later.stopped, None);
}

#[test]
fn reset_keeps_breakpoints_and_watches_and_runs_again() {
    let debugging = start(PROGRAM, vec![at(START), watch("n")]);
    debugging.stopped();
    debugging.send(at(COUNT));
    debugging.send(DebugCommand::Go(Go::Continue));
    debugging.snapshot(|s| s.stopped.is_some() && s.stack[0].line == COUNT);
    debugging.session.send(Command::Reset);
    let again = debugging.snapshot(|s| s.stopped.is_some() && s.frames == 1);
    assert_eq!((again.stack[0].line, value(&again).as_str()), (COUNT, "0"));
    debugging.send(at(1000));
    debugging.session.send(Command::Reset);
    let running = debugging.snapshot(|s| s.stopped.is_none() && s.frames > 2);
    assert_eq!(running.watches.len(), 1);
}

#[test]
fn a_stop_keeps_the_log_and_the_picture_can_be_saved() {
    let debugging = start(PROGRAM, vec![at(COUNT)]);
    debugging.stopped();
    assert_eq!(debugging.session.take_log(), ["7"]);
    assert!(debugging.session.take_frame().is_some());
    let folder = TempFolder::new("debug-shot");
    let shot = folder.path().join("a.png");
    debugging.session.send(Command::Screenshot(shot.clone()));
    let saved = Signal::Saved(Ok(shot.clone()));
    assert!(debugging.signals.iter().any(|s| s == saved));
}

#[test]
fn a_failed_program_is_told_and_can_be_looked_at() {
    let source = "let mut a: [u8; 2] = [0; 2];\nlet mut i: u16 = 7;\n\
                  system s {\n    a[i] = 1;\n}\n";
    let debugging = start(source, vec![watch("i")]);
    let failed = debugging.stopped();
    assert!(matches!(failed.stopped, Some(Reason::Failed(_))));
    let told = debugging.signals.try_iter().find_map(|s| match s {
        Signal::Failed(message) => Some(message),
        _ => None,
    });
    assert!(told.unwrap().starts_with("src/main.rv:4: "));
    debugging.send(DebugCommand::Go(Go::Continue));
    debugging.send(DebugCommand::NextFrame);
    let still = debugging.stopped();
    assert!(matches!(still.stopped, Some(Reason::Failed(_))));
    assert_eq!(value(&still), "7");
    debugging.send(at(4));
    debugging.session.send(Command::Reset);
    let again = debugging.snapshot(|s| s.stopped == Some(Reason::Breakpoint(0)));
    assert_eq!(again.stack[0].line, 4);
}

#[test]
fn dropping_a_stopped_session_ends_it() {
    let debugging = start(PROGRAM, vec![at(START)]);
    debugging.stopped();
    let start = Instant::now();
    drop(debugging);
    assert!(start.elapsed() < Duration::from_secs(1));
}

/// Every frame takes tens of millions of instructions.
const SLOW: &str = "\
let mut n: i32 = 0;
system s {
    for i in 0..2000 {
        for j in 0..2000 {
            n += 1;
        }
    }
}
";

impl Debugging {
    /// Waits for the end of the frame that is running; returns how many then
    /// have ended.
    fn frame_end(&self) -> u64 {
        let before = self.session.frames();
        while self.session.frames() == before {
            std::thread::sleep(Duration::from_millis(1));
        }
        self.session.frames()
    }
}

#[test]
fn a_long_frame_can_be_paused_and_dropped_in() {
    let debugging = start(SLOW, Vec::new());
    // The first frame outcome is that of the start, before any system.
    debugging.frame_end();
    debugging.frame_end();
    let began = Instant::now();
    let frames = debugging.frame_end();
    let frame = began.elapsed();
    std::thread::sleep(frame / 4);
    debugging.send(DebugCommand::Go(Go::Pause));
    let paused = debugging.stopped();
    assert_eq!(paused.stopped, Some(Reason::Pause));
    // It stopped inside the frame it was running, not after it.
    assert_eq!(paused.frames, frames);
    debugging.send(DebugCommand::Go(Go::Continue));
    debugging.frame_end();
    std::thread::sleep(frame / 4);
    let start = Instant::now();
    drop(debugging);
    // Three quarters of the frame were still to run.
    let ended = start.elapsed();
    assert!(ended < frame / 2, "{ended:?} of a frame of {frame:?}");
}

/// `heavy` says that it has begun and then takes two million passes.
const HEAVY: &str = "\
let mut n: i32 = 0;
fn heavy() {
    log(1);
    for i in 0..2000 {
        for j in 0..1000 {
            n += 1;
        }
    }
}
system s {
    heavy();
    n += 1;
}
";
const CALL: u32 = 11;

impl Debugging {
    /// Steps over the call from a stop on it, and returns once the step is
    /// inside the function.
    fn step_into_heavy(&self) {
        self.session.take_log();
        self.send(DebugCommand::Go(Go::Over));
        let start = Instant::now();
        while self.session.take_log().is_empty() {
            assert!(start.elapsed() < Duration::from_secs(20), "not in it");
            // Any order calls the game out of its frame, which hands the log on.
            self.send(DebugCommand::Select(0));
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

/// The reason and line of the next stop after the one at the call.
fn after_heavy(orders: &[DebugCommand]) -> (Option<Reason>, u32) {
    let debugging = start(HEAVY, vec![at(CALL)]);
    debugging.stopped();
    debugging.step_into_heavy();
    for order in orders {
        debugging.send(order.clone());
    }
    let next = debugging.snapshot(|s| s.stopped.is_some() && s.stack[0].line != CALL);
    (next.stopped, next.stack[0].line)
}

#[test]
fn a_step_asked_for_during_a_step_does_not_change_it() {
    for order in [
        DebugCommand::Go(Go::Over),
        DebugCommand::Go(Go::Into),
        DebugCommand::Go(Go::Out),
        DebugCommand::NextFrame,
    ] {
        let stop = after_heavy(std::slice::from_ref(&order));
        assert_eq!(stop, (Some(Reason::Step), CALL + 1), "{order:?}");
    }
}

#[test]
fn a_step_can_be_paused_or_left_to_run() {
    let (reason, line) = after_heavy(&[DebugCommand::Go(Go::Pause)]);
    assert_eq!(reason, Some(Reason::Pause));
    assert!(line < CALL, "paused inside the call, not at {line}");

    let debugging = start(HEAVY, vec![at(CALL)]);
    debugging.stopped();
    debugging.step_into_heavy();
    debugging.send(DebugCommand::Go(Go::Continue));
    // The next stop is the breakpoint of the next frame: the step is off.
    let next = debugging.snapshot(|s| s.stopped.is_some() && s.frames > 1);
    assert_eq!(next.stopped, Some(Reason::Breakpoint(0)));
}

/// An engine that was called out of its first frame before it ended.
fn mid_frame() -> (Debugged, Shared) {
    let shared = Shared::default();
    let mut engine = Debugged::new(image(PROGRAM), shared.interrupt_flag());
    shared.interrupt();
    assert!(matches!(engine.run(&shared), Ran::Interrupted));
    (engine, shared)
}

#[test]
fn a_tap_during_a_frame_waits_for_the_next() {
    let (mut engine, shared) = mid_frame();
    shared.set_pads([Pad(8), Pad(0)]);
    shared.set_pads([Pad(0), Pad(0)]);
    engine.run(&shared);
    assert_eq!(shared.pads(), [Pad(8), Pad(0)]);
}

#[test]
fn a_running_program_is_not_shown_in_the_middle_of_a_frame() {
    let (mut engine, shared) = mid_frame();
    assert!(engine.snapshot(0, false).is_none());
    shared.settle();
    assert!(matches!(engine.run(&shared), Ran::Frame));
    assert!(engine.snapshot(1, false).is_some());
}

#[test]
fn a_reset_in_a_frame_leaves_the_program_between_frames() {
    let (mut engine, _shared) = mid_frame();
    engine.reset();
    assert!(engine.snapshot(0, false).is_some());
}
