//! The part both consoles share: running a core one frame at a time.

use crate::host::{Forgetful, Screen, Speaker};
use jgenesis_common::frontend::{ConstantInputPoller, EmulatorTrait, TickEffect};
use rivet_machine::{MachineError, Pad};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// A frame takes well under this many ticks; the bound only stops a core that
/// no longer produces frames from hanging the caller.
const MAX_TICKS_PER_FRAME: u32 = 1_000_000;

/// What tells one console from the other.
pub(crate) trait Core {
    /// The jgenesis emulator.
    type Emulator: EmulatorTrait;

    /// The picture size.
    const SIZE: (u32, u32);

    /// Powers on a console with a validated ROM.
    fn power_on(rom: Vec<u8>) -> Result<Self::Emulator, MachineError>;

    /// The core's inputs with the two portable pads held.
    fn inputs(pads: [Pad; 2]) -> <Self::Emulator as EmulatorTrait>::Inputs;
}

/// A running console with its cartridge.
pub(crate) struct Console<C: Core> {
    rom: Vec<u8>,
    /// `None` after the core crashed, until a reset.
    emulator: Option<C::Emulator>,
    screen: Screen,
    speaker: Speaker,
}

impl<C: Core> Console<C> {
    pub(crate) fn new(rom: Vec<u8>) -> Result<Self, MachineError> {
        let emulator = power_on::<C>(rom.clone())?;
        Ok(Console {
            rom,
            emulator: Some(emulator),
            screen: Screen::new(C::SIZE.0, C::SIZE.1),
            speaker: Speaker::default(),
        })
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        self.screen.size()
    }

    pub(crate) fn picture(&self) -> &[u8] {
        self.screen.rgba()
    }

    pub(crate) fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        self.speaker.take(out);
    }

    /// Runs until the next picture is complete.
    pub(crate) fn step(&mut self, pads: [Pad; 2]) -> Result<(), MachineError> {
        let Some(emulator) = self.emulator.as_mut() else {
            return Err(MachineError("the emulator crashed; reset it".into()));
        };
        let inputs = C::inputs(pads);
        let (screen, speaker) = (&mut self.screen, &mut self.speaker);
        // A core can panic on a hostile ROM, and its state is then unusable.
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            run_frame(emulator, &inputs, screen, speaker)
        }));
        outcome.unwrap_or_else(|_| {
            self.emulator = None;
            Err(MachineError("the emulator crashed running this ROM".into()))
        })
    }

    pub(crate) fn reset(&mut self) {
        self.screen.clear();
        self.speaker.clear();
        // The same ROM powered on before, so this cannot fail in practice; if
        // it does, `step` reports the console as crashed.
        self.emulator = power_on::<C>(self.rom.clone()).ok();
    }
}

fn power_on<C: Core>(rom: Vec<u8>) -> Result<C::Emulator, MachineError> {
    catch_unwind(AssertUnwindSafe(|| C::power_on(rom)))
        .unwrap_or_else(|_| Err(MachineError("the emulator cannot load this ROM".into())))
}

fn run_frame<E: EmulatorTrait>(
    emulator: &mut E,
    inputs: &E::Inputs,
    screen: &mut Screen,
    speaker: &mut Speaker,
) -> Result<(), MachineError> {
    let mut poller = ConstantInputPoller(inputs);
    for _ in 0..MAX_TICKS_PER_FRAME {
        let effect = emulator
            .tick(screen, speaker, &mut poller, &mut Forgetful)
            .map_err(|error| MachineError(format!("emulation failed: {error}")))?;
        if effect == TickEffect::FrameRendered {
            break;
        }
    }
    Ok(())
}
