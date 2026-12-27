//! The PlayStation, on the starpsx core.

use crate::{log::Log, rom};
use rivet_machine::{Button, Machine, MachineError, Pad, SAMPLE_RATE};
use starpsx_core::{Media, PSXBuilder, System};
use std::panic::{AssertUnwindSafe, catch_unwind};

const WIDTH: usize = 320;
const HEIGHT: usize = 240;

/// A frame takes about 290,000 instructions of the core's. The bound only stops one that
/// no longer produces frames.
const MAX_INSTRUCTIONS: u32 = 2_000_000;

/// The size of the console's own ROM.
const BOOT_BYTES: usize = 0x8_0000;

/// All that Rivet's programs need of that ROM. They print through the function at `$A0`,
/// which the core listens to, and which only has to return. The core puts the program in
/// when the processor comes to `$80030000` (`sideload_exe` in its `core/src/lib.rs`).
/// `docs/ps1-hardware.md` has more about it.
const BOOT: [u32; 10] = [
    0x3C08_1F80, // lui  t0, $1F80
    0x2409_0B88, // li   t1, $0B88
    0xAD09_1060, // sw   t1, $1060(t0)      the size of the memory, 2 MiB
    0x3C09_03E0, // lui  t1, $03E0          `jr ra`; the memory after it is `nop`
    0x3529_0008, // ori  t1, t1, $0008
    0x3C08_8000, // lui  t0, $8000
    0xAD09_00A0, // sw   t1, $00A0(t0)
    0x3C0A_8003, // lui  t2, $8003
    0x0140_0008, // jr   t2
    0x0000_0000, // nop
];

/// The bit of each button in what a pad says, where 0 is held. `runtime/pads.s` of
/// `rivet-ps1` reads them.
const BUTTONS: [(Button, u16); 8] = [
    (Button::Up, 1 << 4),
    (Button::Down, 1 << 6),
    (Button::Left, 1 << 7),
    (Button::Right, 1 << 5),
    (Button::A, 1 << 14),
    (Button::B, 1 << 13),
    (Button::C, 1 << 15),
    (Button::Start, 1 << 3),
];

/// A running PlayStation with its program.
pub struct PlayStation {
    exe: Vec<u8>,
    /// `None` after the core crashed, until a reset.
    system: Option<System>,
    rgba: Vec<u8>,
    log: Log,
    /// Samples produced and not taken yet.
    samples: usize,
}

impl PlayStation {
    /// Starts a console with the program in a PS-EXE file.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub fn new(exe: Vec<u8>) -> Result<PlayStation, MachineError> {
        rom::play_station(&exe)?;
        let system = power_on(&exe)?;
        Ok(PlayStation {
            exe,
            system: Some(system),
            rgba: black(),
            log: Log::new(),
            samples: 0,
        })
    }
}

fn black() -> Vec<u8> {
    [0, 0, 0, 255].repeat(WIDTH * HEIGHT)
}

fn power_on(exe: &[u8]) -> Result<System, MachineError> {
    let failed = || MachineError("the emulator cannot load this program".into());
    let start = || {
        let mut boot = vec![0; BOOT_BYTES];
        let code = BOOT.iter().flat_map(|word| word.to_le_bytes());
        boot.splice(..BOOT.len() * 4, code);
        let boot = boot.into_boxed_slice().try_into().ok()?;
        let media = Media::Executable(exe.to_vec());
        PSXBuilder::new(boot).with_media(media).build().ok()
    };
    let system = catch_unwind(AssertUnwindSafe(start));
    system.ok().flatten().ok_or_else(failed)
}

/// Runs until a picture is there, and copies it.
fn run_frame(system: &mut System, pad: Pad, rgba: &mut [u8]) -> Result<(), MachineError> {
    let held = BUTTONS.iter().filter(|(button, _)| pad.held(*button));
    let held = held.fold(0, |all, (_, bit)| all | bit);
    system.gamepad_mut().set_buttons(!held);
    let mut instructions = 0..MAX_INSTRUCTIONS;
    let frame = loop {
        if let Some(frame) = system.frame_buffer.take() {
            break frame;
        }
        if instructions.next().is_none() {
            return Err(MachineError("the console shows no picture".into()));
        }
        system.step_instruction(false);
    };
    // Lines come twice. Until the program has set the picture up, it has another size.
    if frame.resolution == [WIDTH, HEIGHT * 2] {
        let lines = frame.rgba.as_chunks::<WIDTH>().0.iter().step_by(2);
        for (line, to) in lines.zip(rgba.as_chunks_mut::<{ WIDTH * 4 }>().0) {
            for (pixel, to) in line.iter().zip(to.as_chunks_mut::<4>().0) {
                *to = [pixel.r, pixel.g, pixel.b, 255];
            }
        }
    }
    Ok(())
}

impl Machine for PlayStation {
    fn size(&self) -> (u32, u32) {
        (WIDTH as u32, HEIGHT as u32)
    }

    fn step(&mut self, pads: [Pad; 2]) -> Result<(), MachineError> {
        let Some(system) = self.system.as_mut() else {
            return Err(MachineError("the emulator crashed; reset it".into()));
        };
        // A core can panic on a hostile program, and its state is then unusable.
        let run = AssertUnwindSafe(|| run_frame(system, pads[0], &mut self.rgba));
        let outcome = self.log.listen(|| catch_unwind(run));
        self.samples += SAMPLE_RATE as usize / 60;
        outcome.unwrap_or_else(|_| {
            self.system = None;
            Err(MachineError(
                "the emulator crashed running this program".into(),
            ))
        })
    }

    fn picture(&self) -> &[u8] {
        &self.rgba
    }

    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        // Nothing makes sounds yet, but who plays them counts on their number.
        out.resize(out.len() + std::mem::take(&mut self.samples), [0.0; 2]);
    }

    fn take_log(&mut self) -> Vec<String> {
        self.log.take()
    }

    fn reset(&mut self) {
        self.rgba = black();
        self.samples = 0;
        self.log.take();
        // The same program was loaded before, so this cannot fail in practice; if it
        // does, `step` reports the console as crashed.
        self.system = power_on(&self.exe).ok();
    }
}
