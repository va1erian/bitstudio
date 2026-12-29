//! The virtual machine as a [`Machine`].

mod hal;
mod saved;
mod threads;

use std::collections::VecDeque;
use std::sync::Arc;

use rivet_machine::{Lacks, Machine, MachineError, Pad, SAMPLE_RATE};
use rivet_mir::Kind;
use rivet_raster::Look;

use crate::audio::Synth;
use crate::image::Image;
use crate::space::Scene;
use crate::video::Video;
use crate::vm::{Fault, Probe, Unwatched, Vm};
use saved::Saved;
pub(crate) use threads::Stop;

/// The instructions one step may run before the program is considered stuck.
pub const DEFAULT_BUDGET: u32 = 50_000_000;
/// The audio kept when nobody takes it: one second.
const AUDIO_LIMIT: usize = SAMPLE_RATE as usize;
/// The log lines kept when nobody takes them.
const LOG_LIMIT: usize = 1000;

/// What becomes of the frame that a step ends.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Output {
    /// It is drawn, and its sound made.
    Shown,
    /// It is drawn, and nobody hears it.
    Silent,
    /// Only what the program can find again happens.
    Unseen,
}

/// Runs an [`Image`] one frame at a time.
pub struct PcMachine {
    image: Arc<Image>,
    budget: u32,
    /// How a 3D project is drawn.
    look: Look,
    state: State,
}

/// What draws the picture.
enum Display {
    /// That of a 2D project.
    Flat(Box<Video>),
    /// That of a 3D project.
    Space(Box<Scene>),
}

impl Display {
    fn new(image: &Image, look: Look) -> Display {
        match image.target.kind() {
            Kind::Flat => Display::Flat(Box::new(Video::new(&image.assets))),
            Kind::Space => Display::Space(Box::new(Scene::new(&image.assets.space, look))),
        }
    }

    /// Ends the frame, which is drawn if it is `shown`, and begins another.
    fn end_frame(&mut self, shown: bool) {
        match self {
            Display::Flat(video) => {
                if shown {
                    video.render();
                }
                video.clear_sprites();
                video.send_canvas();
            }
            Display::Space(scene) if shown => scene.render(),
            Display::Space(scene) => scene.clear(),
        }
    }

    fn picture(&self) -> &[u8] {
        match self {
            Display::Flat(video) => video.picture(),
            Display::Space(scene) => scene.picture(),
        }
    }

    fn lacks(&self) -> Lacks {
        match self {
            Display::Flat(_) => Lacks::default(),
            Display::Space(scene) => scene.lacks(),
        }
    }
}

/// Everything that [`Machine::reset`] starts over, but for what is saved.
struct State {
    vm: Vm,
    display: Display,
    synth: Synth,
    pads: [Pad; 2],
    audio: VecDeque<[f32; 2]>,
    log: VecDeque<String>,
    saved: Saved,
    /// Why the program stopped, until a reset.
    failure: Option<MachineError>,
    /// Instructions the last step ran.
    instructions: u32,
}

impl State {
    fn new(image: &Image, look: Look, saved: Saved) -> State {
        State {
            vm: Vm::new(image),
            display: Display::new(image, look),
            synth: Synth::new(&image.assets.instruments, image.target.kind()),
            pads: [Pad::default(); 2],
            audio: VecDeque::new(),
            log: VecDeque::new(),
            saved,
            failure: None,
            instructions: 0,
        }
    }
}

impl PcMachine {
    /// A machine about to start `image`.
    pub fn new(image: impl Into<Arc<Image>>) -> PcMachine {
        PcMachine::looking(image.into(), Look::Pc)
    }

    /// The same, but a 3D project looks as on a PlayStation: textures bend,
    /// and a frame has room for fewer faces.
    pub fn like_playstation(image: impl Into<Arc<Image>>) -> PcMachine {
        PcMachine::looking(image.into(), Look::Console)
    }

    fn looking(image: Arc<Image>, look: Look) -> PcMachine {
        PcMachine {
            state: State::new(&image, look, Saved::default()),
            budget: DEFAULT_BUDGET,
            look,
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

    /// Why the program stopped for good, until a reset.
    pub(crate) fn failure(&self) -> Option<&MachineError> {
        self.state.failure.as_ref()
    }

    /// The instructions one frame may run.
    pub(crate) fn budget(&self) -> u32 {
        self.budget
    }

    pub(crate) fn image(&self) -> &Image {
        &self.image
    }

    pub(crate) fn vm(&self) -> &Vm {
        &self.state.vm
    }

    /// Holds `pads` for the frame that is about to begin.
    pub(crate) fn set_pads(&mut self, pads: [Pad; 2]) {
        self.state.pads = match self.image.target.kind() {
            Kind::Flat => pads.map(Pad::with_three_actions),
            Kind::Space => pads,
        };
    }

    /// Runs on in the current frame, taking instructions out of `left`, the
    /// rest of its budget. True when the frame ended, with `output` made of
    /// it; false when `probe` stopped it first.
    pub(crate) fn advance<P: Probe>(
        &mut self,
        left: &mut u32,
        probe: &mut P,
        output: Output,
    ) -> Result<bool, MachineError> {
        let result = self.run_to_end_frame(left, probe);
        self.state.instructions = self.budget - *left;
        match &result {
            Ok(true) => self.present(output),
            Ok(false) => {}
            Err(error) => self.state.failure = Some(error.clone()),
        }
        result
    }

    fn run_to_end_frame<P: Probe>(
        &mut self,
        left: &mut u32,
        probe: &mut P,
    ) -> Result<bool, MachineError> {
        loop {
            let call = match self.state.vm.run(&self.image, left, probe) {
                Ok(Some(call)) => call,
                Ok(None) => return Ok(false),
                Err(fault) => return Err(self.describe(&fault)),
            };
            match self.state.hardware(&self.image, &call) {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                Err(message) => return Err(self.located(message)),
            }
        }
    }

    /// Ends the frame: draws it and makes its sound if `output` asks, and moves
    /// what the program drew on towards the screen either way.
    fn present(&mut self, output: Output) {
        let state = &mut self.state;
        state.display.end_frame(output != Output::Unseen);
        if output == Output::Shown {
            state.synth.render(&mut state.audio);
            let excess = state.audio.len().saturating_sub(AUDIO_LIMIT);
            state.audio.drain(..excess);
        }
    }

    /// Resumes the program with `pads` held until it ends a frame.
    fn run_frame(&mut self, pads: [Pad; 2], output: Output) -> Result<(), MachineError> {
        if let Some(failure) = &self.state.failure {
            return Err(failure.clone());
        }
        self.set_pads(pads);
        let mut left = self.budget;
        self.advance(&mut left, &mut Unwatched, output).map(drop)
    }

    /// `message`, prefixed with the source position of the failing
    /// instruction. The library has none: there it is that of the call into it.
    fn located(&self, message: String) -> MachineError {
        MachineError(match self.trace().next() {
            Some(at) => format!("{at}: {message}"),
            None => message,
        })
    }

    /// The lines that the program is at: that of the last instruction, and those of the
    /// calls that lead there. The library has none.
    pub(crate) fn trace(&self) -> impl Iterator<Item = String> + '_ {
        let vm = &self.state.vm;
        // A call returns to the instruction after it.
        let callers = vm.returns().rev().map(|pc| pc.saturating_sub(1));
        let all = std::iter::once(vm.last_pc()).chain(callers);
        all.filter_map(|pc| self.image.location(pc))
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
            Fault::Failed(message) => self.image.messages[message.0 as usize].clone(),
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
        let (width, height) = self.image.target.screen();
        (u32::from(width), u32::from(height))
    }

    /// Resumes the program with `pads` held until it ends a frame, then draws
    /// the picture and 800 samples of sound.
    fn step(&mut self, pads: [Pad; 2]) -> Result<(), MachineError> {
        self.run_frame(pads, Output::Shown)
    }

    fn step_unseen(&mut self, pads: [Pad; 2]) -> Result<(), MachineError> {
        self.run_frame(pads, Output::Unseen)
    }

    fn picture(&self) -> &[u8] {
        self.state.display.picture()
    }

    fn lacks(&self) -> Lacks {
        self.state.display.lacks()
    }

    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        out.extend(self.state.audio.drain(..));
    }

    fn take_log(&mut self) -> Vec<String> {
        self.state.log.drain(..).collect()
    }

    fn reset(&mut self) {
        let saved = std::mem::take(&mut self.state.saved);
        self.state = State::new(&self.image, self.look, saved);
    }

    fn insert_save(&mut self, bytes: &[u8]) {
        self.state = State::new(&self.image, self.look, Saved::holding(bytes));
    }

    fn take_save(&mut self) -> Option<Vec<u8>> {
        self.state.saved.take()
    }
}
