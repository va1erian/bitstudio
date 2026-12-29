//! Hand-built MIR programs booted on the emulated console.

#![allow(dead_code)]

use std::path::PathBuf;

use rivet_emu::MegaDrive;
use rivet_machine::{Machine, Pad, picture_png};
use rivet_mir::assets::{Assets, Piece, SpriteImage};
use rivet_mir::{
    BinOp, CmpOp, Expr, Func, FuncId, Global, HalOp, LocalId, Program, Stmt, Target, Ty,
};

/// Frames enough to clear memory and run the first `EndFrame`s.
pub const BOOT: u32 = 30;
pub const BACK: i32 = 0;
pub const FRONT: i32 = 1;

pub fn u8c(v: i32) -> Expr {
    Expr::Const(v, Ty::U8)
}
pub fn u16c(v: i32) -> Expr {
    Expr::Const(v, Ty::U16)
}
pub fn i16c(v: i32) -> Expr {
    Expr::Const(v, Ty::I16)
}
pub fn local(i: u16) -> Expr {
    Expr::Local(LocalId(i))
}
pub fn binary(op: BinOp, ty: Ty, a: Expr, b: Expr) -> Expr {
    Expr::Binary(op, ty, Box::new(a), Box::new(b))
}
pub fn compare(op: CmpOp, ty: Ty, a: Expr, b: Expr) -> Expr {
    Expr::Compare(op, ty, Box::new(a), Box::new(b))
}

pub fn hal(op: HalOp, args: Vec<Expr>) -> Stmt {
    Stmt::Hal(None, op, args)
}

pub fn color(index: i32, rgb: [u8; 3]) -> Stmt {
    let value = i32::from(Target::MegaDrive.color(rgb));
    hal(HalOp::SetColor, vec![u8c(index), u16c(value)])
}

pub fn cell(layer: i32, x: i32, y: i32, value: u16) -> Stmt {
    let args = vec![u8c(layer), u16c(x), u16c(y), u16c(i32::from(value))];
    hal(HalOp::SetCell, args)
}

pub fn sprite(image: i32, frame: i32, x: i32, y: i32, flags: i32) -> Stmt {
    let args = vec![u8c(image), u8c(frame), i16c(x), i16c(y), u8c(flags)];
    hal(HalOp::Sprite, args)
}

pub fn end_frame() -> Stmt {
    hal(HalOp::EndFrame, vec![])
}

pub fn forever(body: Vec<Stmt>) -> Stmt {
    Stmt::Loop {
        cond: None,
        body,
        step: Vec::new(),
    }
}

/// `for local = from; local < to; local += 1 { body }` over `U16`.
pub fn count(index: u16, from: i32, to: i32, body: Vec<Stmt>) -> [Stmt; 2] {
    let next = binary(BinOp::Add, Ty::U16, local(index), u16c(1));
    [
        Stmt::SetLocal(LocalId(index), u16c(from)),
        Stmt::Loop {
            cond: Some(compare(CmpOp::Lt, Ty::U16, local(index), u16c(to))),
            body,
            step: vec![Stmt::SetLocal(LocalId(index), next)],
        },
    ]
}

/// A tile with each pixel's colour chosen by `color(x, y)`.
fn tile(color: impl Fn(u8, u8) -> u8) -> Vec<u8> {
    (0..8)
        .flat_map(|y| (0..4).map(move |x| (x, y)))
        .map(|(x, y)| color(2 * x, y) << 4 | color(2 * x + 1, y))
        .collect()
}

/// Colours of the test palettes.
pub const RED: [u8; 3] = [255, 0, 0];
pub const GREEN: [u8; 3] = [0, 255, 0];
pub const BLUE: [u8; 3] = [0, 0, 255];
pub const WHITE: [u8; 3] = [255, 255, 255];
pub const YELLOW: [u8; 3] = [255, 255, 0];
pub const BLACK: [u8; 3] = [0, 0, 0];
pub const MAGENTA: [u8; 3] = [255, 0, 255];

/// Tile numbers: 1..=4 are solid colours 1..=4, 5 shows colours 1, 2, 3, 4 in
/// its top left, top right, bottom left and bottom right quarters.
pub const QUARTERS: u16 = 5;

/// Sprite 0: frame 0 is the quartered tile, frame 1 solid green. Sprite 1:
/// 16x8, a red piece left of a green piece. Sprite 2: solid blue, palette 0.
pub fn assets() -> Assets {
    let mut tiles = vec![0; 32];
    for c in 1..=4 {
        tiles.extend(tile(|_, _| c));
    }
    tiles.extend(tile(|x, y| 1 + u8::from(x >= 4) + 2 * u8::from(y >= 4)));
    let mut palette = vec![0; 64];
    for (i, rgb) in [RED, GREEN, BLUE, WHITE].into_iter().enumerate() {
        palette[1 + i] = Target::MegaDrive.color(rgb);
        palette[17 + i] = Target::MegaDrive.color(YELLOW);
    }
    let piece = |dx, tile| Piece {
        dx,
        dy: 0,
        w: 1,
        h: 1,
        tile,
    };
    let image = |width, frames| SpriteImage {
        width,
        height: 8,
        palette: 0,
        frames,
    };
    Assets {
        stages: Vec::new(),
        tiles,
        sprite_tiles: Vec::new(),
        palette,
        sprites: vec![
            image(8, vec![vec![piece(0, QUARTERS)], vec![piece(0, 2)]]),
            image(16, vec![vec![piece(0, 1), piece(8, 2)]]),
            image(8, vec![vec![piece(0, 3)]]),
        ],
        ..Assets::default()
    }
}

/// A program that is one function with the given locals, and one that does nothing
/// at each blank: all compiled programs have one, and it must not take the time of
/// uploads.
pub fn program(locals: Vec<Ty>, globals: Vec<Global>, body: Vec<Stmt>) -> Program {
    let main = Func {
        name: "main".into(),
        params: 0,
        locals,
        ret: None,
        body,
    };
    let blank = Func {
        name: "blank".into(),
        params: 1,
        locals: vec![Ty::U16],
        ret: None,
        body: Vec::new(),
    };
    Program {
        target: Target::MegaDrive,
        title: "Test".into(),
        files: Vec::new(),
        globals,
        tables: Vec::new(),
        funcs: vec![main, blank],
        entry: FuncId(0),
        at_blank: Some(FuncId(1)),
        assets: assets(),
    }
}

pub struct Console {
    pub machine: MegaDrive,
    pub audio: Vec<[f32; 2]>,
}

impl Console {
    pub fn boot(program: &Program) -> Console {
        let rom = rivet_m68k::build(program).unwrap_or_else(|e| panic!("{e}"));
        Console {
            machine: MegaDrive::new(rom.bytes).expect("the ROM loads"),
            audio: Vec::new(),
        }
    }

    pub fn run(&mut self, frames: u32, pad: u16) {
        for _ in 0..frames {
            self.machine
                .step([Pad(pad.into()), Pad(0)])
                .expect("it runs");
            self.machine.take_audio(&mut self.audio);
        }
    }

    pub fn pixel(&self, x: usize, y: usize) -> [u8; 3] {
        let at = 4 * (y * 320 + x);
        let p = &self.machine.picture()[at..at + 3];
        [p[0], p[1], p[2]]
    }

    /// The pixel with each channel rounded to fully off or on.
    pub fn hue(&self, x: usize, y: usize) -> [u8; 3] {
        self.pixel(x, y).map(|c| if c >= 128 { 255 } else { 0 })
    }

    /// Saves the picture as `shots/m68k_<name>.png` in the workspace.
    pub fn shot(&self, name: &str) {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../shots");
        std::fs::create_dir_all(&directory).expect("shots directory");
        let png = picture_png(&self.machine).expect("a picture");
        let path = directory.join(format!("m68k_{name}.png"));
        std::fs::write(path, png).expect("written");
    }
}
