//! Which steps and Step frames a debugged game takes, order by order.

use super::debug::{DebugCommand, Snapshot};
use super::debug_tests::image;
use super::debugged::Debugged;
use super::runner::Engine;
use super::shared::Shared;
use rivet_pc::debug::{Breakpoint, Go, Reason};

/// A script that no step out of ever gets to the end of.
const ENDLESS: &str = "\
let mut n: u16 = 0;
fn tick() {
    loop {
        n += 1;
        wait(20);
    }
}
on start {
    run(tick);
}
";

/// A game stopped on `n += 1` of the script.
struct Stopped {
    engine: Debugged,
    shared: Shared,
    frames: u64,
}

impl Stopped {
    fn new() -> Stopped {
        let shared = Shared::default();
        let engine = Debugged::new(image(ENDLESS), shared.interrupt_flag());
        let mut stopped = Stopped {
            engine,
            shared,
            frames: 0,
        };
        stopped.breakpoint(Some(4));
        stopped.run_to_stop();
        stopped
    }

    fn breakpoint(&mut self, line: Option<u32>) {
        let at = line.map(|line| Breakpoint {
            file: "src/main.rv".into(),
            line,
            condition: None,
        });
        let all = at.into_iter().collect();
        self.engine.debug(DebugCommand::Breakpoints(all));
    }

    /// Runs `frames` frames, or fewer if the program stops.
    fn run(&mut self, frames: u64) {
        for _ in 0..frames {
            if self.engine.halted() {
                return;
            }
            self.engine.run(&self.shared);
            self.frames += u64::from(!self.engine.halted());
        }
    }

    fn run_to_stop(&mut self) -> Snapshot {
        self.run(100);
        assert!(self.engine.halted(), "it runs on");
        self.engine
            .snapshot(self.frames, false)
            .expect("a new stop")
    }

    fn go(&mut self, go: Go) {
        self.engine.debug(DebugCommand::Go(go));
    }

    /// Orders one frame and expects the stop at the next statement of a later
    /// frame: that of the script, which waits twenty frames.
    fn step_frame(&mut self) {
        let before = self.frames;
        self.engine.debug(DebugCommand::NextFrame);
        assert!(!self.engine.halted(), "the order was dropped");
        let stop = self.run_to_stop();
        assert_eq!(stop.stopped, Some(Reason::Step));
        assert!((before + 1..=before + 21).contains(&stop.frames));
    }
}

#[test]
fn a_frame_ends_a_step_that_goes_on_over_frames() {
    let mut game = Stopped::new();
    game.breakpoint(None);
    game.go(Go::Out);
    game.run(50);
    game.step_frame();
}

#[test]
fn a_frame_can_be_stepped_after_a_step_that_stopped() {
    let mut game = Stopped::new();
    game.breakpoint(None);
    game.go(Go::Over);
    game.run_to_stop();
    game.step_frame();
}

#[test]
fn a_frame_can_be_stepped_after_a_reset_during_a_step() {
    let mut game = Stopped::new();
    game.breakpoint(None);
    game.go(Go::Out);
    game.engine.reset();
    game.frames = 0;
    // Before any frame has ended.
    game.engine.debug(DebugCommand::NextFrame);
    let stop = game.run_to_stop();
    assert_eq!(stop.frames, 1);
}
