//! The Super Nintendo.

use crate::console::{Console, Core};
use crate::host::Forgetful;
use crate::rom;
use jgenesis_common::frontend::TimingMode;
use rivet_machine::{Button, Machine, MachineError, Pad};
use snes_config::SnesJoypadState;
use snes_core::api::{CoprocessorRoms, SnesEmulator, SnesEmulatorConfig};
use snes_core::input::{SnesController, SnesInputs};

struct SuperNintendo;

impl Core for SuperNintendo {
    type Emulator = SnesEmulator;

    const SIZE: (u32, u32) = (256, 224);

    fn power_on(rom: Vec<u8>) -> Result<SnesEmulator, MachineError> {
        let config = SnesEmulatorConfig {
            forced_timing_mode: Some(TimingMode::Ntsc),
            ..SnesEmulatorConfig::default()
        };
        SnesEmulator::create(rom, config, CoprocessorRoms::none(), &mut Forgetful)
            .map_err(|error| MachineError(format!("cannot load the ROM: {error}")))
    }

    fn inputs(pads: [Pad; 2]) -> SnesInputs {
        let [p1, p2] = pads.map(controller);
        SnesInputs { p1, p2 }
    }
}

/// The portable buttons sit where `HalOp::Pad` reads them: A on B, B on A and
/// C on Y.
fn controller(pad: Pad) -> SnesController {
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
}
