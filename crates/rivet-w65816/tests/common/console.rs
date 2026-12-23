//! Boots built ROMs on the emulated console and looks at the picture.

// Each test binary uses its own part of this module.
#![allow(dead_code)]

use std::path::Path;

use rivet_emu::Snes;
use rivet_machine::{Machine, Pad, picture_png};
use rivet_mir::Program;

pub struct Console(pub Snes);

/// Builds `program` and powers a console on with it.
pub fn boot(program: &Program) -> Console {
    let rom = rivet_w65816::build(program).unwrap_or_else(|e| panic!("{e}"));
    Console(Snes::new(rom.bytes).unwrap_or_else(|e| panic!("{e}")))
}

impl Console {
    pub fn run_with(&mut self, frames: u32, pads: [Pad; 2]) {
        for _ in 0..frames {
            self.0.step(pads).expect("the console runs");
        }
    }

    pub fn run(&mut self, frames: u32) {
        self.run_with(frames, [Pad::default(); 2]);
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        let at = ((y * 256 + x) * 4) as usize;
        self.0.picture()[at..at + 3].try_into().unwrap()
    }

    /// The pixel's colour as a name: the tests use only saturated colours.
    pub fn color(&self, x: u32, y: u32) -> &'static str {
        name(self.pixel(x, y))
    }

    pub fn shot(&self, file: &str) {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shots");
        std::fs::create_dir_all(&dir).unwrap();
        let png = picture_png(&self.0).unwrap();
        std::fs::write(dir.join(format!("snes_{file}.png")), png).unwrap();
    }
}

fn name([r, g, b]: [u8; 3]) -> &'static str {
    let on = |c: u8| c > 0xC0;
    let off = |c: u8| c < 0x40;
    match (on(r), on(g), on(b), off(r), off(g), off(b)) {
        (_, _, _, true, true, true) => "black",
        (true, true, true, ..) => "white",
        (true, _, _, _, true, true) => "red",
        (_, true, _, true, _, true) => "green",
        (_, _, true, true, true, _) => "blue",
        (true, true, _, _, _, true) => "yellow",
        (_, true, true, true, _, _) => "cyan",
        (true, _, true, _, true, _) => "magenta",
        _ => "other",
    }
}
