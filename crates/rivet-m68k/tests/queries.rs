//! Queries that change the entities they visit, compiled and run on the 68000
//! core: every global must end up as in the reference interpreter.

mod common;

use common::Machine;
use rivet_compiler::{Files, Options, Source, compile};
use rivet_mir::interp::{Hal, Interp};
use rivet_mir::{HalOp, Program, Target};

const FRAMES: u32 = 40;
/// With so many the fields do not fit in the upper half of RAM.
const MANY: u16 = rivet_compiler::MAX_ENTITIES;

const SOURCE: &str = r#"
struct Vel { x: fix = 0.75, y: fix = -0.5 }
struct Life { left: u8 = 9, hurt: u8 = 0 }
struct Mark { by: Entity, seen: u16 = 0 }
struct Frozen;
struct Big {
    a: fix = 1.0, b: fix = 2.0, c: fix = 3.0, d: fix = 4.0, e: fix = 5.0,
    f: fix = 6.0, g: fix = 7.0, h: fix = 8.0, i: fix = 9.0, j: fix = 10.0,
}

let mut pairs: u16 = 0;
let mut total: i32 = 0;
let mut last: Entity = none;

fn died(who: Entity);

on start {
    for i in 0..20 {
        let e = spawn(Pos { x: i as fix, y: 3.0 }, Vel, Life { left: (i & 7) as u8 + 2 });
        if i & 3 == 1 { e.add(Frozen); }
        if i & 3 == 2 { e.add(Big { a: i as fix }); }
    }
}

// Calls a function with a query of its own.
system count {
    for (e: Entity, at: Pos, life: mut Life, !Frozen) {
        life.hurt += near(e);
        total += at.x as i32;
    }
}

fn near(who: Entity) -> u8 {
    let mut found = 0 as u8;
    for (other: Entity, at: Pos, Life) {
        if other == who { continue; }
        if at.x > who[Pos].x + 4.0 { break; }
        found += 1;
    }
    found
}

system move_all {
    for (e: Entity, at: mut Pos, vel: mut Vel, life: mut Life) {
        at.x += vel.x;
        at.y += vel.y * 1.5;
        if at.y < -8.0 { vel.y = -vel.y; continue; }
        life.left -= 1;
        if life.left == 0 {
            died(e);
            e.despawn();
        }
    }
}

system grow {
    for (at: mut Pos, big: mut Big) {
        big.a += big.j;
        big.j += at.y;
        at.x += big.i * 0.5;
        big.e -= big.f;
    }
}

system thaw {
    for (e: Entity, Frozen, at: Pos) {
        if at.x > 6.0 {
            e.remove(Frozen);
            e.add(Mark { by: last });
        }
    }
}

// A query in a query, which uses the entities of both.
system meet {
    for (a: Entity, at: Pos, mark: mut Mark) {
        for (b: Entity, to: mut Pos, life: Life, !Mark) {
            if a == b { continue; }
            if at.x < to.x { mark.seen += life.hurt as u16; to.y += at.y; }
            pairs += 1;
        }
        mark.seen += 1;
    }
}

// Both queries want a pointer for each size of element, more than there are.
system compare {
    for (at: mut Pos, life: mut Life) {
        for (to: Pos, other: mut Life, !Frozen) {
            if to.x > to.y { other.hurt += 1; other.left += 1; other.left -= 1; }
        }
        at.y += at.x;
        at.y -= at.x;
        life.hurt += life.left;
    }
}

on died(who) {
    last = who;
    spawn(Pos { x: who[Pos].x * 0.5, y: 1.0 }, Vel { x: 0.25 }, Life { left: 11 });
}
"#;

struct NoFiles;

impl Files for NoFiles {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        Err(format!("there is no {path}"))
    }
}

/// Ends the program after some frames.
#[derive(Default)]
struct Clock(u32);

impl Hal for Clock {
    fn call(&mut self, op: HalOp, _args: &[i32]) -> Option<i32> {
        if op == HalOp::EndFrame {
            self.0 += 1;
            return (self.0 < FRAMES).then_some(1);
        }
        Some(0)
    }
}

fn program(entities: u16) -> Program {
    let sources = [Source {
        name: "game.rv".into(),
        text: SOURCE.into(),
    }];
    let options = Options {
        target: Target::MegaDrive,
        title: "Queries".into(),
        entities,
        font: Default::default(),
        canvas: None,
        rate: Default::default(),
        pack_pictures: false,
    };
    compile(&sources, &NoFiles, &options).unwrap_or_else(|p| panic!("{p:#?}"))
}

fn check(entities: u16) {
    let program = program(entities);
    let mut interp = Interp::new(&program, Clock::default());
    assert_eq!(interp.call(program.entry, &[]), None);

    let rom = rivet_m68k::build(&program).unwrap_or_else(|e| panic!("{e}"));
    let mut machine = Machine::new(&rom);
    machine.bus.io = true;
    machine.call("sound_init");
    machine.call("game_init");
    let end_frame = rom.symbols["hal_end_frame"];
    let mut frames = 0;
    machine.run("game_entry", |pc, _| {
        frames += u32::from(pc == end_frame);
        frames < FRAMES
    });
    for (i, values) in interp.globals.iter().enumerate() {
        let name = &program.globals[i].name;
        assert_eq!(&machine.global(&program, i), values, "{entities}: {name}");
    }
}

#[test]
fn queries_leave_the_entities_as_the_interpreter_does() {
    check(32);
}

/// Some arrays are then too far apart for one pointer.
#[test]
fn queries_work_when_arrays_are_in_both_halves_of_ram() {
    let program = program(MANY);
    let rom = rivet_m68k::build(&program).unwrap_or_else(|e| panic!("{e}"));
    let low = |name: &str| {
        let index = program.globals.iter().position(|g| g.name == name);
        rom.symbols[&format!("g{}", index.expect("a field"))] & 0x8000 == 0
    };
    assert_ne!(low("Pos.x"), low("Big.j"));
    check(MANY);
}

#[test]
fn a_query_goes_through_its_arrays_with_pointers() {
    let rom = rivet_m68k::build(&program(32)).unwrap_or_else(|e| panic!("{e}"));
    let code = rom.listing.split("; move_all").nth(1).expect("the system");
    let code = code.split("rts").next().expect("its code");
    assert!(code.contains(")+,d0"), "no advancing test:\n{code}");
    // Only the test of a group, which is for eight entities.
    assert_eq!(code.matches(",d0.w)").count(), 1, "{code}");
}

/// For each slot, that is: the tests of the groups are too few to take a register.
#[test]
fn nested_queries_both_advance_with_their_tests() {
    let rom = rivet_m68k::build(&program(32)).unwrap_or_else(|e| panic!("{e}"));
    let code = rom.listing.split("; compare").nth(1).expect("the system");
    let code = code.split("rts").next().expect("its code");
    assert_eq!(code.matches(")+,d0").count(), 2, "{code}");
}
