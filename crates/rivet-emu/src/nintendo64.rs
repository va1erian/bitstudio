//! The Nintendo 64, on the core of RustyN64.

use crate::rom;
use rivet_machine::{Button, Machine, MachineError, Pad, Resampler, SAMPLE_RATE};
use rustyn64_core::{System, boot, vi};
use std::panic::{AssertUnwindSafe, catch_unwind};

const WIDTH: usize = 320;
const HEIGHT: usize = 240;

/// The steps of the core's one clock in a picture. It has 187.5 million in a second
/// (`MASTER_HZ` in its `scheduler.rs`), and its video part makes 60 pictures of them
/// (`VI_FIELD_HZ` in `vi.rs`).
const PICTURE_TICKS: u64 = 187_500_000 / 60;

/// The bit of each button in what a pad says (`joypad_buttons_t` in libdragon's
/// `include/joypad.h`). The third action is the trigger below the stick. The fourth, and
/// `select`, have no button of their own, and get the yellow ones that point up and down.
const BUTTONS: [(Button, u16); 12] = [
    (Button::Up, 1 << 11),
    (Button::Down, 1 << 10),
    (Button::Left, 1 << 9),
    (Button::Right, 1 << 8),
    (Button::A, 1 << 15),
    (Button::B, 1 << 14),
    (Button::C, 1 << 13),
    (Button::Start, 1 << 12),
    (Button::Y, 1 << 3),
    (Button::L, 1 << 5),
    (Button::R, 1 << 4),
    (Button::Select, 1 << 2),
];

/// How far a stick goes in the numbers of the console (`JOYPAD_RANGE_N64_STICK_MAX` in the
/// same file).
const STICK_REACH: i32 = 90;

/// The core has no registers of the memory chips, so that the start code of a cartridge finds
/// no memory when it sets them up. It leaves that out if this register of the memory's
/// interface is not 0, as after the button for a reset (`ipl3.c` and `rdram.c` in libdragon's
/// `boot`; the names are theirs).
const RI_SELECT: usize = 3;
const MEMORY_IS_UP: u32 = 0x14;

/// Where the memory with a battery is for the chip that reads cartridges (`SAVE_PI_BASE` in
/// the core's `save.rs`).
const SAVES_AT: u32 = 0x0800_0000;

/// A running Nintendo 64 with its cartridge.
pub struct Nintendo64 {
    rom: Vec<u8>,
    /// `None` after the core crashed, until a reset.
    system: Option<System>,
    rgba: Vec<u8>,
    /// The start of a line that the program has not ended yet.
    line: Vec<u8>,
    lines: Vec<String>,
    /// For the rate at which the program plays. It may choose another one at any time.
    resampler: Option<(u32, Resampler)>,
    /// Samples produced and not taken yet.
    samples: Vec<[f32; 2]>,
    /// What the cartridge had saved when someone last looked.
    saved: Vec<u8>,
}

/// Lines beyond this many are dropped until someone takes the log.
const MOST_LINES: usize = 1000;

/// A line that never ends is cut here.
const LONGEST_LINE: usize = 4096;

impl Nintendo64 {
    /// Starts a console with a cartridge, in the byte order of the console.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub fn new(cartridge: Vec<u8>) -> Result<Nintendo64, MachineError> {
        rom::nintendo_64(&cartridge)?;
        let system = power_on(&cartridge)?;
        Ok(Nintendo64 {
            saved: system.bus.cart.save().to_vec(),
            rom: cartridge,
            system: Some(system),
            rgba: black(),
            line: Vec::new(),
            lines: Vec::new(),
            resampler: None,
            samples: Vec::new(),
        })
    }

    /// Starts again with these bytes in the memory of the cartridge that has a battery.
    fn restart(&mut self, saved: &[u8]) {
        self.rgba = black();
        self.line.clear();
        self.lines.clear();
        self.resampler = None;
        self.samples.clear();
        // The same cartridge was started before, so this cannot fail in practice; if it
        // does, `step` reports the console as crashed.
        self.system = power_on(&self.rom).ok();
        if let Some(system) = &mut self.system {
            for (at, byte) in (SAVES_AT..).zip(saved) {
                system.bus.cart.save_device_mut().pi_write(at, *byte);
            }
        }
    }

    /// Keeps what the console was heard to play in the last picture.
    fn listen(&mut self) {
        let Some(system) = &mut self.system else {
            return;
        };
        let played = system.bus.drain_audio_samples();
        let rate = system.bus.audio.sample_rate();
        if played.is_empty() || rate == 0 {
            let silence = SAMPLE_RATE as usize / 60;
            self.samples.resize(self.samples.len() + silence, [0.0; 2]);
            return;
        }
        if self.resampler.as_ref().is_none_or(|(old, _)| *old != rate) {
            self.resampler = Some((rate, Resampler::new(f64::from(rate))));
        }
        let level = |sample: i16| f32::from(sample) / 32_768.0;
        let mut heard = played.iter().map(|both| [both.left, both.right].map(level));
        let mut source = || heard.next();
        if let Some((_, resampler)) = &mut self.resampler {
            while let Some(sample) = resampler.next(&mut source) {
                self.samples.push(sample);
            }
        }
    }

    /// Splits what the program printed into lines. It goes through a device for developers
    /// in the address space of the cartridge, the IS-Viewer.
    fn read_log(&mut self) {
        let Some(system) = &mut self.system else {
            return;
        };
        for byte in system.bus.take_isviewer_output() {
            if byte != b'\n' {
                self.line.push(byte);
            }
            if byte == b'\n' || self.line.len() == LONGEST_LINE {
                let line = String::from_utf8_lossy(&self.line).into_owned();
                self.line.clear();
                if self.lines.len() < MOST_LINES {
                    self.lines.push(line);
                }
            }
        }
    }
}

fn black() -> Vec<u8> {
    [0, 0, 0, 255].repeat(WIDTH * HEIGHT)
}

fn power_on(rom: &[u8]) -> Result<System, MachineError> {
    let start = || {
        let mut system = System::new(0);
        boot::hle_boot(&mut system, rom).ok()?;
        system.bus.rcp.ri[RI_SELECT] = MEMORY_IS_UP;
        let pads = [true, true, false, false];
        system.bus.cart.pif_set_controllers_connected(pads);
        Some(system)
    };
    let system = catch_unwind(AssertUnwindSafe(start));
    let failed = || MachineError("the emulator cannot start this cartridge".into());
    system.ok().flatten().ok_or_else(failed)
}

/// What a pad says: its buttons, and where its stick is, to the right and up.
fn pad_word(pad: Pad) -> u32 {
    let held = BUTTONS.iter().filter(|(button, _)| pad.held(*button));
    let held = held.fold(0, |all, (_, bit)| all | bit);
    let stick = pad.stick();
    let [x, up] = [stick.x, stick.up].map(|part| {
        let part = i32::from(part) * STICK_REACH;
        (part + part.signum() * 63) / 127
    });
    u32::from(held) << 16 | (x as u32 & 0xFF) << 8 | up as u32 & 0xFF
}

/// Copies the picture that the video part shows, if it is one of ours: 320 pixels wide, with
/// 16 bits for each. The lines are taken as they are in memory, without the filters of the
/// real console, so that every machine is compared by the pixels that its program drew. One
/// that is switched off is black.
fn show(system: &System, rgba: &mut [u8]) {
    const OFF: u32 = 0;
    const DEPTH_16: u32 = 2;
    let bus = &system.bus;
    let mode = bus.vi.read(vi::VI_CTRL) & 3;
    if mode == OFF {
        rgba.copy_from_slice(&black());
    }
    if mode != DEPTH_16 || bus.vi.read(vi::VI_WIDTH) != WIDTH as u32 {
        return;
    }
    let from = bus.vi.read(vi::VI_ORIGIN) as usize & 0xFF_FFFF;
    let Some(pixels) = bus.rdram.get(from..from + WIDTH * HEIGHT * 2) else {
        return;
    };
    let pixels = pixels.as_chunks::<2>().0.iter();
    for (pixel, to) in pixels.zip(rgba.as_chunks_mut::<4>().0) {
        let pixel = u16::from_be_bytes(*pixel);
        let part = |shift: u16| {
            let part = (pixel >> shift & 31) as u8;
            part << 3 | part >> 2
        };
        *to = [part(11), part(6), part(1), 255];
    }
}

impl Machine for Nintendo64 {
    fn size(&self) -> (u32, u32) {
        (WIDTH as u32, HEIGHT as u32)
    }

    fn step(&mut self, pads: [Pad; 2]) -> Result<(), MachineError> {
        let Some(system) = self.system.as_mut() else {
            return Err(MachineError("the emulator crashed; reset it".into()));
        };
        let [first, second] = pads.map(pad_word);
        system.bus.controllers = [first, second, 0, 0];
        // A core can panic on a hostile program, and its state is then unusable.
        let run = AssertUnwindSafe(|| {
            let end = system.master_ticks() + PICTURE_TICKS;
            // Says which of its short cuts it took, for its own tests.
            let _ = system.run_until_exec(end);
            show(system, &mut self.rgba);
        });
        if catch_unwind(run).is_err() {
            self.system = None;
            let problem = "the emulator crashed running this program";
            return Err(MachineError(problem.into()));
        }
        self.listen();
        self.read_log();
        Ok(())
    }

    fn picture(&self) -> &[u8] {
        &self.rgba
    }

    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        out.append(&mut self.samples);
    }

    fn take_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.lines)
    }

    fn reset(&mut self) {
        let system = self.system.as_ref();
        let saved = system.map_or(self.saved.clone(), |s| s.bus.cart.save().to_vec());
        self.restart(&saved);
    }

    fn insert_save(&mut self, bytes: &[u8]) {
        if bytes.len() == self.saved.len() {
            self.saved = bytes.to_vec();
        } else {
            self.saved.fill(0);
        }
        self.restart(&self.saved.clone());
    }

    fn take_save(&mut self) -> Option<Vec<u8>> {
        let saved = self.system.as_ref()?.bus.cart.save();
        if saved == self.saved {
            return None;
        }
        self.saved = saved.to_vec();
        Some(self.saved.clone())
    }
}

#[cfg(test)]
mod blank_tests;
