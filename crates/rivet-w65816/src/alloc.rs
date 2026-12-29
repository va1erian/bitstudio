//! Where everything lives in bank `$7E`.
//!
//! | range | use |
//! |---|---|
//! | `$0000-$000F` | hardware layer arguments |
//! | `$0010-$002F` | arithmetic routines |
//! | `$0030-$005F` | runtime routines and variables |
//! | `$0060-$009F` | expression temporaries |
//! | `$00A0-$00FF` | the most used locals and scalar globals |
//! | `$0100-$1AFF` | the other locals |
//! | `$1B00-$1FFF` | stack |
//! | `$2000-$47FF` | the runtime's buffers |
//! | `$4800-$495F` | the colours |
//! | `$4960-$FFFF` | the state of streamed sprites, globals |
//!
//! Bank `$7F` begins with the tiles that letters are drawn into and what belongs to
//! their layer, the canvas, the values of single lines, a spotlight and room to unpack pictures.
//! Arrays that do not fit in `$7E` go behind them, smallest first in `$7E`.
//!
//! With an SA-1 the two banks are `$40` and `$41`, on the cartridge, and the first 256 bytes
//! and the stack in its internal RAM (`cartridge.rs`, `runtime/sa1.s`).
//!
//! Without recursion every local can have a fixed address. Two functions may
//! share one when neither can be active while the other is.

mod locals;

use rivet_mir::footprint::{Area, Memory, Variables};
use rivet_mir::pack::PIECE_BYTES;
use rivet_mir::{FuncId, GlobalId, LocalId, Program, Target, Ty};

use crate::cartridge::Cartridge;
use crate::{BuildError, canvas, letters, streams};

pub(crate) const HAL_ARGS: u16 = 0x00;
pub(crate) const MATH_A: u16 = 0x10;
pub(crate) const MATH_B: u16 = 0x14;
pub(crate) const MATH_R: u16 = 0x18;
pub(crate) const TEMPS: u16 = 0x60;
/// Bytes of temporaries.
pub(crate) const TEMPS_SIZE: u16 = 0x40;
/// What `runtime/lines.s` keeps: two tables of 224 words for each of three kinds
/// of value.
const LINE_BYTES: u32 = 3 * 2 * 2 * 224;
/// What `runtime/spans.s` keeps: two tables of 224 lines with two spans and a mask each.
const SPAN_BYTES: u32 = 2 * 6 * 224;
/// What `runtime/unpack.s` unpacks a piece of packed pictures into, and may write behind it.
const PACK_BYTES: u32 = PIECE_BYTES as u32 + 2;
/// Where the local variables start, the stack, and the runtime's buffers.
const LOCALS: u16 = 0xA0;
const STACK: u16 = 0x1B00;
const BUFFERS: u16 = 0x2000;
/// Where the colours are that the next blank may send, two bytes each.
pub(crate) const COLOURS: u16 = 0x4800;
/// Where global arrays and the remaining scalars start.
pub(crate) const GLOBALS: u16 = COLOURS + 2 * Target::Snes.colors() as u16;
/// Both banks of work RAM (jgenesis, `snes-core/src/memory.rs`, `MAIN_RAM_LEN`).
const RAM_BYTES: u32 = 0x2_0000;

/// The addresses of a program's variables.
pub(crate) struct Allocation {
    /// Whose memories these are.
    pub cartridge: Cartridge,
    globals: Vec<u16>,
    /// Which globals are in bank `$7F`.
    far: Vec<bool>,
    locals: Vec<Vec<u16>>,
    /// Where in `$7F` the values of single lines are, if there are any.
    pub lines: u32,
    /// Where in `$7F` the spans of a spotlight are, if there is one.
    pub spans: u32,
    /// Where in `$7F` a piece of packed pictures is unpacked, if there are any.
    pub pack: u32,
    /// The offset in `$7E` above the last global there.
    pub globals_end: u32,
    /// The offset in `$7F` above everything there.
    pub far_end: u32,
    /// The work RAM in use.
    pub ram: Area,
}

/// Work RAM a scalar of type `ty` takes: whole words.
pub(crate) fn words(ty: Ty) -> u16 {
    if ty == Ty::I32 { 4 } else { 2 }
}

impl Allocation {
    pub fn global(&self, id: GlobalId) -> u16 {
        self.globals[id.index()]
    }

    pub fn is_far(&self, id: GlobalId) -> bool {
        self.far[id.index()]
    }

    /// The 24-bit address of a global.
    pub fn address(&self, id: GlobalId) -> u32 {
        let at = u32::from(self.global(id));
        if at < 0x100 && !self.is_far(id) {
            return self.cartridge.page() + at;
        }
        let bank = self.cartridge.work_bank() + u32::from(self.is_far(id));
        (bank << 16) + at
    }

    pub fn local(&self, func: FuncId, id: LocalId) -> u16 {
        self.locals[func.index()][id.index()]
    }

    /// Places every variable, or says why it cannot.
    pub fn new(program: &Program, cartridge: Cartridge) -> Result<Allocation, BuildError> {
        let mut globals = vec![0u16; program.globals.len()];
        let mut far = vec![false; program.globals.len()];
        // Scalar globals compete with locals for the direct page.
        let placed = locals::place(program)?;
        let size = |i: usize| {
            let global = &program.globals[i];
            u32::from(words(global.ty)) * u32::from(global.len.unwrap_or(1))
        };
        // Scalars first, then arrays from the smallest, which are the likeliest
        // to be read often.
        let mut order: Vec<usize> = (0..program.globals.len()).collect();
        order.sort_by_key(|&i| (program.globals[i].len.is_some(), size(i)));
        let letters = letters::ram(&program.assets.lettering);
        let lines = letters + canvas::ram(program.assets.canvas);
        let has_lines = program.sets_lines() && !program.assets.lines.is_empty();
        let spans = lines + if has_lines { LINE_BYTES } else { 0 };
        let pack = spans
            + if program.has_spotlight() {
                SPAN_BYTES
            } else {
                0
            };
        let has_packed = program.assets.packed;
        let far_arrays = pack + if has_packed { PACK_BYTES } else { 0 };
        let streams = streams::ram(&program.assets);
        let (mut next, mut next_far) = (u32::from(GLOBALS) + streams, far_arrays);
        let mut variables = Variables::default();
        for i in order {
            if placed.globals[i].is_none() {
                variables.add(&program.globals[i], size(i));
            }
            if let Some(at) = placed.globals[i] {
                globals[i] = at;
            } else if next + size(i) <= 0x1_0000 {
                globals[i] = next as u16;
                next += size(i);
            } else if program.globals[i].len.is_some() && next_far + size(i) <= 0x1_0000 {
                globals[i] = next_far as u16;
                far[i] = true;
                next_far += size(i);
            } else {
                return Err(BuildError::TooLarge(format!(
                    "`{}` does not fit in work RAM",
                    program.globals[i].name
                )));
            }
        }
        let library = LOCALS + (GLOBALS - BUFFERS);
        let parts = [
            ("Arrays and components", variables.arrays),
            ("Variables", variables.single),
            ("Reserved for local variables", u32::from(STACK - LOCALS)),
            ("Letters", letters),
            ("Canvas", lines - letters),
            ("Lines", spans - lines),
            ("Spotlight", pack - spans),
            ("Unpacking pictures", far_arrays - pack),
            ("Frames of sprites", streams),
            ("Library", u32::from(library) + variables.library),
            ("Stack", u32::from(BUFFERS - STACK)),
        ];
        Ok(Allocation {
            cartridge,
            globals,
            far,
            locals: placed.locals,
            lines,
            spans,
            pack,
            globals_end: next,
            far_end: next_far,
            ram: Area::new(Memory::WorkRam, RAM_BYTES, parts),
        })
    }
}
