//! What a build says it takes of the console's memories.

use rivet_m68k::{BuildError, Rom, build};
use rivet_mir::assets::Assets;
use rivet_mir::footprint::{Area, Memory};
use rivet_mir::{Expr, Func, FuncId, Global, HalOp, Program, Stmt, Table, Target, Ty};

fn program(globals: Vec<Global>, tables: Vec<Table>) -> Program {
    let forever = Stmt::Loop {
        cond: None,
        body: vec![],
        step: vec![],
    };
    Program {
        target: Target::MegaDrive,
        title: "TEST".into(),
        files: vec![],
        globals,
        tables,
        entry: FuncId(0),
        at_blank: None,
        funcs: vec![Func {
            name: "main".into(),
            params: 0,
            locals: vec![],
            ret: None,
            body: vec![forever],
        }],
        assets: Assets::default(),
    }
}

fn global(name: &str, ty: Ty, len: Option<u16>) -> Global {
    Global {
        name: name.into(),
        ty,
        len,
        init: vec![0; usize::from(len.unwrap_or(1))],
    }
}

fn table(name: &str, ty: Ty, len: usize) -> Table {
    Table {
        name: name.into(),
        ty,
        data: vec![1; len],
    }
}

fn built(globals: Vec<Global>, tables: Vec<Table>) -> Rom {
    build(&program(globals, tables)).expect("it builds")
}

fn area(rom: &Rom, memory: Memory) -> &Area {
    rom.footprint.area(memory).expect("the console has it")
}

fn part(area: &Area, name: &str) -> u32 {
    let part = area.parts.iter().find(|part| part.name == name);
    part.map_or(0, |part| part.bytes)
}

#[test]
fn variables_count_with_what_they_take() {
    let plain = built(vec![], vec![]);
    let globals = vec![
        global("a", Ty::U8, Some(101)),
        global("b", Ty::I32, Some(10)),
        global("__c", Ty::U16, Some(50)),
        global("d", Ty::U8, None),
    ];
    let more = built(globals, vec![]);
    let [before, after] = [&plain, &more].map(|rom| area(rom, Memory::WorkRam));
    // Bytes stay bytes in an array, which ends at an even address.
    assert_eq!(part(after, "Arrays and components"), 102 + 40);
    assert_eq!(part(after, "Variables"), 2);
    assert_eq!(part(after, "Library") - part(before, "Library"), 100);
    assert_eq!(after.used() - before.used(), 102 + 40 + 100 + 2);
}

/// A program that writes a byte of its save memory, or one that does not.
fn saving(mut program: Program, saves: bool) -> Program {
    if saves {
        let write = Stmt::Hal(
            None,
            HalOp::WriteSave,
            vec![Expr::Const(0, Ty::U16), Expr::Const(1, Ty::U8)],
        );
        program.funcs[0].body.insert(0, write);
    }
    program
}

#[test]
fn the_rom_of_a_game_that_saves_is_shown_as_two_megabytes() {
    for (saves, capacity) in [(false, 0x40_0000), (true, 0x20_0000)] {
        let rom = build(&saving(program(vec![], vec![]), saves)).expect("it builds");
        assert_eq!(area(&rom, Memory::Rom).capacity, capacity, "saves: {saves}");
    }
}

/// Save memory begins where the third megabyte of a ROM would be.
#[test]
fn a_game_that_saves_has_room_for_two_megabytes() {
    let sized = |bytes: usize, saves: bool| {
        // A table has at most 65535 entries.
        let parts = (0..bytes / 0x8000).map(|i| table(&format!("t{i}"), Ty::U8, 0x8000));
        build(&saving(program(vec![], parts.collect()), saves))
    };
    assert!(sized(0x1F_0000, true).is_ok());
    assert!(sized(0x20_0000, false).is_ok());
    // Also beyond the whole cartridge, where the limit named must still be its own.
    for bytes in [0x20_0000, 0x40_0000] {
        let refused = sized(bytes, true);
        assert!(
            matches!(refused, Err(BuildError::NoRoomToSave(_))),
            "{bytes}"
        );
    }
    let refused = sized(0x40_0000, false);
    assert!(matches!(refused, Err(BuildError::RomTooLarge(_))));
}

#[test]
fn the_parts_of_the_rom_are_all_that_is_in_it() {
    let sizes = |notes: usize, others: usize| {
        let tables = vec![table("__NOTES", Ty::U16, notes), table("t", Ty::U8, others)];
        let rom = built(vec![], tables);
        let area = area(&rom, Memory::Rom).clone();
        // Everything behind it is padding.
        let rest = &rom.bytes[area.used() as usize..];
        assert!(rest.iter().all(|byte| *byte == rest[0]));
        let parts = ["Sounds and songs", "Maps, texts and tables"];
        parts.map(|name| part(&area, name))
    };
    let [notes, others] = sizes(100, 100);
    let [more_notes, more_others] = sizes(400, 300);
    assert_eq!([more_notes - notes, more_others - others], [600, 200]);
}
