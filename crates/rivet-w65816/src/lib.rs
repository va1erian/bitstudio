//! The Super Nintendo backend of Rivet: from MIR to a bootable cartridge.
//!
//! [`build`] produces a HiROM + FastROM NTSC image with no external tools: the
//! code generator and the runtime are both assembly text for the assembler in
//! this crate, so [`Rom::listing`] shows everything that was built.

#![forbid(unsafe_code)]

mod alloc;
mod asm;
mod canvas;
mod cartridge;
mod codegen;
mod data;
mod letters;
mod link;
mod maps;
mod math;
mod samples;
mod spc;
mod streams;

use std::fmt;

use rivet_mir::assets::SNES_STILL_MAP;
use rivet_mir::footprint::{self, Footprint};
use rivet_mir::{FuncId, Program, Stmt, Target};

use cartridge::Cartridge;
pub use cartridge::Chip;

/// A built cartridge.
#[derive(Clone, Debug)]
pub struct Rom {
    /// The image; its size is a power of two.
    pub bytes: Vec<u8>,
    /// Addresses, bytes and assembly source, line by line.
    pub listing: String,
    /// Bytes from the start of work RAM up to the last global.
    pub ram_used: u32,
    /// Bytes of code and data in the ROM, without padding.
    pub rom_used: u32,
    /// What takes the console's memories.
    pub footprint: Footprint,
    /// The address in the program's memory of every global, by [`rivet_mir::GlobalId`]. An
    /// `I32` array is a plane of low words followed by a plane of high words;
    /// every other element is a word.
    pub globals: Vec<u32>,
    /// The ROM address of every function, by [`FuncId`].
    pub functions: Vec<u32>,
}

/// Why a program could not be built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildError {
    /// The program was lowered for another machine.
    WrongTarget(Target),
    /// The program or its graphics break a rule of the MIR or the hardware.
    Invalid(String),
    /// It needs more ROM or RAM than there is.
    TooLarge(String),
    /// A bug in this crate.
    Internal(String),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::WrongTarget(target) => write!(
                f,
                "the program was lowered for the {}, not the Super Nintendo",
                target.title()
            ),
            BuildError::Invalid(why) => write!(f, "invalid program: {why}"),
            BuildError::TooLarge(why) => write!(f, "program too large: {why}"),
            BuildError::Internal(why) => write!(f, "Super Nintendo backend error: {why}"),
        }
    }
}

impl std::error::Error for BuildError {}

impl From<asm::AsmError> for BuildError {
    fn from(error: asm::AsmError) -> Self {
        BuildError::Internal(format!("assembly {error}"))
    }
}

/// The functions each function is called by.
fn callers(program: &Program) -> Vec<Vec<usize>> {
    fn visit(body: &[Stmt], from: usize, out: &mut [Vec<usize>]) {
        for stmt in body {
            match stmt {
                Stmt::Call(_, callee, _) => {
                    if let Some(list) = out.get_mut(callee.index())
                        && !list.contains(&from)
                    {
                        list.push(from);
                    }
                }
                Stmt::If(_, then, other) => {
                    visit(then, from, out);
                    visit(other, from, out);
                }
                Stmt::Loop { body, step, .. } => {
                    visit(body, from, out);
                    visit(step, from, out);
                }
                _ => {}
            }
        }
    }
    let mut out = vec![Vec::new(); program.funcs.len()];
    for (i, func) in program.funcs.iter().enumerate() {
        visit(&func.body, i, &mut out);
    }
    out
}

fn validate(program: &Program) -> Result<(), BuildError> {
    if program.target != Target::Snes {
        return Err(BuildError::WrongTarget(program.target));
    }
    if let Some(op) = program.foreign_operation() {
        return Err(BuildError::Invalid(format!(
            "a Super Nintendo has no {op:?}"
        )));
    }
    let entry = program.funcs.get(program.entry.index());
    if !entry.is_some_and(|f| f.params == 0) {
        return Err(BuildError::Invalid("there is no entry function".into()));
    }
    if program.at_blank.is_some() {
        return Err(BuildError::Invalid("nothing is called at blanks".into()));
    }
    if program.tables.iter().any(|t| t.data.is_empty()) {
        return Err(BuildError::Invalid("a table is empty".into()));
    }
    // Both have DMA channel 7.
    if program.has_spotlight() && program.assets.canvas.tiles() != 0 {
        return Err(BuildError::Invalid("a spotlight beside a canvas".into()));
    }
    Ok(())
}

/// Compiles `program` into a cartridge image.
///
/// The MIR is assumed to be well typed, as the front end produces it.
pub fn build(program: &Program) -> Result<Rom, BuildError> {
    build_with(program, None)
}

/// The same for a cartridge with `chip` on it.
///
/// # Errors
///
/// Also when the program needs what there is not with that chip.
pub fn build_with(program: &Program, chip: Option<Chip>) -> Result<Rom, BuildError> {
    let cartridge = Cartridge { chip };
    validate(program)?;
    cartridge.validate(program)?;
    let alloc = alloc::Allocation::new(program, cartridge)?;
    let functions = callers(program)
        .into_iter()
        .enumerate()
        .map(|(i, callers)| {
            let text = codegen::function(program, &alloc, FuncId(i as u16))
                .map_err(BuildError::TooLarge)?;
            let name = program.funcs[i].name.clone();
            Ok(link::Function {
                name,
                text,
                callers,
            })
        })
        .collect::<Result<Vec<_>, BuildError>>()?;
    let sound = spc::image(&program.assets).map_err(BuildError::TooLarge)?;
    let (constants, mut blocks) = data::blocks(program, &sound).map_err(BuildError::Invalid)?;
    let (mut init, image) = data::initial_globals(program, &alloc);
    init.push_str(&canvas::code(&program.assets));
    blocks.extend(image);
    let prelude = format!(
        "{}{constants}LINE_RAM = {}\nSPAN_RAM = {}\nPACK_RAM = {}\nSNES_STILL_MAP = {}\n\
         entry_point = {}\n",
        cartridge.constants(),
        alloc.lines,
        alloc.spans,
        alloc.pack,
        SNES_STILL_MAP,
        codegen::label(program.entry)
    );
    let needs = link::Needs {
        cartridge,
        lines: program.sets_lines() && !program.assets.lines.is_empty(),
        spans: program.has_spotlight(),
        saves: program.saves(),
        maps: maps::Readers::new(program),
        over: program.draws_over(),
        streams: !program.assets.streams.is_empty(),
        pictures: program.assets.stills().next().is_some(),
        packed: program.assets.packed,
        letter_layer: program.assets.lettering.layer.is_some(),
    };
    let link::Linked { code, rom } = link::link(&prelude, &init, functions, blocks, &needs)?;
    let footprint = Footprint {
        areas: vec![
            rom,
            alloc.ram.clone(),
            footprint::tiles(
                &program.assets,
                Target::Snes,
                32 * canvas::CELL_TILES as u32,
            ),
            footprint::sprite_tiles(&program.assets, 32 * data::SPRITE_TILES as u32),
            sound.memory(),
        ],
    };
    let address = |label: &str| code.symbols.get(label).copied().unwrap_or(0);
    let globals = (0..program.globals.len())
        .map(|i| alloc.address(rivet_mir::GlobalId(i as u16)))
        .collect();
    let functions = (0..program.funcs.len())
        .map(|i| address(&codegen::label(FuncId(i as u16))))
        .collect();
    Ok(Rom {
        bytes: link::image(&code, &program.title, &needs)?,
        rom_used: code.len() as u32,
        footprint,
        listing: code.listing,
        ram_used: if alloc.far_end > 0 {
            0x1_0000 + alloc.far_end
        } else {
            alloc.globals_end
        },
        globals,
        functions,
    })
}
