//! The virtual machine as a [`Machine`].

mod hal;

use std::collections::VecDeque;

use rivet_machine::{Machine, MachineError, Pad, SAMPLE_RATE};
use rivet_mir::Target;

use crate::audio::Synth;
use crate::image::Image;
use crate::video::Video;
use crate::vm::{Fault, Vm};

/// The instructions one step may run before the program is considered stuck.
pub const DEFAULT_BUDGET: u32 = 50_000_000;
/// The audio kept when nobody takes it: one second.
const AUDIO_LIMIT: usize = SAMPLE_RATE as usize;
/// The log lines kept when nobody takes them.
const LOG_LIMIT: usize = 1000;

/// Runs an [`Image`] one frame at a time.
pub struct PcMachine {
    image: Image,
    budget: u32,
    state: State,
}

/// Everything that [`Machine::reset`] starts over.
struct State {
    vm: Vm,
    video: Video,
    synth: Synth,
    pads: [Pad; 2],
    audio: VecDeque<[f32; 2]>,
    log: VecDeque<String>,
    /// Why the program stopped, until a reset.
    failure: Option<MachineError>,
    /// Instructions the last step ran.
    instructions: u32,
}

impl State {
    fn new(image: &Image) -> State {
        State {
            vm: Vm::new(image),
            video: Video::new(&image.assets),
            synth: Synth::new(&image.assets.instruments),
            pads: [Pad::default(); 2],
            audio: VecDeque::new(),
            log: VecDeque::new(),
            failure: None,
            instructions: 0,
        }
    }
}

impl PcMachine {
    /// A machine about to start `image`.
    pub fn new(image: Image) -> PcMachine {
        PcMachine {
            state: State::new(&image),
            budget: DEFAULT_BUDGET,
            image,
        }
    }

    /// Sets how many instructions one step may run, [`DEFAULT_BUDGET`] by
    /// default.
    pub fn set_budget(&mut self, instructions: u32) {
        self.budget = instructions;
    }

    /// The instructions the last step ran, a measure of the program's load.
    pub fn instructions(&self) -> u32 {
        self.state.instructions
    }

    /// Runs the program up to its next `EndFrame`.
    fn run_frame(&mut self) -> Result<(), MachineError> {
        let mut left = self.budget;
        let result = loop {
            let call = match self.state.vm.run(&self.image, &mut left) {
                Ok(call) => call,
                Err(fault) => break Err(self.describe(&fault)),
            };
            match self.state.hardware(&self.image, &call) {
                Ok(true) => break Ok(()),
                Ok(false) => {}
                Err(message) => break Err(self.located(message)),
            }
        };
        self.state.instructions = self.budget - left;
        result
    }

    /// `message`, prefixed with the source position of the failing
    /// instruction.
    fn located(&self, message: String) -> MachineError {
        let at = self.image.location(self.state.vm.last_pc());
        MachineError(match at {
            Some(at) => format!("{at}: {message}"),
            None => message,
        })
    }

    fn describe(&self, fault: &Fault) -> MachineError {
        self.located(match *fault {
            Fault::Index { region, index } => {
                let region = &self.image.regions[region.0 as usize];
                format!(
                    "index {index} is out of range for `{}` ({} elements)",
                    region.name, region.len
                )
            }
            Fault::Budget => format!(
                "the frame ran {} instructions without ending (an endless loop?)",
                self.budget
            ),
            Fault::Depth => "calls are nested too deeply".into(),
            Fault::EntryReturned => "the program returned from its entry function".into(),
            Fault::BadPc => "execution left the program".into(),
        })
    }
}

impl Machine for PcMachine {
    fn size(&self) -> (u32, u32) {
        let (width, height) = Target::Pc.screen();
        (u32::from(width), u32::from(height))
    }

    /// Resumes the program with `pads` held until it ends a frame, then draws
    /// the picture and 800 samples of sound.
    fn step(&mut self, pads: [Pad; 2]) -> Result<(), MachineError> {
        if let Some(failure) = &self.state.failure {
            return Err(failure.clone());
        }
        self.state.pads = pads;
        if let Err(error) = self.run_frame() {
            self.state.failure = Some(error.clone());
            return Err(error);
        }
        let state = &mut self.state;
        state.video.render();
        state.video.clear_sprites();
        state.video.send_canvas();
        state.synth.render(&mut state.audio);
        let excess = state.audio.len().saturating_sub(AUDIO_LIMIT);
        state.audio.drain(..excess);
        Ok(())
    }

    fn picture(&self) -> &[u8] {
        self.state.video.picture()
    }

    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        out.extend(self.state.audio.drain(..));
    }

    fn take_log(&mut self) -> Vec<String> {
        self.state.log.drain(..).collect()
    }

    fn reset(&mut self) {
        self.state = State::new(&self.image);
    }
}
