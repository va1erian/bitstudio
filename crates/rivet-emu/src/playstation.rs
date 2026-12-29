//! The PlayStation, on the starpsx core.

use crate::{card::Card, disc, log::Log, rom};
use rivet_machine::{Button, Machine, MachineError, Pad, Resampler, Stick};
use starpsx_core::{Media, PSXBuilder, System};
use std::panic::{AssertUnwindSafe, catch_unwind};

const WIDTH: usize = 320;
const HEIGHT: usize = 240;

/// The samples that its sound chip makes in a second.
const SOUND_RATE: f64 = 44_100.0;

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
const BUTTONS: [(Button, u16); 12] = [
    (Button::Up, 1 << 4),
    (Button::Down, 1 << 6),
    (Button::Left, 1 << 7),
    (Button::Right, 1 << 5),
    (Button::A, 1 << 14),
    (Button::B, 1 << 13),
    (Button::C, 1 << 15),
    (Button::Start, 1 << 3),
    (Button::Y, 1 << 12),
    (Button::L, 1 << 10),
    (Button::R, 1 << 11),
    (Button::Select, 1),
];

/// A running PlayStation with its program.
pub struct PlayStation {
    game: Game,
    /// The one in its first port.
    card: Card,
    /// `None` after the core crashed, until a reset.
    system: Option<System>,
    rgba: Vec<u8>,
    log: Log,
    resampler: Resampler,
    /// Samples produced and not taken yet.
    samples: Vec<[f32; 2]>,
}

/// What a console is started with.
struct Game {
    /// A PS-EXE file.
    exe: Vec<u8>,
    /// The image of the disc in its drive, if there is one.
    disc: Option<Vec<u8>>,
}

impl PlayStation {
    /// Starts a console with the program in a PS-EXE file, or with the image of a disc.
    ///
    /// # Errors
    ///
    /// When it is neither.
    pub fn new(file: Vec<u8>) -> Result<PlayStation, MachineError> {
        let game = if disc::is_disc(&file) {
            Game {
                exe: disc::program(&file)?,
                disc: Some(file),
            }
        } else {
            Game {
                exe: file,
                disc: None,
            }
        };
        rom::play_station(&game.exe)?;
        let card = Card::default();
        let system = power_on(&game, &card)?;
        Ok(PlayStation {
            game,
            card,
            system: Some(system),
            rgba: black(),
            log: Log::new(),
            resampler: Resampler::new(SOUND_RATE),
            samples: Vec::new(),
        })
    }

    /// Keeps what the console was heard to play in the last frame.
    fn listen(&mut self) {
        let Some(system) = &self.system else {
            return;
        };
        let level = |sample: i16| f32::from(sample) / 32_768.0;
        let mut heard = system.audio_samples.iter().map(|sides| sides.map(level));
        let mut source = || heard.next();
        while let Some(sample) = self.resampler.next(&mut source) {
            self.samples.push(sample);
        }
    }

    /// Takes over what the console wrote to its card in the last frame.
    fn keep_card(&mut self) {
        let card = self.system.as_mut().and_then(System::memory_card);
        if let Some(written) = card.and_then(|card| card.dirty_data()) {
            self.card.write(written);
        }
    }
}

fn black() -> Vec<u8> {
    [0, 0, 0, 255].repeat(WIDTH * HEIGHT)
}

/// A console with a game and nothing in its ports for cards.
fn without_card(game: &Game) -> Option<PSXBuilder> {
    let mut boot = vec![0; BOOT_BYTES];
    let code = BOOT.iter().flat_map(|word| word.to_le_bytes());
    boot.splice(..BOOT.len() * 4, code);
    let boot = boot.into_boxed_slice().try_into().ok()?;
    let console = PSXBuilder::new(boot).with_media(Media::Executable(game.exe.clone()));
    Some(match &game.disc {
        Some(disc) => console.with_media(Media::Binary(disc.clone())),
        None => console,
    })
}

fn power_on(game: &Game, card: &Card) -> Result<System, MachineError> {
    let failed = || MachineError("the emulator cannot load this program".into());
    let start = || without_card(game)?.with_card(card.image()).build().ok();
    let system = catch_unwind(AssertUnwindSafe(start));
    system.ok().flatten().ok_or_else(failed)
}

/// Runs until a picture is there, and copies it.
fn run_frame(system: &mut System, pad: Pad, rgba: &mut [u8]) -> Result<(), MachineError> {
    let held = BUTTONS.iter().filter(|(button, _)| pad.held(*button));
    let held = held.fold(0, |all, (_, bit)| all | bit);
    let gamepad = system.gamepad_mut();
    gamepad.set_buttons(!held);
    let Stick { x, up } = pad.stick();
    if (x, up) != (0, 0) {
        // The player pushes the button that wakes the sticks before the first use, and lets
        // it be.
        gamepad.set_analog_mode(true);
    }
    // A pad says 0 for the left and for above, and $80 for the middle.
    let left = [i16::from(x), -i16::from(up)].map(|part| (part + 0x80) as u8);
    gamepad.set_stick_axis((left[0], left[1]), (0x80, 0x80));
    system.run_until_vblank(false);
    let frame = system.frame_buffer.take();
    let frame = frame.ok_or_else(|| MachineError("the console shows no picture".into()))?;
    // Lines come twice. Until the program has set the picture up, it has another size.
    if frame.resolution == [WIDTH, HEIGHT * 2] {
        let lines = frame.rgba.as_chunks::<WIDTH>().0.iter().step_by(2);
        for (line, to) in lines.zip(rgba.as_chunks_mut::<{ WIDTH * 4 }>().0) {
            for (pixel, to) in line.iter().zip(to.as_chunks_mut::<4>().0) {
                let [red, green, blue] = [pixel.r, pixel.g, pixel.b].map(shade);
                *to = [red, green, blue, 255];
            }
        }
    }
    Ok(())
}

/// Part of a colour in the 8 bits that the other machines show for its 5. The core has a
/// table that is one more for some of them.
const fn shade(part: u8) -> u8 {
    part & 0xF8 | part >> 5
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
        let outcome = outcome.unwrap_or_else(|_| {
            self.system = None;
            Err(MachineError(
                "the emulator crashed running this program".into(),
            ))
        });
        self.listen();
        self.keep_card();
        outcome
    }

    fn picture(&self) -> &[u8] {
        &self.rgba
    }

    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        out.append(&mut self.samples);
    }

    fn take_log(&mut self) -> Vec<String> {
        self.log.take()
    }

    fn reset(&mut self) {
        self.rgba = black();
        self.resampler = Resampler::new(SOUND_RATE);
        self.samples.clear();
        self.log.take();
        // The same program was loaded before, so this cannot fail in practice; if it
        // does, `step` reports the console as crashed.
        self.system = power_on(&self.game, &self.card).ok();
    }

    fn insert_save(&mut self, bytes: &[u8]) {
        self.card = Card::holding(bytes);
        self.reset();
    }

    fn take_save(&mut self) -> Option<Vec<u8>> {
        self.card.take()
    }
}

#[cfg(test)]
mod card_tests;
