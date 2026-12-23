//! The Mega Drive.

use crate::console::{Console, Core};
use crate::host::Forgetful;
use crate::rom;
use genesis_config::{
    GenesisController, GenesisEmulatorConfig, GenesisInputs, GenesisJoypadState, GenesisRegion,
};
use genesis_core::api::{GenesisEmulator, GenesisHardware};
use rivet_machine::{Button, Machine, MachineError, Pad};

/// Lines of border that an NTSC console draws above and below the picture
/// (jgenesis genesis-components/src/vdp/registers.rs).
const BORDER_LINES: u32 = 11 + 8;

struct Genesis<const BORDER: bool>;

impl<const BORDER: bool> Core for Genesis<BORDER> {
    type Emulator = GenesisEmulator;

    const SIZE: (u32, u32) = (320, if BORDER { 224 + BORDER_LINES } else { 224 });

    fn power_on(rom: Vec<u8>) -> Result<GenesisEmulator, MachineError> {
        let config = GenesisEmulatorConfig {
            forced_region: Some(GenesisRegion::NtscUs),
            render_vertical_border: BORDER,
            ..GenesisEmulatorConfig::default()
        };
        GenesisEmulator::create(
            GenesisHardware::Standalone,
            Some(rom),
            None,
            None,
            config,
            &mut Forgetful,
        )
        .map_err(|error| MachineError(format!("cannot load the ROM: {error}")))
    }

    fn inputs(pads: [Pad; 2]) -> GenesisInputs {
        let [p1, p2] = pads.map(controller);
        GenesisInputs { p1, p2 }
    }
}

fn controller(pad: Pad) -> GenesisController {
    GenesisController::ThreeButton(GenesisJoypadState {
        up: pad.held(Button::Up),
        down: pad.held(Button::Down),
        left: pad.held(Button::Left),
        right: pad.held(Button::Right),
        a: pad.held(Button::A),
        b: pad.held(Button::B),
        c: pad.held(Button::C),
        start: pad.held(Button::Start),
        ..GenesisJoypadState::default()
    })
}

/// A Mega Drive running one cartridge. With `BORDER` its picture includes the
/// lines above and below, which many televisions hide and some emulators show.
pub struct MegaDrive<const BORDER: bool = false>(Console<Genesis<BORDER>>);

impl MegaDrive {
    /// Powers on with `rom` in the slot.
    ///
    /// # Errors
    ///
    /// When `rom` is not a Mega Drive ROM.
    pub fn new(rom: Vec<u8>) -> Result<MegaDrive, MachineError> {
        Console::new(rom::mega_drive(rom)?).map(MegaDrive)
    }
}

impl MegaDrive<true> {
    /// Powers on with `rom` in the slot, showing the border.
    ///
    /// # Errors
    ///
    /// When `rom` is not a Mega Drive ROM.
    pub fn with_border(rom: Vec<u8>) -> Result<MegaDrive<true>, MachineError> {
        Console::new(rom::mega_drive(rom)?).map(MegaDrive)
    }
}

impl<const BORDER: bool> Machine for MegaDrive<BORDER> {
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
