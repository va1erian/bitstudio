//! The machine under a debugger.

use rivet_machine::{Machine, MachineError, Pad};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use super::breakpoint::Breakpoint;
use super::image::{DebugImage, Table};
use super::probe::{Control, Hooked, Stepping, Watcher};
use super::view::{Scope, View};
use super::watch::Watch;
use crate::machine::{Output, PcMachine};

/// How [`Debugger::run`] is to go on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Go {
    /// Until something stops it.
    #[default]
    Continue,
    /// To the next statement, wherever it is.
    Into,
    /// To the next statement that is not inside a call made from here.
    Over,
    /// To the first statement after the current function returned.
    Out,
    /// To the next statement, to pause a running program.
    Pause,
}

/// What [`Debugger::run`] ran into.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The frame ended; its picture and sound are ready.
    Frame,
    /// The program stopped before a statement, in the middle of a frame.
    Stopped(Reason),
    /// The flag of [`Debugger::interrupt_on`] was up. The program is between two
    /// instructions, and the next [`Debugger::run`] goes on as if nothing was.
    Interrupted,
}

/// Why the program stopped.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reason {
    /// At this one of [`Debugger::set_breakpoints`].
    Breakpoint(usize),
    /// The condition of this breakpoint could not be worked out.
    BadCondition {
        /// The breakpoint.
        breakpoint: usize,
        /// What is wrong with its condition.
        error: String,
    },
    /// This system is at the first statement of its body, see
    /// [`Debugger::break_on_system`].
    System(usize),
    /// A step is done.
    Step,
    /// As asked with [`Go::Pause`].
    Pause,
    /// A watched value changed.
    Changed {
        /// The one of [`Debugger::set_watches`].
        watch: usize,
        /// What it was.
        from: String,
        /// What it is.
        to: String,
    },
    /// The program failed, and can only be looked at until a reset.
    Failed(MachineError),
}

/// Runs a [`DebugImage`] and stops it where asked.
pub struct Debugger {
    pub(super) machine: PcMachine,
    pub(super) table: Table,
    pub(super) control: Control,
    /// The instruction the program is at, once it has run.
    pub(super) current: Option<usize>,
    /// What is left of the budget of a frame that is under way.
    left: Option<u32>,
    /// A budget for the frames to come, set while one was under way.
    next_budget: Option<u32>,
    /// Raised by another thread to have [`Debugger::run`] return.
    interrupt: Arc<AtomicBool>,
}

impl Debugger {
    /// A debugger about to start a program.
    pub fn new(image: DebugImage) -> Debugger {
        Debugger {
            control: Control::new(&image.table),
            table: image.table,
            machine: PcMachine::new(image.image),
            current: None,
            left: None,
            next_budget: None,
            interrupt: Arc::default(),
        }
    }

    /// Makes [`Debugger::run`] return as soon as `flag` is true, even in the
    /// middle of a long loop. Whoever owns the flag lowers it again.
    pub fn interrupt_on(&mut self, flag: Arc<AtomicBool>) {
        self.interrupt = flag;
    }

    /// Runs to the end of the frame or to a stop. `pads` are taken when a frame
    /// begins.
    pub fn run(&mut self, pads: [Pad; 2]) -> Outcome {
        self.run_hooked(pads, || {})
    }

    /// [`Debugger::run`] that calls `hook` before each instruction.
    pub(super) fn run_hooked(&mut self, pads: [Pad; 2], hook: impl FnMut()) -> Outcome {
        if let Some(failure) = self.machine.failure() {
            return Outcome::Stopped(Reason::Failed(failure.clone()));
        }
        let mut left = match self.left.take() {
            Some(left) => left,
            None => {
                if let Some(budget) = self.next_budget.take() {
                    self.machine.set_budget(budget);
                }
                self.machine.set_pads(pads);
                self.machine.budget()
            }
        };
        let watcher = Watcher {
            table: &self.table,
            control: &mut self.control,
            interrupt: &self.interrupt,
        };
        let mut probe = Hooked { watcher, hook };
        let result = self.machine.advance(&mut left, &mut probe, Output::Shown);
        let vm = self.machine.vm();
        match result {
            Ok(true) => {
                self.current = Some(vm.last_pc());
                self.control.end_frame();
                Outcome::Frame
            }
            Ok(false) => {
                self.current = Some(vm.pc());
                self.left = Some(left);
                let reason = self.control.reason.take();
                reason.map_or(Outcome::Interrupted, Outcome::Stopped)
            }
            Err(error) => {
                self.current = Some(vm.last_pc());
                Outcome::Stopped(Reason::Failed(error))
            }
        }
    }

    /// Says how the next [`Debugger::run`] proceeds. A step goes on over the
    /// ends of frames until it is done or something else stops the program.
    pub fn go(&mut self, go: Go) {
        let frame = self.positions().first().map(|p| p.depth);
        self.control.step = Stepping {
            go,
            // With no frame to step over or out of, the next statement will do.
            depth: frame.unwrap_or(usize::MAX),
            returned: false,
        };
    }

    /// Replaces all breakpoints, and says on which line each one is: the one
    /// asked for, a later one of the same function if that has no statement, or
    /// none.
    pub fn set_breakpoints(&mut self, breakpoints: &[Breakpoint]) -> Vec<Option<u32>> {
        self.control.breakpoints.set(&self.table, breakpoints)
    }

    /// Stops, or no longer, when a system starts to run its body: before the
    /// first statement of it. A system whose condition does not hold does not
    /// stop, nor does one whose body has no statement.
    pub fn break_on_system(&mut self, system: usize, stop: bool) {
        self.control.break_on(system, stop);
    }

    /// Replaces all watches. A name means a local of the current frame, or else
    /// of the first function where it is seen, or a global.
    pub fn set_watches(&mut self, watches: &[Watch]) {
        let scope = self.current_scope();
        let view = View {
            table: &self.table,
            memory: &self.machine.vm().memory,
        };
        self.control.watches.set(watches, view, scope);
    }

    fn current_scope(&self) -> Scope {
        self.positions().first().map(|p| (p.func, p.line))
    }

    pub(super) fn view(&self) -> View<'_> {
        View {
            table: &self.table,
            memory: &self.machine.vm().memory,
        }
    }

    /// Sets how many instructions a frame may run, as
    /// [`PcMachine::set_budget`] does; from the next frame on.
    pub fn set_budget(&mut self, instructions: u32) {
        // What a frame has run is told from its budget and what is left.
        self.next_budget = Some(instructions);
    }

    /// The instructions of the current or last frame.
    pub fn instructions(&self) -> u32 {
        self.machine.instructions()
    }

    /// The picture's size.
    pub fn size(&self) -> (u32, u32) {
        self.machine.size()
    }

    /// The picture of the last whole frame.
    pub fn picture(&self) -> &[u8] {
        self.machine.picture()
    }

    /// Whether it lacks something for which there was no room.
    pub fn left_out(&self) -> bool {
        self.machine.left_out()
    }

    /// Moves out the sound produced since the last call.
    pub fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        self.machine.take_audio(out);
    }

    /// Moves out what the program logged since the last call.
    pub fn take_log(&mut self) -> Vec<String> {
        self.machine.take_log()
    }

    /// Starts the program again, keeping breakpoints and watches.
    pub fn reset(&mut self) {
        self.machine.reset();
        self.restart();
    }

    /// Puts saved bytes into the machine and starts the program again, keeping
    /// breakpoints and watches.
    pub fn insert_save(&mut self, bytes: &[u8]) {
        self.machine.insert_save(bytes);
        self.restart();
    }

    /// Moves out what the program saved, if that changed since the last call.
    pub fn take_save(&mut self) -> Option<Vec<u8>> {
        self.machine.take_save()
    }

    fn restart(&mut self) {
        self.control.restart();
        self.current = None;
        self.left = None;
        let view = View {
            table: &self.table,
            memory: &self.machine.vm().memory,
        };
        self.control.watches.restart(view, None);
    }
}
