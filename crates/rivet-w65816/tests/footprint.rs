//! What a build says it takes of the console's memories.

#[path = "common/program.rs"]
mod program;

use program::{array, entry, program, scalar};
use rivet_mir::footprint::{Area, Memory};
use rivet_mir::{Program, Table, Ty};
use rivet_w65816::{Rom, build};

fn part(area: &Area, name: &str) -> u32 {
    let part = area.parts.iter().find(|part| part.name == name);
    part.map_or(0, |part| part.bytes)
}

fn built(program: &Program) -> Rom {
    build(program).expect("it builds")
}

fn area(rom: &Rom, memory: Memory) -> &Area {
    rom.footprint.area(memory).expect("the console has it")
}

#[test]
fn variables_take_whole_words() {
    let plain = built(&program(vec![], vec![], vec![entry(vec![], vec![])]));
    let globals = vec![
        array("a", Ty::U8, 100, vec![0; 100]),
        array("b", Ty::I32, 10, vec![0; 10]),
        array("__c", Ty::U16, 50, vec![0; 50]),
        scalar("d", Ty::I32, 0),
    ];
    let more = built(&program(globals, vec![], vec![entry(vec![], vec![])]));
    let [before, after] = [&plain, &more].map(|rom| area(rom, Memory::WorkRam));
    assert_eq!(part(after, "Arrays and components"), 200 + 40);
    let library = part(after, "Library") - part(before, "Library");
    assert_eq!(library, 100, "names with underscores are the prelude's");
    // The bottom of the memory is reserved whole, stack and locals too.
    assert_eq!(before.used(), 0x4800);
    assert!(after.used() <= after.capacity);
}

#[test]
fn a_variable_in_the_second_bank_counts() {
    let globals = (0..2).map(|i| array(&format!("a{i}"), Ty::U16, 0x5000, vec![0; 0x5000]));
    let rom = built(&program(
        globals.collect(),
        vec![],
        vec![entry(vec![], vec![])],
    ));
    let ram = area(&rom, Memory::WorkRam);
    assert_eq!(ram.used(), 0x4800 + 2 * 0xA000);
}

#[test]
fn the_parts_of_the_rom_are_all_that_is_in_it() {
    let table = |name: &str, len: usize| Table {
        name: name.into(),
        ty: Ty::U16,
        data: vec![1; len],
    };
    let sizes = |tables: Vec<Table>| {
        let rom = built(&program(vec![], tables, vec![entry(vec![], vec![])]));
        let area = area(&rom, Memory::Rom).clone();
        assert_eq!(area.used(), rom.rom_used);
        (part(&area, "Maps, texts and tables"), area.used())
    };
    let (tables, all) = sizes(vec![table("t", 100)]);
    let (more_tables, more) = sizes(vec![table("t", 350)]);
    assert_eq!((more_tables - tables, more - all), (500, 500));
}
