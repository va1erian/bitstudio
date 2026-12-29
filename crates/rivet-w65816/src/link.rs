//! Places code and data into HiROM banks and writes the cartridge header.
//!
//! Banks `$C0`-`$FF` map the ROM linearly and run at full speed with FastROM.
//! The upper half of bank `$C0` is also seen at `$00:8000`, where the vectors
//! point; the runtime lives there.

use std::fmt::Write as _;

use rivet_mir::footprint::{Area, Memory};

use crate::asm::{self, Output};
use crate::cartridge::{Cartridge, Header};
use crate::data::{Block, Kind};
use crate::maps::Readers;
use crate::{BuildError, math};

const ROM_BASE: u32 = 0xC0_0000;
const RUNTIME: u32 = 0xC0_8000;
/// The extended header starts here.
const RUNTIME_END: u32 = 0xC0_FFB0;
/// Where the vectors of a cartridge with an SA-1 point, and its header follows: bank 0 shows the
/// lower half of `$C0` there. `runtime/sa1.s` has the same number.
const SA1_ENTRIES: u32 = 0xC0_7F80;
const BANKS: u32 = 64;
/// Files below 64 KiB are taken for LoROM; this leaves a margin.
const MIN_SIZE: usize = 0x2_0000;

const PARTS: [&str; 18] = [
    include_str!("runtime/vars.s"),
    include_str!("runtime/boot.s"),
    include_str!("runtime/frame.s"),
    include_str!("runtime/pads.s"),
    include_str!("runtime/video.s"),
    include_str!("runtime/unpack.s"),
    include_str!("runtime/cells.s"),
    include_str!("runtime/maps.s"),
    include_str!("runtime/letters.s"),
    include_str!("runtime/layer.s"),
    include_str!("runtime/canvas.s"),
    include_str!("runtime/shapes.s"),
    include_str!("runtime/lines.s"),
    include_str!("runtime/spans.s"),
    include_str!("runtime/picture.s"),
    include_str!("runtime/sprite.s"),
    include_str!("runtime/apu.s"),
    include_str!("runtime/save.s"),
];

/// A function to place.
pub(crate) struct Function {
    /// Its name in the source, for errors.
    pub name: String,
    /// Its assembly, starting with its label.
    pub text: String,
    /// Indices of the functions that call it.
    pub callers: Vec<usize>,
}

/// The parts of the runtime that only some programs need.
pub(crate) struct Needs {
    /// What the program is on.
    pub cartridge: Cartridge,
    /// Lines of the picture with values of their own.
    pub lines: bool,
    /// A part of the picture that is seen while the rest is not.
    pub spans: bool,
    /// Save memory.
    pub saves: bool,
    /// Lines of maps, and how their tables are read.
    pub maps: Option<Readers>,
    /// Sprites in front of the cells that are over the others.
    pub over: bool,
    /// Sprites with rooms for their frames.
    pub streams: bool,
    /// Pictures that fill the screen.
    pub pictures: bool,
    /// Graphics that are packed.
    pub packed: bool,
    /// A layer of their own for letters.
    pub letter_layer: bool,
}

impl Needs {
    /// Whether anything is sent between two lines.
    fn has_hdma(&self) -> bool {
        self.lines || self.spans || self.pictures
    }
}

/// The runtime without its parts between `; if lines` and `; end if`, unless
/// the program has such lines. The same for the rest of [`Needs`], for `; if hdma`,
/// which is what [`Needs::has_hdma`] says, and the other way round for `; if no hdma` and
/// the like. Such parts can be in each other.
fn select(text: &str, needs: &Needs) -> String {
    let mut keep = vec![true];
    let mut out = String::new();
    for line in text.lines() {
        let outside = keep.last() != Some(&false);
        let wanted = match line {
            "; if lines" => needs.lines,
            "; if spans" => needs.spans,
            "; if pictures" => needs.pictures,
            "; if hdma" => needs.has_hdma(),
            "; if no hdma" => !needs.has_hdma(),
            "; if saves" => needs.saves,
            "; if sa1" => needs.cartridge.has_sa1(),
            "; if no sa1" => !needs.cartridge.has_sa1(),
            "; if maps" => needs.maps.is_some(),
            "; if over" => needs.over,
            "; if streams" => needs.streams,
            "; if no streams" => !needs.streams,
            "; if packed" => needs.packed,
            "; if letter layer" => needs.letter_layer,
            "; if no letter layer" => !needs.letter_layer,
            "; end if" => {
                keep.pop();
                continue;
            }
            _ => {
                if outside {
                    out.push_str(line);
                    out.push('\n');
                }
                continue;
            }
        };
        keep.push(outside && wanted);
    }
    match &needs.maps {
        Some(readers) => readers.write_into(&out),
        None => out,
    }
}

fn runtime(prelude: &str, init: &str, needs: &Needs) -> String {
    let mut out = format!("{prelude}\n.org ${RUNTIME:06X}\n");
    for part in PARTS {
        out.push_str(&select(part, needs));
    }
    if needs.streams {
        out.push_str(&select(include_str!("runtime/streams.s"), needs));
    }
    out.push_str(&select(include_str!("runtime/math.s"), needs));
    if needs.cartridge.has_sa1() {
        out.push_str(include_str!("runtime/sa1_math.s"));
        out.push_str(include_str!("runtime/sa1.s"));
    } else {
        out.push_str(include_str!("runtime/product.s"));
        out.push_str(&math::products());
    }
    out.push_str(init);
    if needs.cartridge.has_sa1() {
        out.push_str(include_str!("runtime/sa1_entries.s"));
    }
    out
}

fn measure(text: &str) -> Result<u32, BuildError> {
    Ok(asm::assemble(text, true)?.len() as u32)
}

/// First fit into the free regions of the ROM.
struct Space {
    regions: Vec<(u32, u32)>,
}

impl Space {
    fn new(runtime_size: u32, cartridge: Cartridge) -> Result<Space, BuildError> {
        if RUNTIME + runtime_size > RUNTIME_END {
            return Err(BuildError::TooLarge("the runtime's bank is full".into()));
        }
        let mut regions = vec![
            (
                ROM_BASE,
                if cartridge.has_sa1() {
                    SA1_ENTRIES
                } else {
                    RUNTIME
                },
            ),
            (RUNTIME + runtime_size, RUNTIME_END),
        ];
        regions.extend((1..BANKS).map(|b| {
            let start = ROM_BASE + (b << 16);
            (start, start + 0x1_0000)
        }));
        Ok(Space { regions })
    }

    fn take(&mut self, size: u32) -> Result<u32, BuildError> {
        let region = self
            .regions
            .iter_mut()
            .find(|(from, to)| to - from >= size)
            .ok_or_else(|| BuildError::TooLarge("the program does not fit in the ROM".into()))?;
        let at = region.0;
        region.0 += size;
        Ok(at)
    }
}

/// Uses `JSR`/`RTS` for functions whose callers all share their bank. The code
/// only shrinks, so every placement stays valid.
fn shorten_calls(functions: &mut [Function], at: &[u32]) {
    for f in 0..functions.len() {
        let callers = functions[f].callers.clone();
        if callers.is_empty() || callers.iter().any(|&c| at[c] >> 16 != at[f] >> 16) {
            continue;
        }
        let call = format!("    jsl f{f}\n");
        let short = format!("    jsr.w f{f}\n");
        for c in callers {
            functions[c].text = functions[c].text.replace(&call, &short);
        }
        functions[f].text = functions[f].text.replace("    rtl\n", "    rts\n");
    }
}

/// An assembled ROM.
pub(crate) struct Linked {
    pub code: Output,
    /// What is in it.
    pub rom: Area,
}

/// Assembles the whole ROM: the program, its data and the runtime, with what
/// the program `needs` of it.
pub(crate) fn link(
    prelude: &str,
    init: &str,
    mut functions: Vec<Function>,
    data: Vec<Block>,
    needs: &Needs,
) -> Result<Linked, BuildError> {
    let runtime = runtime(prelude, init, needs);
    let library = measure(&runtime)?;
    let mut space = Space::new(library, needs.cartridge)?;
    let mut at = Vec::with_capacity(functions.len());
    for function in &functions {
        let size = measure(&function.text)?;
        if size > 0x1_0000 {
            return Err(BuildError::TooLarge(format!(
                "function `{}` needs {size} bytes of code; a function must fit in one \
                 bank of 65536 bytes",
                function.name
            )));
        }
        at.push(space.take(size)?);
    }
    let mut places = Vec::with_capacity(data.len());
    let (mut pictures, mut sounds, mut tables) = (0, 0, 0);
    for block in &data {
        let size = measure(&block.text)?;
        places.push(space.take(size)?);
        *match block.kind {
            Kind::Pictures => &mut pictures,
            Kind::Sounds => &mut sounds,
            Kind::Tables => &mut tables,
        } += size;
    }
    shorten_calls(&mut functions, &at);
    let mut source = runtime;
    let texts = functions
        .iter()
        .map(|f| &f.text)
        .chain(data.iter().map(|b| &b.text));
    for (text, address) in texts.zip(at.iter().chain(&places)) {
        let _ = write!(source, "\n.org ${address:06X}\n{text}");
    }
    let code = asm::assemble(&source, false)?;
    // Calls became shorter since the functions were measured.
    let functions = code.len() as u32 - library - pictures - sounds - tables;
    let parts = [
        ("Code", functions),
        ("Pictures", pictures),
        ("Sounds and songs", sounds),
        ("Maps, texts and tables", tables),
        ("Library", library),
    ];
    let rom = Area::new(Memory::Rom, BANKS << 16, parts);
    Ok(Linked { code, rom })
}

/// The ROM image with its header, vectors and checksum.
pub(crate) fn image(code: &Output, title: &str, needs: &Needs) -> Result<Vec<u8>, BuildError> {
    let end = code
        .segments
        .iter()
        .map(|(at, bytes)| (at - ROM_BASE) as usize + bytes.len())
        .max()
        .unwrap_or(0);
    let size = end.next_power_of_two().max(MIN_SIZE);
    let mut rom = vec![0u8; size];
    for (at, bytes) in &code.segments {
        let at = (at - ROM_BASE) as usize;
        rom[at..at + bytes.len()].copy_from_slice(bytes);
    }
    let header = needs.cartridge.header(needs.saves);
    write_header(&mut rom, title, &header);
    let entries = needs.cartridge.entries();
    for (offset, symbol) in [
        (0x24, entries.crash), // COP
        (0x26, entries.crash), // BRK
        (0x28, entries.crash), // ABORT
        (0x2A, entries.blank),
        (0x2E, entries.interrupt),
        (0x34, entries.crash), // the emulation-mode vectors
        (0x38, entries.crash),
        (0x3A, entries.crash),
        (0x3C, entries.reset),
        (0x3E, entries.crash),
    ] {
        let address = *code
            .symbols
            .get(symbol)
            .ok_or_else(|| BuildError::Internal(format!("no `{symbol}`")))?;
        let offset = header.at + offset;
        let address = needs.cartridge.in_bank_0(address);
        rom[offset..offset + 2].copy_from_slice(&address.to_le_bytes());
    }
    checksum(&mut rom, header.at + 0x1C);
    Ok(rom)
}

/// The cartridge header (fullsnes, "SNES Cartridge ROM Header").
fn write_header(rom: &mut [u8], title: &str, header: &Header) {
    let mut name = [b' '; 21];
    let printable = title
        .chars()
        .map(|c| if c.is_ascii_graphic() { c } else { ' ' });
    for (slot, c) in name.iter_mut().zip(printable) {
        *slot = c.to_ascii_uppercase() as u8;
    }
    let size = (rom.len() / 1024).trailing_zeros() as u8;
    let rom = &mut rom[header.at..header.at + 0x20];
    rom[..0x15].copy_from_slice(&name);
    rom[0x15] = header.map_mode;
    rom[0x16] = header.chipset;
    rom[0x17] = size;
    rom[0x18] = header.ram_kib.checked_ilog2().unwrap_or(0) as u8;
    rom[0x19] = 0x01; // North America: NTSC
    rom[0x1A] = 0x00;
    rom[0x1B] = 0x00;
}

/// The sum of all bytes, with the checksum fields from `at` on counted as `FFFF 0000`.
fn checksum(rom: &mut [u8], at: usize) {
    rom[at..at + 4].copy_from_slice(&[0xFF, 0xFF, 0, 0]);
    let sum = rom
        .iter()
        .fold(0u16, |sum, &b| sum.wrapping_add(u16::from(b)));
    rom[at..at + 2].copy_from_slice(&(!sum).to_le_bytes());
    rom[at + 2..at + 4].copy_from_slice(&sum.to_le_bytes());
}
