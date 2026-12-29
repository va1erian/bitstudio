//! The Super Nintendo.

use crate::console::{Console, Core};
use crate::host::Battery;
use crate::rom;
use bincode::enc::write::Writer;
use bincode::error::EncodeError;
use jgenesis_common::frontend::TimingMode;
use rivet_machine::{Button, Inside, Machine, MachineError, Pad};
use snes_config::SnesJoypadState;
use snes_core::api::{CoprocessorRoms, SnesEmulator, SnesEmulatorConfig};
use snes_core::input::{SnesController, SnesInputs};

struct SuperNintendo;

impl Core for SuperNintendo {
    type Emulator = SnesEmulator;

    const SIZE: (u32, u32) = (256, 224);

    // It looks for changes in every 30th frame (`tick` in snes-core/src/api.rs).
    const SAVE_FRAMES: u32 = 30;

    fn power_on(rom: Vec<u8>, battery: &mut Battery) -> Result<SnesEmulator, MachineError> {
        let config = SnesEmulatorConfig {
            forced_timing_mode: Some(TimingMode::Ntsc),
            ..SnesEmulatorConfig::default()
        };
        SnesEmulator::create(rom, config, CoprocessorRoms::none(), battery)
            .map_err(|error| MachineError(format!("cannot load the ROM: {error}")))
    }

    fn saves(emulator: &SnesEmulator) -> bool {
        emulator.has_sram()
    }

    fn look_inside(emulator: &mut SnesEmulator) -> Inside {
        let mut state = State::default();
        let numbers = bincode::config::standard().with_fixed_int_encoding();
        // The core shows this to nobody but whoever writes its state down. The writer stops it
        // as soon as it has seen enough, and that is no failure.
        let _ = bincode::encode_into_writer(&*emulator, &mut state, numbers);
        let stack = state
            .first
            .get(STACK)
            .and_then(|bytes| bytes.try_into().ok());
        Inside {
            work_ram: state.work_ram,
            stack: stack.map_or(0, u16::from_le_bytes).into(),
        }
    }

    fn inputs(pads: [Pad; 2]) -> SnesInputs {
        let [p1, p2] = pads.map(controller);
        SnesInputs { p1, p2 }
    }
}

/// Takes out of the state of the core what a test wants to see. The registers come first
/// (`Wdc65816` in wdc65816-emu/src/core.rs), and the work memory is the one part that is
/// written in one piece of its size (`main_ram` in snes-core/src/memory.rs). The RAM of a
/// cartridge with an SA-1 is as large and comes before it (`cartridge` there), and that is
/// where a program on one has its memory.
#[derive(Default)]
struct State {
    first: Vec<u8>,
    work_ram: Vec<u8>,
}

/// Where in the state the stack pointer is: behind A, X and Y.
const STACK: std::ops::Range<usize> = 6..8;
/// The size of the work memory (`MAIN_RAM_LEN` in snes-core/src/memory.rs).
const WORK_RAM: usize = 128 * 1024;

impl Writer for &mut State {
    fn write(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        if self.first.len() < STACK.end {
            self.first.extend_from_slice(bytes);
        }
        if bytes.len() != WORK_RAM {
            return Ok(());
        }
        self.work_ram = bytes.to_vec();
        Err(EncodeError::Other("that is all"))
    }
}

/// The portable buttons sit where `HalOp::Pad` reads them: A on B, B on A and
/// C on Y.
fn controller(pad: Pad) -> SnesController {
    let pad = pad.with_three_actions();
    SnesController::Gamepad(SnesJoypadState {
        up: pad.held(Button::Up),
        down: pad.held(Button::Down),
        left: pad.held(Button::Left),
        right: pad.held(Button::Right),
        b: pad.held(Button::A),
        a: pad.held(Button::B),
        y: pad.held(Button::C),
        start: pad.held(Button::Start),
        ..SnesJoypadState::default()
    })
}

/// A Super Nintendo running one cartridge.
pub struct Snes(Console<SuperNintendo>);

impl Snes {
    /// Powers on with `rom` in the slot.
    ///
    /// # Errors
    ///
    /// When `rom` is not a Super Nintendo ROM, or needs a coprocessor whose
    /// firmware is not available.
    pub fn new(rom: Vec<u8>) -> Result<Snes, MachineError> {
        Console::new(rom::snes(rom)?).map(Snes)
    }
}

impl Machine for Snes {
    fn size(&self) -> (u32, u32) {
        self.0.size()
    }

    fn step(&mut self, pads: [Pad; 2]) -> Result<(), MachineError> {
        self.0.step(pads)
    }

    fn picture(&self) -> &[u8] {
        self.0.picture()
    }

    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        self.0.take_audio(out);
    }

    fn reset(&mut self) {
        self.0.reset();
    }

    fn insert_save(&mut self, bytes: &[u8]) {
        self.0.insert_save(bytes);
    }

    fn take_save(&mut self) -> Option<Vec<u8>> {
        self.0.take_save()
    }

    fn look_inside(&mut self) -> Option<Inside> {
        self.0.look_inside()
    }
}
