//! A game on its machine, with nothing but pause to hold it.

use super::debug::{DebugCommand, Snapshot};
use super::runner::{Engine, Ran};
use super::shared::Shared;
use rivet_machine::{Lacks, Machine};

/// A machine that runs a built game.
pub(super) struct Plain {
    machine: Box<dyn Machine>,
    paused: bool,
    failed: bool,
}

impl Plain {
    pub(super) fn new(machine: Box<dyn Machine>) -> Plain {
        Plain {
            machine,
            paused: false,
            failed: false,
        }
    }
}

impl Engine for Plain {
    fn run(&mut self, shared: &Shared) -> Ran {
        match self.machine.step(shared.pads()) {
            Ok(()) => Ran::Frame,
            Err(error) => {
                self.failed = true;
                Ran::Failed(error.to_string())
            }
        }
    }

    fn halted(&self) -> bool {
        self.paused || self.failed
    }

    fn pause(&mut self, paused: bool) {
        self.paused = paused;
    }

    fn step(&mut self) -> bool {
        self.paused && !self.failed
    }

    fn reset(&mut self) {
        self.machine.reset();
        self.failed = false;
    }

    fn debug(&mut self, _: DebugCommand) {}

    fn obeyed(&mut self) {}

    fn snapshot(&mut self, _: u64, _: bool) -> Option<Snapshot> {
        None
    }

    fn size(&self) -> (u32, u32) {
        self.machine.size()
    }

    fn picture(&self) -> &[u8] {
        self.machine.picture()
    }

    fn lacks(&self) -> Lacks {
        self.machine.lacks()
    }

    fn take_log(&mut self) -> Vec<String> {
        self.machine.take_log()
    }

    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        self.machine.take_audio(out);
    }

    fn insert_save(&mut self, bytes: &[u8]) {
        self.machine.insert_save(bytes);
    }

    fn take_save(&mut self) -> Option<Vec<u8>> {
        self.machine.take_save()
    }
}
