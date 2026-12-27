//! The part both consoles share: running a core one frame at a time.

use crate::host::{Battery, Screen, Speaker};
use jgenesis_common::frontend::{ConstantInputPoller, EmulatorTrait, TickEffect};
use rivet_machine::{Inside, MachineError, Pad};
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

    /// After how many frames at most the core has handed over what was saved.
    const SAVE_FRAMES: u32;

    /// Powers on a console with a validated ROM.
    fn power_on(rom: Vec<u8>, battery: &mut Battery) -> Result<Self::Emulator, MachineError>;

    /// Whether the cartridge has memory that lasts.
    fn saves(emulator: &Self::Emulator) -> bool;

    /// The work memory and the stack.
    fn look_inside(emulator: &mut Self::Emulator) -> Inside;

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
    battery: Battery,
}

impl<C: Core> Console<C> {
    pub(crate) fn new(rom: Vec<u8>) -> Result<Self, MachineError> {
        let mut battery = Battery::default();
        let emulator = power_on::<C>(rom.clone(), &mut battery)?;
        Ok(Console {
            rom,
            emulator: Some(emulator),
            screen: Screen::new(C::SIZE.0, C::SIZE.1),
            speaker: Speaker::default(),
            battery,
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
        let (screen, speaker, battery) = (&mut self.screen, &mut self.speaker, &mut self.battery);
        // A core can panic on a hostile ROM, and its state is then unusable.
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            run_frame(emulator, &inputs, screen, speaker, battery)
        }));
        outcome.unwrap_or_else(|_| {
            self.emulator = None;
            Err(MachineError("the emulator crashed running this ROM".into()))
        })
    }

    pub(crate) fn reset(&mut self) {
        self.hand_over();
        self.power_cycle();
    }

    pub(crate) fn insert_save(&mut self, bytes: &[u8]) {
        self.battery = Battery::holding(bytes);
        self.power_cycle();
    }

    pub(crate) fn take_save(&mut self) -> Option<Vec<u8>> {
        self.battery.take()
    }

    pub(crate) fn look_inside(&mut self) -> Option<Inside> {
        self.emulator.as_mut().map(C::look_inside)
    }

    /// Lets the console run on, unseen, until it has handed over what was saved.
    fn hand_over(&mut self) {
        if !self.emulator.as_ref().is_some_and(C::saves) {
            return;
        }
        for _ in 0..C::SAVE_FRAMES {
            if self.step([Pad::default(); 2]).is_err() {
                return;
            }
        }
    }

    fn power_cycle(&mut self) {
        self.screen.clear();
        self.speaker.clear();
        // The same ROM powered on before, so this cannot fail in practice; if
        // it does, `step` reports the console as crashed.
        self.emulator = power_on::<C>(self.rom.clone(), &mut self.battery).ok();
    }
}

fn power_on<C: Core>(rom: Vec<u8>, battery: &mut Battery) -> Result<C::Emulator, MachineError> {
    catch_unwind(AssertUnwindSafe(|| C::power_on(rom, battery)))
        .unwrap_or_else(|_| Err(MachineError("the emulator cannot load this ROM".into())))
}

fn run_frame<E: EmulatorTrait>(
    emulator: &mut E,
    inputs: &E::Inputs,
    screen: &mut Screen,
    speaker: &mut Speaker,
    battery: &mut Battery,
) -> Result<(), MachineError> {
    let mut poller = ConstantInputPoller(inputs);
    for _ in 0..MAX_TICKS_PER_FRAME {
        let effect = emulator
            .tick(screen, speaker, &mut poller, battery)
            .map_err(|error| MachineError(format!("emulation failed: {error}")))?;
        if effect == TickEffect::FrameRendered {
            break;
        }
    }
    Ok(())
}
