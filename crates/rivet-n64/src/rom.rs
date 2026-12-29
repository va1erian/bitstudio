//! Putting the program and the runtime together.

use rivet_mips::{Item, Linked, MATH, Processor, Section};
use rivet_mir::footprint::{Area, Footprint, Memory, Variables};
use rivet_mir::space::{DEPTH, DEPTHS, MOST_BEHIND};
use rivet_mir::{Program, SAVE_BYTES, Target};
use rivet_record::Quality;

use crate::sound::{self, Sounds};
use crate::stages::{self, Stages};
use crate::{BuildError, Rom, cartridge, flat, microcode, modes, texture};

/// Where the program goes: below are the places where interrupts lead.
const BASE: u32 = 0x8000_0400;
/// The buffers of the picture, which the drawing chip wants at multiples of 64 bytes. They
/// are the last of the 4 MiB, with the stack above.
const SCREENS: [u32; 2] = [0x8038_0000, 0x803A_8000];
/// Where the stack begins, downwards.
const STACK: u32 = 0x8040_0000;
/// The bytes kept free for it.
const STACK_BYTES: u32 = 0x8000;
/// Where everything else ends.
const END: u32 = SCREENS[0];

/// The depth of each pixel.
const DEPTH_AT: u32 = 0x803D_0000;

/// What is played, between that and the stack: `PART_BYTES` of `runtime/sound.s` three times.
const SOUND_AT: u32 = 0x803F_6000;

/// The memory for what the RSP is told in a frame, and for the commands that lie over all.
const ORDERS_BYTES: u32 = 0x2_0000;
const OVER_BYTES: u32 = 0xC000;

const RUNTIME: [&str; 12] = [
    include_str!("../runtime/start.s"),
    include_str!("../runtime/frame.s"),
    include_str!("../runtime/blank.s"),
    include_str!("../runtime/list.s"),
    include_str!("../runtime/orders.s"),
    include_str!("../runtime/mesh.s"),
    include_str!("../runtime/light.s"),
    include_str!("../runtime/mixed.s"),
    include_str!("../runtime/over.s"),
    include_str!("../runtime/paint.s"),
    include_str!("../runtime/pads.s"),
    include_str!("../runtime/log.s"),
];
const SOUND: &str = include_str!("../runtime/sound.s");
/// Only for programs that save.
const SAVES: &str = include_str!("../runtime/saves.s");
/// What others have in place of it.
const NO_SAVES: &str = "start_saves:\n    jr ra\n";
/// Only for programs with stages.
const STAGES: &str = include_str!("../runtime/stages.s");

/// Compiles a program for the Nintendo 64.
///
/// # Errors
///
/// When it was lowered for another machine, is inconsistent, or does not fit.
pub fn build(program: &Program) -> Result<Rom, BuildError> {
    validate(program)?;
    let (microcode, begin) = microcode::items()?;
    let space = &program.assets.space;
    let stages = Stages::new(space);
    // Before the variables, which have to be close to where the two kinds of them meet.
    let mut items = vec![Item::Section(Section::Data)];
    items.extend(microcode);
    items.extend(modes::items());
    items.extend(flat::items());
    items.extend(texture::letters(&space.glyphs));
    items.extend(stages.always());
    let mut rest = vec![Item::Align(8)];
    rest.extend(rivet_mips::generate(program)?);
    rest.push(Item::Section(Section::Text));
    rest.extend(rivet_mips::parse(&runtime(program, begin, &stages))?);
    rest.extend(stages.items(BASE, cartridge::PROGRAM_AT));
    let sounds = sounds(program, &items, &rest)?;
    items.extend(sounds.items());
    items.extend(rest);
    let linked = rivet_mips::link(items, BASE, Processor::Vr4300)?;
    let excess = linked.end.saturating_sub(END);
    if excess > 0 {
        return Err(BuildError::OutOfMemory(excess));
    }
    let behind = stages.file(&linked.symbols)?;
    let saves = program.saves();
    Ok(Rom {
        bytes: cartridge::file(&program.title, &linked, BASE, &behind, saves),
        footprint: footprint(program, &linked, &stages, &sounds),
        listing: linked.listing,
    })
}

/// The sounds, whose recordings get what everything else leaves.
fn sounds(program: &Program, before: &[Item], after: &[Item]) -> Result<Sounds, BuildError> {
    let room = if program.assets.instruments.is_empty() {
        0
    } else {
        let mut items = before.to_vec();
        items.extend(Sounds::none().items());
        items.extend_from_slice(after);
        let linked = rivet_mips::link(items, BASE, Processor::Vr4300)?;
        END.saturating_sub(linked.end)
    };
    Sounds::new(&program.assets, room as usize).map_err(BuildError::Invalid)
}

/// The source of the runtime, with what it has to know of the program.
fn runtime(program: &Program, begin: u32, stages: &Stages<'_>) -> String {
    let space = &program.assets.space;
    let constants = [
        ("STACK", STACK),
        ("SCREEN_1", SCREENS[0]),
        ("SCREEN_2", SCREENS[1]),
        ("DEPTH_AT", DEPTH_AT),
        ("SOUND_AT", SOUND_AT),
        ("SAVE_BYTES", SAVE_BYTES as u32),
        ("LOAD_BYTES", texture::LOAD_BYTES),
        ("BRIGHTNESS_BYTES", texture::BRIGHTNESS_BYTES),
        ("BLANKS", space.blanks.into()),
        ("DEPTHS", (DEPTHS + MOST_BEHIND) as u32),
        ("DEPTH_SHIFT", DEPTH.trailing_zeros()),
        ("ORDERS_BYTES", ORDERS_BYTES),
        ("OVER_BYTES", OVER_BYTES),
        ("FRAME_BYTES", ORDERS_BYTES + OVER_BYTES),
        ("BUFFER_BYTES", microcode::BUFFER_BYTES),
        ("BEGIN", begin),
        ("MOVING", space.moving.len() as u32),
    ];
    let constants = constants.into_iter().chain(flat::constants());
    let constants = constants.chain(sound::constants());
    let lines = constants.map(|(name, value)| format!("{name} = {}\n", value as i32));
    lines.collect::<String>()
        + &RUNTIME.concat()
        + SOUND
        + if program.saves() { SAVES } else { NO_SAVES }
        + if stages.is_empty() {
            stages::NONE
        } else {
            STAGES
        }
        + MATH
}

fn validate(program: &Program) -> Result<(), BuildError> {
    let invalid = |what: String| Err(BuildError::Invalid(what));
    if program.target != Target::Nintendo64 {
        return invalid("the program was not lowered for Nintendo 64".into());
    }
    if let Some(op) = program.foreign_operation() {
        return invalid(format!("a Nintendo 64 has no {op:?}"));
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

/// What is in the memory. All but the stages is there at once.
fn footprint(
    program: &Program,
    linked: &Linked,
    stages: &Stages<'_>,
    sounds: &Sounds,
) -> Footprint {
    let symbols = &linked.symbols;
    let runtime = symbols["start"];
    let tables = symbols.get("t0").copied().unwrap_or(runtime);
    let mut variables = Variables::default();
    for global in &program.globals {
        let bytes = global.ty.bytes() * u32::from(global.len.unwrap_or(1));
        variables.add(global, bytes);
    }
    let known = variables.single + variables.arrays + stages.most() + sounds.used();
    let parts = [
        ("Code", tables - BASE),
        ("Maps, texts and tables", runtime - tables),
        ("Meshes and textures of the largest stage", stages.most()),
        ("Recordings", sounds.used()),
        ("Variables", variables.single),
        ("Arrays and components", variables.arrays),
        ("Library", linked.end - runtime - known),
        ("Pictures on the screen", STACK - STACK_BYTES - SCREENS[0]),
        ("Stack", STACK_BYTES),
    ];
    Footprint {
        areas: vec![Area {
            remarks: sounds.quality.map_or(Vec::new(), Quality::remarks),
            ..Area::new(Memory::WorkRam, STACK - BASE, parts)
        }],
    }
}
