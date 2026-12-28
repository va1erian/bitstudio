//! Static allocation of work RAM.
//!
//! `$FF8000..` is reached by sign-extended 16-bit addresses, so it holds the
//! runtime's variables, scalar globals, function frames and as many arrays as
//! fit. `$FF0000..` holds the playfield shadow maps, the tiles that letters are
//! drawn into, the canvas, the values of single lines, the state of
//! streamed sprites, room to unpack pictures and the remaining arrays.
//! Functions never recurse, so each frame is placed above the frames of every
//! possible caller and unrelated functions share memory.

use rivet_mir::footprint::{Area, Memory, Variables};
use rivet_mir::pack::PIECE_BYTES;
use rivet_mir::{Global, Program, Ty};

use super::calls::CallGraph;
use crate::BuildError;

/// Start of work RAM (Genesis Software Manual, "Memory Map").
pub(crate) const RAM: u32 = 0x00FF_0000;
/// Its size (Genesis Software Manual, "Memory Map").
const RAM_BYTES: u32 = 0x1_0000;
/// Two playfield shadow maps of 64x32 words each.
pub(crate) const SHADOW_BYTES: u32 = 2 * 64 * 32 * 2;
/// Where [`HIGH`] begins, as an address of the bus: what is placed from [`RAM`] on ends here.
const LOW_END: u32 = RAM + 0x8000;
/// First address reached by `(xxx).w` in RAM, as a 32-bit value.
pub(crate) const HIGH: u32 = 0xFFFF_8000;
/// Bytes of runtime variables at [`HIGH`]; `runtime/defs.s` lays them out.
pub(crate) const RUNTIME_BYTES: u32 = 0x500;
/// What `runtime/lines.s` keeps: three words for every line and two lists of
/// colours.
const LINE_BYTES: u32 = 3 * 2 * 224 + 2 * (2 + 4 * 225);
/// The stack occupies the top of RAM and grows down from 0. The deepest calls take
/// half of it, and an interrupt that plays music, and another in it, a quarter.
const STACK_BYTES: u32 = 0x400;
const HIGH_END: u32 = 0u32.wrapping_sub(STACK_BYTES);

/// Where everything lives. Addresses at or above [`HIGH`] are short.
pub(crate) struct Layout {
    pub globals: Vec<u32>,
    /// Address of every local of every function.
    pub locals: Vec<Vec<u32>>,
    /// The copy of the tiles that letters are drawn into.
    pub letters: u32,
    /// The bitmap that programs draw into.
    pub canvas: u32,
    /// The values of single lines, in a program that has them.
    pub lines: u32,
    /// What is known of the rooms for frames of sprites, in a program that has them.
    pub streams: u32,
    /// Where a piece of packed pictures is unpacked, in a program that has them.
    pub pack: u32,
    /// The RAM in use, stack included.
    pub ram: Area,
}

/// Bytes a scalar takes: 8-bit values are kept as words.
pub(crate) fn scalar_bytes(ty: Ty) -> u32 {
    ty.bytes().max(2)
}

fn array_bytes(global: &Global, len: u16) -> u32 {
    (global.ty.bytes() * u32::from(len)).next_multiple_of(2)
}

pub(crate) fn layout(program: &Program, graph: &CallGraph) -> Result<Layout, BuildError> {
    let mut variables = Variables::default();
    for global in &program.globals {
        let bytes = match global.len {
            Some(len) => array_bytes(global, len),
            None => scalar_bytes(global.ty),
        };
        variables.add(global, bytes);
    }
    let mut high = HIGH + RUNTIME_BYTES;
    let mut globals = vec![0; program.globals.len()];
    let scalars = program.globals.iter().enumerate();
    for (i, global) in scalars.clone().filter(|(_, g)| g.len.is_none()) {
        globals[i] = high;
        high = take(high, scalar_bytes(global.ty))?;
    }
    let (locals, frames) = frames(program, graph, high)?;
    high = take(high, frames)?;

    let mut arrays: Vec<(usize, u32)> = scalars
        .filter_map(|(i, g)| g.len.map(|len| (i, array_bytes(g, len))))
        .collect();
    // Small arrays first gets the most into short-addressable memory; if that
    // leaves a big one homeless, place the big ones first instead.
    arrays.sort_by_key(|&(_, bytes)| bytes);
    let letters = RAM + SHADOW_BYTES;
    let canvas = letters + 32 * u32::from(program.assets.lettering.tiles);
    let lines = canvas + crate::canvas::ram(program.assets.canvas);
    let has_lines = !program.assets.lines.is_empty();
    let streams = lines + if has_lines { LINE_BYTES } else { 0 };
    let pack = streams + crate::streams::ram(&program.assets);
    let has_packed = program.assets.packed;
    let low = pack + if has_packed { PIECE_BYTES as u32 } else { 0 };
    // Without an array to place there, nothing else would notice.
    if low > LOW_END {
        return Err(BuildError::OutOfRam);
    }
    place(&arrays, (high, low), &mut globals).or_else(|_| {
        arrays.reverse();
        place(&arrays, (high, low), &mut globals)
    })?;
    let parts = [
        ("Arrays and components", variables.arrays),
        ("Variables", variables.single),
        ("Local variables", frames),
        ("Letters", canvas - letters),
        ("Canvas", lines - canvas),
        ("Lines", streams - lines),
        ("Frames of sprites", pack - streams),
        ("Unpacking pictures", low - pack),
        ("Library", RUNTIME_BYTES + SHADOW_BYTES + variables.library),
        ("Stack", STACK_BYTES),
    ];
    Ok(Layout {
        globals,
        locals,
        letters,
        canvas,
        lines,
        streams,
        pack,
        ram: Area::new(Memory::WorkRam, RAM_BYTES, parts),
    })
}

/// Puts each array above `high` if it fits, else above `low`.
fn place(
    arrays: &[(usize, u32)],
    (mut high, mut low): (u32, u32),
    globals: &mut [u32],
) -> Result<(), BuildError> {
    for &(i, bytes) in arrays {
        if high.checked_add(bytes).is_some_and(|end| end <= HIGH_END) {
            globals[i] = high;
            high += bytes;
        } else if low + bytes <= LOW_END {
            globals[i] = low;
            low += bytes;
        } else {
            return Err(BuildError::OutOfRam);
        }
    }
    Ok(())
}

fn take(cursor: u32, bytes: u32) -> Result<u32, BuildError> {
    cursor
        .checked_add(bytes)
        .filter(|&end| end <= HIGH_END)
        .ok_or(BuildError::OutOfRam)
}

/// Overlays the frames along the call graph; returns addresses and the total.
fn frames(
    program: &Program,
    graph: &CallGraph,
    base: u32,
) -> Result<(Vec<Vec<u32>>, u32), BuildError> {
    let sizes: Vec<u32> = program
        .funcs
        .iter()
        .map(|f| f.locals.iter().map(|&ty| scalar_bytes(ty)).sum())
        .collect();
    let mut offsets = vec![0u32; program.funcs.len()];
    // What runs at a blank comes after all others, as it may interrupt any of them.
    let at_blank = graph.reached_from(program.at_blank);
    let mut top = 0;
    for blank in [false, true] {
        // Callers come before callees in the reverse of a callees-first order.
        let order = graph.callees_first.iter().rev().map(|id| id.index());
        for id in order.filter(|&id| at_blank[id] == blank) {
            if blank {
                offsets[id] = offsets[id].max(top);
            }
            let end = offsets[id] + sizes[id];
            for callee in &graph.callees[id] {
                offsets[callee.index()] = offsets[callee.index()].max(end);
            }
        }
        let ends = (0..sizes.len()).filter(|&id| at_blank[id] == blank);
        let end = ends.map(|id| offsets[id] + sizes[id]).max();
        top = top.max(end.unwrap_or(0));
    }
    let total = offsets.iter().zip(&sizes).map(|(o, s)| o + s).max();
    let total = total.unwrap_or(0);
    take(base, total)?;
    let locals = program
        .funcs
        .iter()
        .zip(&offsets)
        .map(|(func, &offset)| {
            let mut at = base + offset;
            func.locals
                .iter()
                .map(|&ty| {
                    let address = at;
                    at += scalar_bytes(ty);
                    address
                })
                .collect()
        })
        .collect();
    Ok((locals, total))
}
