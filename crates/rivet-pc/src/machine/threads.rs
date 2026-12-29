//! The game and its test, which take turns on one machine.

use rivet_machine::{MachineError, Pad};
use rivet_mir::HalOp;

use super::{Output, PcMachine};
use crate::vm::{Fault, HalCall, Thread, Unwatched};

/// Why a thread let the other one go on.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    /// It waits for the next turn, with these buttons held. The game holds none.
    Turn([Pad; 2]),
    /// It expected something that does not hold.
    Failed(u16),
    /// Its function returned.
    Returned,
}

impl PcMachine {
    /// Changes to `other`, and leaves there what ran until now.
    pub(crate) fn switch(&mut self, other: &mut Thread) {
        self.state.vm.switch(other);
    }

    /// Runs the current thread until it stops. What a check that fails has to show is put
    /// into `values`, and so is where a picture belongs that is asked for before a turn.
    /// Of the frames that end meanwhile there is `output`.
    pub(crate) fn run_thread(
        &mut self,
        values: &mut Vec<i32>,
        output: Output,
    ) -> Result<Stop, MachineError> {
        let mut left = self.budget;
        loop {
            let ran = self.state.vm.run(&self.image, &mut left, &mut Unwatched);
            let call = match ran {
                Ok(Some(call)) => call,
                // Nothing watches it.
                Ok(None) => continue,
                Err(Fault::EntryReturned) => return Ok(Stop::Returned),
                Err(fault) => return Err(self.describe(&fault)),
            };
            let [first, second] = self.arguments(&call);
            match call.op {
                HalOp::TestTurn => {
                    let pads = [first, second].map(|held| Pad(u32::from(held as u16)));
                    return Ok(Stop::Turn(pads));
                }
                HalOp::TestValue => values.push(first),
                HalOp::TestFail => return Ok(Stop::Failed(first as u16)),
                _ => match self.state.hardware(&self.image, &call) {
                    Ok(true) => self.present(output),
                    Ok(false) => {}
                    Err(message) => return Err(self.located(message)),
                },
            }
        }
    }

    /// The first two arguments of an operation; there is always room for as many.
    fn arguments(&self, call: &HalCall) -> [i32; 2] {
        let memory = &self.state.vm.memory;
        let from = call.args.at();
        [memory[from], memory[from + 1]]
    }
}
