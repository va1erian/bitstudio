//! Putting the header, runtime and compiled program together.

use std::collections::HashMap;

use rivet_mir::footprint::{self, Area, Footprint, Memory};
use rivet_mir::instruments::Timbre;
use rivet_mir::{Program, Table, Target, Ty};

use crate::codegen::data::MAX_TILES;
use crate::samples::{self, Driver};
use crate::{BuildError, Rom, asm, codegen, line_ends, streams, tables};

/// The largest cartridge without a mapper.
const MAX_ROM: usize = 0x40_0000;
/// The largest one that saves: its save memory begins behind this (runtime/save.s).
const MAX_SAVING_ROM: usize = 0x20_0000;
/// The smallest image produced.
const MIN_ROM: usize = 0x2_0000;
const HEADER_CHECKSUM: usize = 0x18E;
const HEADER_END: usize = 0x1A4;

const RUNTIME: [&str; 14] = [
    include_str!("../runtime/boot.s"),
    include_str!("../runtime/frame.s"),
    include_str!("../runtime/video.s"),
    include_str!("../runtime/unpack.s"),
    include_str!("../runtime/letters.s"),
    include_str!("../runtime/canvas.s"),
    include_str!("../runtime/shapes.s"),
    include_str!("../runtime/lines.s"),
    include_str!("../runtime/maps.s"),
    include_str!("../runtime/sprites.s"),
    include_str!("../runtime/pad.s"),
    include_str!("../runtime/math.s"),
    include_str!("../runtime/sound.s"),
    include_str!("../runtime/save.s"),
];

/// A fixed-width header field of printable ASCII.
fn field(text: &str, width: usize) -> String {
    let printable = |c: char| {
        if c == ' ' || (c.is_ascii_graphic() && c != '"') {
            c
        } else {
            ' '
        }
    };
    let text: String = text.chars().map(printable).take(width).collect();
    format!("    dc.b \"{text:width$}\"\n")
}

/// The header's word on save memory, at `$1B0`: that there is some with a battery on
/// the odd bytes, and its first and last address (jgenesis
/// genesis-components/src/cartridge/external.rs, `Ram::from_rom_header`).
const SAVE_FIELD: &str = "    dc.b \"RA\", $F8, $20\n    dc.l SAVE_RAM, SAVE_RAM+2*SAVE_LAST\n";
const NO_SAVE_FIELD: &str = "    dc.b \"            \"\n";

/// The header from `$100`; the checksum and ROM end are filled in later.
fn header(title: &str, saves: bool) -> String {
    let title = title.to_ascii_uppercase();
    let mut out = String::new();
    out.push_str(&field("SEGA MEGA DRIVE", 16));
    out.push_str(&field("(C)RIVT 2026.DEC", 16));
    out.push_str(&field(&title, 48));
    out.push_str(&field(&title, 48));
    out.push_str(&field("GM 00000000-00", 14));
    out.push_str("    dc.w 0\n");
    out.push_str(&field("J", 16));
    out.push_str("    dc.l 0, 0, $00FF0000, $00FFFFFF\n");
    out.push_str(if saves { SAVE_FIELD } else { NO_SAVE_FIELD });
    out.push_str(&field("", 12));
    out.push_str(&field("", 40));
    out.push_str(&field("JUE", 16));
    out
}

/// What the runtime does differently in a program with `HalOp::Lines`: where
/// the horizontal interrupt goes, and the line of the blank at which rows stop
/// going up. With an interrupt they must be done before the last line ends.
fn line_constants(lines: bool) -> &'static str {
    if lines {
        "line_interrupt equ next_line\nROWS_END equ $FE\n"
    } else {
        "line_interrupt equ hblank\nROWS_END equ $100\n"
    }
}

/// What a program has that parts of the runtime are only for.
struct Has {
    lines: bool,
    /// [`Program::at_blank`].
    blanks: bool,
    /// [`Program::saves`].
    saves: bool,
    samples: bool,
    /// [`Program::draws_maps`].
    maps: bool,
    /// [`Program::draws_over`].
    over: bool,
    /// Whether some sprites have rooms for their frames.
    streams: bool,
    /// Whether some pictures fill the screen.
    pictures: bool,
    /// Whether the graphics are packed.
    packed: bool,
}

/// The runtime without its parts between `; if lines` and `; end if`, unless
/// the program has such lines, and the same for the rest of [`Has`]: others pay
/// nothing for them. One may be within another.
fn select(text: &str, has: &Has) -> String {
    let mut within = Vec::new();
    let mut out = String::new();
    for line in text.lines() {
        let wanted = match line {
            "; if lines" => has.lines,
            "; if blanks" => has.blanks,
            "; if samples" => has.samples,
            "; if no samples" => !has.samples,
            "; if saves" => has.saves,
            "; if maps" => has.maps,
            "; if over" => has.over,
            "; if streams" => has.streams,
            "; if no streams" => !has.streams,
            "; if pictures" => has.pictures,
            "; if packed" => has.packed,
            "; if not packed" => !has.packed,
            "; end if" => {
                within.pop();
                continue;
            }
            _ => {
                if within.iter().all(|&wanted| wanted) {
                    out.push_str(line);
                    out.push('\n');
                }
                continue;
            }
        };
        within.push(wanted);
    }
    out
}

fn source(program: &Program, generated: &str, driver: Option<&Driver>) -> String {
    let has = Has {
        lines: !program.assets.lines.is_empty(),
        blanks: program.at_blank.is_some(),
        saves: program.saves(),
        samples: driver.is_some(),
        maps: program.draws_maps(),
        over: program.draws_over(),
        streams: !program.assets.streams.is_empty(),
        pictures: program.assets.stills().next().is_some(),
        packed: program.assets.packed,
    };
    let mut out = String::from(line_constants(has.lines));
    if has.lines {
        out.push_str(line_ends::constants(has.samples));
    }
    out.push_str(include_str!("../runtime/defs.s"));
    out.push_str(include_str!("../runtime/header.s"));
    out.push_str(&header(&program.title, program.saves()));
    for part in RUNTIME {
        out.push_str(&select(part, &has));
    }
    out.push_str(&select(include_str!("../runtime/voice.s"), &has));
    if has.streams {
        out.push_str(&select(include_str!("../runtime/streams.s"), &has));
    }
    if has.pictures {
        out.push_str(&select(include_str!("../runtime/picture.s"), &has));
    }
    if let Some(driver) = driver {
        out.push_str(&driver.constants());
        out.push_str(include_str!("../runtime/sample.s"));
        out.push_str(&tables::steps());
    }
    out.push_str(&tables::source(&program.assets.instruments));
    out.push_str(generated);
    if has.lines {
        line_ends::keep_free(&out)
    } else {
        out
    }
}

/// Puts the program of the Z80 and the samples behind the rest of the ROM, and tells
/// the runtime where they are.
fn append_samples(
    bytes: &mut Vec<u8>,
    program: &Program,
    driver: &Driver,
    symbols: &HashMap<String, u32>,
) {
    let at = |label: &str| symbols[label] as usize;
    let start = (bytes.len() as u32).to_be_bytes();
    bytes[at("z80_memory")..][..4].copy_from_slice(&start);
    bytes.extend(&driver.memory);
    let assets = &program.assets;
    for place in samples::place(bytes, driver, &assets.instruments, &assets.ranges) {
        let record = at("instrument_data") + place.number * tables::RECORD;
        bytes[record..record + tables::RECORD].copy_from_slice(&place.record);
    }
}

/// The most that a program may take of its cartridge.
fn rom_limit(saves: bool) -> usize {
    if saves { MAX_SAVING_ROM } else { MAX_ROM }
}

/// Pads to a power of two and writes the ROM end address and checksum.
fn finish(mut bytes: Vec<u8>, saves: bool) -> Result<Vec<u8>, BuildError> {
    let size = bytes.len().max(MIN_ROM).next_power_of_two();
    if size > rom_limit(saves) {
        let refusal = if saves {
            BuildError::NoRoomToSave
        } else {
            BuildError::RomTooLarge
        };
        return Err(refusal(bytes.len()));
    }
    bytes.resize(size, 0);
    let end = (size - 1) as u32;
    bytes[HEADER_END..HEADER_END + 4].copy_from_slice(&end.to_be_bytes());
    // The sum of every word after the header.
    let checksum = bytes[0x200..]
        .as_chunks::<2>()
        .0
        .iter()
        .fold(0u16, |sum, w| sum.wrapping_add(u16::from_be_bytes(*w)));
    bytes[HEADER_CHECKSUM..HEADER_CHECKSUM + 2].copy_from_slice(&checksum.to_be_bytes());
    Ok(bytes)
}

/// What is in the ROM, of which `size` bytes are in use and then `samples`. The labels
/// are those between its parts.
fn rom_area(program: &Program, symbols: &HashMap<String, u32>, size: u32, samples: u32) -> Area {
    let at = |label: &str| symbols.get(label).copied().unwrap_or(size);
    let (code, data, pictures) = (at("game_init"), at("game_data"), at("tile_data"));
    let bytes = |table: &Table| table.ty.bytes() * table.data.len() as u32;
    let [sounds, _] = footprint::tables(program, bytes);
    let parts = [
        ("Code", data - code),
        ("Pictures", size - pictures),
        ("Samples", samples),
        ("Sounds and songs", sounds),
        ("Maps, texts and tables", pictures - data - sounds),
        ("Library", code),
    ];
    Area::new(Memory::Rom, rom_limit(program.saves()) as u32, parts)
}

pub(crate) fn build(program: &Program) -> Result<Rom, BuildError> {
    if program.target != Target::MegaDrive {
        return Err(BuildError::Invalid(
            "the program was not lowered for Mega Drive".into(),
        ));
    }
    if let Some(op) = program.foreign_operation() {
        return Err(BuildError::Invalid(format!("a Mega Drive has no {op:?}")));
    }
    let entry = program.funcs.get(program.entry.index());
    if entry.is_none_or(|f| f.params != 0) {
        return Err(BuildError::Invalid(
            "no entry function without parameters".into(),
        ));
    }
    let at_blank = program.at_blank.map(|id| program.funcs.get(id.index()));
    if at_blank.is_some_and(|f| f.is_none_or(|f| f.params != 1 || f.locals[0] != Ty::U16)) {
        return Err(BuildError::Invalid(
            "no function that takes the number of blanks".into(),
        ));
    }
    let generated = codegen::generate(program)?;
    let sampled = |timbre: &Timbre| matches!(timbre, Timbre::Sample(_));
    let has_samples = program.assets.instruments.iter().any(sampled);
    let driver = has_samples.then(samples::driver).transpose();
    let driver = driver.map_err(BuildError::Invalid)?;
    let text = source(program, &generated.text, driver.as_ref());
    let assembly = asm::assemble(&text).map_err(BuildError::Asm)?;
    let symbols: HashMap<String, u32> = assembly
        .symbols
        .into_iter()
        .map(|(name, value)| (name, value as u32))
        .collect();
    let mut bytes = assembly.bytes;
    streams::append(&mut bytes, &program.assets, &symbols);
    let size = bytes.len();
    if let Some(driver) = &driver {
        append_samples(&mut bytes, program, driver, &symbols);
    }
    let footprint = Footprint {
        areas: vec![
            rom_area(program, &symbols, size as u32, (bytes.len() - size) as u32),
            generated.ram.clone(),
            footprint::tiles(&program.assets, Target::MegaDrive, MAX_TILES as u32 * 32),
        ],
    };
    Ok(Rom {
        bytes: finish(bytes, program.saves())?,
        listing: assembly.listing,
        ram_used: generated.ram.used(),
        footprint,
        symbols,
    })
}
