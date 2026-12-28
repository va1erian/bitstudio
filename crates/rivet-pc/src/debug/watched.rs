//! A game that runs without a window and tells values as they change.

use rivet_machine::{Machine, MachineError, Pad};

use super::image::{DebugImage, Table};
use super::lookout::{Lookout, known};
use super::path::Path;
use super::view::View;
use crate::machine::PcMachine;

/// A [`Machine`] whose log also has the watched values, whenever they change.
pub struct Watched {
    machine: PcMachine,
    table: Table,
    lookout: Lookout,
    log: Vec<String>,
    frame: u32,
}

impl Watched {
    /// A machine about to start a program.
    ///
    /// # Errors
    ///
    /// When there can never be a value at one of `paths`.
    pub fn new(image: DebugImage, paths: &[Path]) -> Result<Watched, String> {
        let machine = PcMachine::new(image.image);
        let view = View {
            table: &image.table,
            memory: &machine.vm().memory,
        };
        paths.iter().try_for_each(|path| known(view, path))?;
        Ok(Watched {
            machine,
            table: image.table,
            lookout: Lookout::new(paths),
            log: Vec::new(),
            frame: 0,
        })
    }

    fn look(&mut self) {
        self.log.extend(self.machine.take_log());
        let view = View {
            table: &self.table,
            memory: &self.machine.vm().memory,
        };
        let frame = self.frame;
        let changed = self.lookout.look(view).into_iter();
        self.log
            .extend(changed.map(|line| format!("frame {frame}: {line}")));
        self.frame += 1;
    }
}

impl Machine for Watched {
    fn size(&self) -> (u32, u32) {
        self.machine.size()
    }

    fn step(&mut self, pads: [Pad; 2]) -> Result<(), MachineError> {
        let ran = self.machine.step(pads);
        // What the values were when the game failed is what one wants to know.
        self.look();
        ran
    }

    fn picture(&self) -> &[u8] {
        self.machine.picture()
    }

    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        self.machine.take_audio(out);
    }

    fn take_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.log)
    }

    fn reset(&mut self) {
        self.machine.reset();
        self.frame = 0;
    }
}
