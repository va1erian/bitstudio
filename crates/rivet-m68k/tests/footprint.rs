//! What a build says it takes of the console's memories.

use rivet_m68k::{Rom, build};
use rivet_mir::assets::Assets;
use rivet_mir::footprint::{Area, Memory};
use rivet_mir::{Func, FuncId, Global, Program, Stmt, Table, Target, Ty};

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
