//! Putting the program, the runtime and the header of the file together.

use std::collections::HashMap;

use rivet_mips::{Item, Linked, MATH, Processor, Section};
use rivet_mir::footprint::{Area, Footprint, Memory, Variables};
use rivet_mir::space::{
    BENDS, CLOSE, DEPTHS, FRAME_WORDS, MOST_BEHIND, MOST_WORDS, PAINT_WORDS, PICTURE_WORDS,
};
use rivet_mir::{Program, Target};
use rivet_record::Quality;

use crate::font::{self, Sheet};
use crate::sound::{self, Sounds};
use crate::stages::{self, Stages};
use crate::vram::{self, Picture};
use crate::{BuildError, Executable, card, disc, mesh, odd};

/// Where the program goes: what is below belongs to the BIOS (psx-spx `memorymap.md`).
const BASE: u32 = 0x8001_0000;
/// Where the stack begins, downwards.
const STACK: u32 = 0x801F_FF00;
/// The bytes kept free for it.
const STACK_BYTES: u32 = 0x8000;
/// Where everything else ends.
const END: u32 = STACK - STACK_BYTES;
/// The size of the header, and what the size of the rest is a multiple of (psx-spx
/// `cdromfileformats.md`, "FILENAME.EXE").
const BLOCK: usize = 0x800;

const RUNTIME: [&str; 9] = [
    include_str!("../runtime/start.s"),
    include_str!("../runtime/blank.s"),
    include_str!("../runtime/sound.s"),
    include_str!("../runtime/list.s"),
    include_str!("../runtime/frame.s"),
    include_str!("../runtime/pads.s"),
    include_str!("../runtime/log.s"),
    MATH,
    include_str!("../runtime/mesh.s"),
];
/// What draws faces that need more than being drawn. Of code that is 4 KiB apart, the
/// processor keeps only one (psx-spx `memorymap.md`, "i-Cache"). So what runs in turns is
/// side by side, in this order.
const ODD: &str = include_str!("../runtime/odd.s");
const BESIDE: &str = include_str!("../runtime/beside.s");
const LAMPS: &str = include_str!("../runtime/lamps.s");
const SMOOTH: &str = include_str!("../runtime/smooth.s");
const NEAR: &str = include_str!("../runtime/near.s");
const CUT: &str = include_str!("../runtime/cut.s");
/// Only for programs that save.
const CARD: &str = include_str!("../runtime/card.s");
/// Only for programs with stages.
const DISC: &str = include_str!("../runtime/cd.s");

/// Compiles a program for the PlayStation.
///
/// # Errors
///
/// When it was lowered for another machine, is inconsistent, or does not fit.
pub fn build(program: &Program) -> Result<Executable, BuildError> {
    validate(program)?;
    let space = &program.assets.space;
    let sheet = Sheet::new(&space.glyphs);
    let pictures = space.textures.iter().map(Picture::from);
    let pictures: Vec<Picture<'_>> = [sheet.picture()].into_iter().chain(pictures).collect();
    let stages = Stages::new(space, &pictures)?;
    let mut items = rivet_mips::generate(program)?;
    items.push(Item::Section(Section::Text));
    items.extend(rivet_mips::parse(&runtime(program, &stages))?);
    items.push(Item::Section(Section::Text));
    if program.saves() {
        items.extend(card::items(&program.title, &space.glyphs));
    }
    items.extend(stages.items());
    items.push(Item::Section(Section::Start));
    items.extend(stages.video.uploads());
    items.push(Item::Section(Section::Text));
    let sounds = sounds(program, &items)?;
    items.extend(sounds.tables());
    items.extend(sounds.uploads());
    let linked = rivet_mips::link(items, BASE, Processor::R3000)?;
    let excess = linked.end.saturating_sub(END);
    if excess > 0 {
        return Err(BuildError::OutOfMemory(excess));
    }
    let mut bytes = file(&linked);
    if !stages.is_empty() {
        bytes = disc::image(&program.title, &bytes, &stages.file(&linked.symbols)?);
    }
    Ok(Executable {
        bytes,
        is_disc: !stages.is_empty(),
        footprint: footprint(program, &linked, &stages, &sounds),
        listing: linked.listing,
    })
}

/// The sounds, whose recordings get what the `items` of the program leave: they wait in it
/// until the chip has them, where its variables will be.
fn sounds(program: &Program, items: &[Item]) -> Result<Sounds, BuildError> {
    let assets = &program.assets;
    let room = if assets.instruments.is_empty() {
        0
    } else {
        let mut items = items.to_vec();
        items.extend(Sounds::none().tables());
        items.extend(Sounds::none().uploads());
        let linked = rivet_mips::link(items, BASE, Processor::R3000)?;
        let taken = linked.symbols["recordings"] + sound::table_bytes(assets);
        END.saturating_sub(taken)
    };
    Sounds::new(assets, room as usize).map_err(BuildError::Invalid)
}

/// The source of the runtime, with what it has to know of the program.
fn runtime(program: &Program, stages: &Stages<'_>) -> String {
    let space = &program.assets.space;
    let constants = [
        ("STACK", STACK),
        ("DEPTHS", (DEPTHS + MOST_BEHIND) as u32),
        ("FRAME_WORDS", FRAME_WORDS as u32),
        ("MOST_WORDS", MOST_WORDS as u32),
        ("PICTURE_WORDS", PICTURE_WORDS as u32),
        ("PAINT_WORDS", PAINT_WORDS as u32),
        ("DRAWING", vram::DRAWING),
        ("BLANKS", space.blanks.into()),
        ("SEEN_BYTES", mesh::slow_bytes(&space.meshes)),
        ("LIT_BYTES", mesh::most_bytes(&space.meshes)),
        ("FAST", mesh::FAST),
        ("POINT_BYTES", mesh::POINT_BYTES),
        ("CORNER_BYTES", mesh::CORNER_BYTES),
        ("CLOSE_DEPTH", CLOSE as u32),
        ("BENDS_SHIFT", BENDS.trailing_zeros()),
        ("RECORDINGS", sound::OWN / 8),
    ];
    let constants = constants.map(|(name, value)| format!("{name} = {value}\n"));
    let faces = mesh::kinds(&space.meshes).into_iter();
    let faces: Vec<_> = faces
        .map(|kind| [kind.source(), kind.lit_source()])
        .collect();
    let [plain, lit] = [0, 1].map(|n| faces.iter().map(|two| two[n].as_str()).collect::<String>());
    constants.concat()
        + &font::constants(stages.video.places[0].unwrap_or_default())
        + &RUNTIME.concat()
        + &plain
        + ODD
        + BESIDE
        + &odd::source()
        + NEAR
        + CUT
        + LAMPS
        + SMOOTH
        + &lit
        + if program.saves() { CARD } else { "" }
        + if stages.is_empty() {
            stages::NONE
        } else {
            DISC
        }
}

fn validate(program: &Program) -> Result<(), BuildError> {
    let invalid = |what: String| Err(BuildError::Invalid(what));
    if program.target != Target::Ps1 {
        return invalid("the program was not lowered for PlayStation".into());
    }
    if let Some(op) = program.foreign_operation() {
        return invalid(format!("a PlayStation has no {op:?}"));
    }
    let entry = program.funcs.get(program.entry.index());
    if entry.is_none_or(|f| f.params != 0) {
        return invalid("no entry function without parameters".into());
    }
    if !program.assets.space.is_valid() {
        return invalid("the textures or meshes are malformed".into());
    }
    Ok(())
}

/// The header and the program, filled up to whole blocks. The header's room for a text
/// with the name of a company stays empty: nothing checks it.
fn file(linked: &Linked) -> Vec<u8> {
    let size = linked.bytes.len().next_multiple_of(BLOCK);
    let mut file = vec![0; BLOCK];
    file[..8].copy_from_slice(b"PS-X EXE");
    let start = linked.symbols["start"];
    for (at, value) in [
        (0x10, start),
        (0x18, BASE),
        (0x1C, size as u32),
        (0x30, STACK),
    ] {
        file[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    file.extend(&linked.bytes);
    file.resize(BLOCK + size, 0);
    file
}

/// What is in the memory. All but the stages is there at once: there is no cartridge.
fn footprint(
    program: &Program,
    linked: &Linked,
    stages: &Stages<'_>,
    sounds: &Sounds,
) -> Footprint {
    let symbols: &HashMap<String, u32> = &linked.symbols;
    let runtime = symbols["start"];
    let tables = symbols.get("t0").copied().unwrap_or(runtime);
    let (meshes, meshes_end) = (symbols["shapes"], symbols["instruments"]);
    let frames = symbols["lists_end"] - symbols["lists"];
    let mut variables = Variables::default();
    for global in &program.globals {
        let bytes = global.ty.bytes() * u32::from(global.len.unwrap_or(1));
        variables.add(global, bytes);
    }
    // What goes to the chips at the start lies where the variables come, or beyond them.
    let beyond = linked.end - symbols["__end"];
    // Those of the library, the runtime, and what is lost between them.
    let known = variables.single + variables.arrays + frames + stages.bytes();
    let rest = symbols["__end"] - meshes_end - known;
    let parts = [
        ("Code", tables - BASE),
        ("Maps, texts and tables", runtime - tables),
        ("Pictures and recordings", beyond),
        ("Meshes", meshes_end - meshes),
        ("Meshes of the largest stage", stages.bytes()),
        ("Faces of two frames", frames),
        ("Variables", variables.single),
        ("Arrays and components", variables.arrays),
        ("Library", meshes - runtime + rest),
        ("Stack", STACK_BYTES),
    ];
    Footprint {
        areas: vec![
            Area::new(Memory::WorkRam, STACK - BASE, parts),
            Area::new(
                Memory::Textures,
                vram::CAPACITY,
                [("Letters and textures", stages.most_video())],
            ),
            Area {
                remarks: sounds.quality.map_or(Vec::new(), Quality::remarks),
                ..Area::new(
                    Memory::SoundRam,
                    sound::CAPACITY - sound::OWN,
                    [("Recordings", sounds.used())],
                )
            },
        ],
    }
}
