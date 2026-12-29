//! A PC game under the debugger.

use super::debug::{DebugCommand, Snapshot};
use super::runner::{Engine, Ran};
use super::shared::Shared;
use rivet_files::time::{Duration, Instant};
use rivet_machine::{Lacks, Pad};
use rivet_pc::debug::{DebugImage, Debugger, Go, Outcome, Reason, Watch};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// How often a running program is shown.
const EVERY: Duration = Duration::from_millis(160);

/// A debugger, and what the window has to be told about it.
pub(super) struct Debugged {
    debugger: Debugger,
    components: Vec<String>,
    watches: Vec<Watch>,
    placed: Vec<Option<u32>>,
    selected: usize,
    /// Why the program stands; none while it runs.
    stopped: Option<Reason>,
    /// Whether a step is under way that has not left the frame it began in.
    stepping: bool,
    /// Whether the program is inside a frame, whose pads are then taken.
    mid_frame: bool,
    /// A [`DebugCommand::NextFrame`] whose frame has not ended yet.
    next_frame: bool,
    /// The last snapshot says what is no longer so.
    changed: bool,
    shown: Option<Instant>,
}

impl Debugged {
    /// A program about to start, which `interrupt` can call out of a frame.
    pub(super) fn new(image: DebugImage, interrupt: Arc<AtomicBool>) -> Debugged {
        let components = image.info().components.iter();
        let components = components.map(|c| c.name.clone()).collect();
        let mut debugger = Debugger::new(image);
        debugger.interrupt_on(interrupt);
        Debugged {
            debugger,
            components,
            watches: Vec::new(),
            placed: Vec::new(),
            selected: 0,
            stopped: None,
            stepping: false,
            mid_frame: false,
            next_frame: false,
            changed: false,
            shown: None,
        }
    }

    fn failed(&self) -> bool {
        matches!(self.stopped, Some(Reason::Failed(_)))
    }

    /// Goes on, unless the program cannot or there is nothing to do.
    ///
    /// A step is taken only from a stop. The window sees nothing of a step
    /// until it ends, so it may ask for another while one runs, which would
    /// begin wherever the first happens to be. A step that arrives before the
    /// program has stopped again is dropped, so that of several sent in a row
    /// only the first is made. Pause and Continue end a step under way.
    fn go(&mut self, go: Go) {
        let step = matches!(go, Go::Into | Go::Over | Go::Out);
        let useless = match go {
            Go::Pause => self.stopped.is_some(),
            _ => step && self.stopped.is_none(),
        };
        if self.failed() || useless {
            return;
        }
        self.stepping = step;
        self.next_frame = false;
        self.resume(go);
    }

    fn resume(&mut self, go: Go) {
        self.debugger.go(go);
        self.changed |= self.stopped.take().is_some();
    }

    /// While running this is also how a pause and a step in one come out: the
    /// frame that is due runs, and the program stops at the start of the next.
    /// A step under way is left to end as it would, but only until its frame
    /// ends: one that goes on over frames may never end, and then this stops it.
    fn finish_frame(&mut self) {
        if !self.failed() && !self.stepping {
            self.resume(Go::Continue);
            self.next_frame = true;
        }
    }

    fn stop(&mut self, reason: Reason) -> Ran {
        let ran = match &reason {
            Reason::Failed(error) => Ran::Failed(error.to_string()),
            _ => Ran::Stopped,
        };
        self.stopped = Some(reason);
        self.stepping = false;
        self.mid_frame = true;
        self.next_frame = false;
        self.selected = 0;
        self.changed = true;
        ran
    }

    fn take_snapshot(&mut self, frames: u64) -> Snapshot {
        let stack = self.debugger.stack();
        if self.selected >= stack.len() {
            self.selected = 0;
        }
        let watches = self.watches.iter();
        let watches = watches.map(|w| self.debugger.evaluate(&w.path, self.selected));
        Snapshot {
            stopped: self.stopped.clone(),
            frames,
            selected: self.selected,
            locals: self.debugger.locals(self.selected),
            globals: self.debugger.globals(),
            watches: watches.collect(),
            entities: self.debugger.entities(),
            components: self.components.clone(),
            systems: self.debugger.systems(),
            placed: self.placed.clone(),
            stack,
        }
    }
}

impl Engine for Debugged {
    fn run(&mut self, shared: &Shared) -> Ran {
        // Taking the pads in the middle of a frame would lose a tap.
        let pads = match self.mid_frame {
            true => [Pad::default(); 2],
            false => shared.pads(),
        };
        match self.debugger.run(pads) {
            Outcome::Frame => {
                self.mid_frame = false;
                self.stepping = false;
                if std::mem::take(&mut self.next_frame) {
                    self.debugger.go(Go::Into);
                }
                Ran::Frame
            }
            Outcome::Stopped(reason) => self.stop(reason),
            Outcome::Interrupted => {
                self.mid_frame = true;
                Ran::Interrupted
            }
        }
    }

    fn halted(&self) -> bool {
        self.stopped.is_some()
    }

    fn pause(&mut self, paused: bool) {
        self.go(if paused { Go::Pause } else { Go::Continue });
    }

    fn step(&mut self) -> bool {
        self.finish_frame();
        false
    }

    fn reset(&mut self) {
        self.debugger.reset();
        self.stopped = None;
        self.stepping = false;
        self.mid_frame = false;
        self.next_frame = false;
        self.selected = 0;
        self.changed = true;
    }

    fn debug(&mut self, command: DebugCommand) {
        match command {
            DebugCommand::Go(go) => self.go(go),
            DebugCommand::NextFrame => self.finish_frame(),
            DebugCommand::Breakpoints(breakpoints) => {
                self.placed = self.debugger.set_breakpoints(&breakpoints);
            }
            DebugCommand::Watches(watches) => {
                self.debugger.set_watches(&watches);
                self.watches = watches;
            }
            DebugCommand::BreakOnSystem(system, stop) => {
                self.debugger.break_on_system(system, stop);
            }
            DebugCommand::Select(frame) => self.selected = frame,
        }
    }

    fn obeyed(&mut self) {
        self.changed |= self.stopped.is_some();
    }

    fn snapshot(&mut self, frames: u64, waits: bool) -> Option<Snapshot> {
        let due = match self.stopped {
            Some(_) => self.changed,
            // A running program is only looked at between frames.
            None => {
                let old = || self.shown.is_none_or(|at| at.elapsed() >= EVERY);
                !self.mid_frame && (self.changed || (!waits && old()))
            }
        };
        if !due {
            return None;
        }
        self.changed = false;
        self.shown = Some(Instant::now());
        Some(self.take_snapshot(frames))
    }

    fn size(&self) -> (u32, u32) {
        self.debugger.size()
    }

    fn picture(&self) -> &[u8] {
        self.debugger.picture()
    }

    fn lacks(&self) -> Lacks {
        self.debugger.lacks()
    }

    fn take_log(&mut self) -> Vec<String> {
        self.debugger.take_log()
    }

    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        self.debugger.take_audio(out);
    }

    fn insert_save(&mut self, bytes: &[u8]) {
        self.debugger.insert_save(bytes);
    }

    fn take_save(&mut self) -> Option<Vec<u8>> {
        self.debugger.take_save()
    }
}
