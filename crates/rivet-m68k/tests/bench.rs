//! Cycle counts of what games do most, printed with
//! `cargo test -p rivet-m68k --test bench -- --nocapture`.
//!
//! Counted on the 68000 core: DMA time and waiting for the blank are not
//! included. A 60 Hz frame is 127 800 cycles.

mod common;

use common::Machine;
use rivet_compiler::{Files, Font, Options, Source, compile};
use rivet_m68k::Rom;
use rivet_mir::{Program, Target};

const SOURCE: &str = r#"
let DOT = image("dot.png", 8, 8);

struct Vel { x: fix = 0.5 }
struct Missing { left: u8 = 0 }

let mut a: fix = 1.25;
let mut b: fix = 1.5;
let mut acc: fix = 0.0;
let mut hits: i32 = 0;
let mut n: u16 = 0;

on start {
    for i in 0..128 {
        spawn(Pos { x: (i as fix) * 2.0, y: 40.0 }, Sprite { image: DOT }, Vel);
    }
}

fn b_empty() { for i in 0..100 { } }
fn b_add() { for i in 0..100 { acc += a; } }
fn b_compare() { for i in 0..100 { if acc < a { hits += 1; } } }
fn b_mul() { for i in 0..100 { acc = a * b; } }
fn b_mul_half() { for i in 0..100 { acc = a * 0.5; } }
fn b_mul_const() { for i in 0..100 { acc = a * 1.5; } }
fn b_mul_int() { for i in 0..100 { acc = a * (i as fix); } }
fn b_random() { for i in 0..100 { n = random(320); } }
fn b_write() { for i in 0..100 { front.write_letter(i * 7 & 255, 5, 97); } }
fn b_set_cell() { for i in 0..100 { back.put(i, 3, blank); } }

system move_all {
    for (pos: mut Pos, vel: Vel) {
        pos.x += vel.x;
    }
}

system both_axes {
    for (pos: mut Pos, vel: Vel) {
        pos.x += vel.x;
        pos.y += vel.x;
        if pos.x > 300.0 { pos.x = 0.0; }
    }
}

system animate {
    for (sprite: mut Sprite) {
        sprite.frame += 1;
        if sprite.frame == 4 { sprite.frame = 0; }
    }
}

system none_match {
    for (missing: mut Missing, pos: mut Pos) {
        missing.left += 1;
        pos.x += 1.0;
    }
}

system call_benches {
    b_empty();
    b_add();
    b_compare();
    b_mul();
    b_mul_half();
    b_mul_const();
    b_mul_int();
    b_random();
    b_set_cell();
    b_write();
}
"#;

struct Dot;

impl Files for Dot {
    fn read(&self, _path: &str) -> Result<Vec<u8>, String> {
        rivet_machine::encode_png(8, 8, &[255; 256]).map_err(|e| e.to_string())
    }
}

fn build(source: &str, letters: Option<u32>) -> (Program, Rom) {
    let sources = [Source {
        name: "bench.rv".into(),
        text: source.into(),
    }];
    let options = Options {
        target: Target::MegaDrive,
        title: "Bench".into(),
        entities: 128,
        font: Font {
            file: None,
            letters,
        },
        canvas: None,
        rate: Default::default(),
        pack_pictures: false,
    };
    let program = compile(&sources, &Dot, &options).unwrap_or_else(|p| panic!("{p:#?}"));
    let rom = rivet_m68k::build(&program).unwrap_or_else(|e| panic!("{e}"));
    (program, rom)
}

#[test]
fn cycles_of_common_operations() {
    let (program, rom) = build(SOURCE, Some(100));
    let label = |name: &str| {
        let index = program.funcs.iter().position(|f| f.name == name);
        format!(
            "fn{}",
            index.unwrap_or_else(|| panic!("no function {name}"))
        )
    };
    let mut machine = Machine::new(&rom);
    machine.bus.io = true;
    machine.call("sound_init");
    machine.call("game_init");
    // Run `start` and up to the first frame's end.
    machine.call_until("game_entry", Some("hal_end_frame"));

    let empty = machine.call(&label("b_empty"));
    println!("loop of 100, per iteration: {}", empty / 100);
    for (what, name) in [
        ("fix add", "b_add"),
        ("fix compare and branch", "b_compare"),
        ("fix * fix", "b_mul"),
        ("fix * 0.5", "b_mul_half"),
        ("fix * 1.5", "b_mul_const"),
        ("fix * integer", "b_mul_int"),
        ("random(320)", "b_random"),
        ("back.put (unchanged cell)", "b_set_cell"),
        ("front.write_letter", "b_write"),
    ] {
        let cycles = machine.call(&label(name)).saturating_sub(empty);
        println!("{what}: {}", cycles / 100);
    }
    let moving = machine.call(&label("move_all"));
    println!("query moving 128 entities (x += vx): {moving}");
    for (what, name) in [
        ("query moving on both axes, with a limit", "both_axes"),
        ("query changing a byte", "animate"),
        ("query that no entity matches", "none_match"),
    ] {
        println!("{what}: {}", machine.call(&label(name)));
    }
    let drawing = machine.call(&label("__draw"));
    println!("drawing 128 entities, 80 shown: {drawing}");
    let busy = machine.call("hal_end_frame");
    println!("EndFrame with 80 sprites: {busy}");
    let idle = machine.call("hal_end_frame");
    println!("EndFrame with nothing to do: {idle}");
    assert!(moving < 40_000, "{moving}");
}

/// One change of colour per line is the most there can be; a gradient has as
/// many as this machine has steps between its colours.
const LINES: &str = r#"
let SKY: gradient = gradient(0, color(0, 0, 64), 223, color(255, 128, 0));
let SWAY: wave = wave(3, 32);
system show {
    screen.gradient(SKY, (screen.ticks & 1) as i16);
    back.wave(0, 224, SWAY, screen.ticks);
    front.scroll_lines(0, 224, 5);
}
"#;

#[test]
fn cycles_of_lines() {
    let (_, rom) = build(LINES, None);
    let mut machine = Machine::new(&rom);
    machine.bus.io = true;
    machine.call("sound_init");
    machine.call("game_init");
    machine.call_until("game_entry", Some("hal_lines"));
    // Arguments are in RAM, so another call only needs them set.
    let args = (rom.symbols["rt_args"] & 0xFFFF) as usize;
    let mut lines = |channel: u16, from: u16| {
        for (i, word) in [channel, 0, 224, from, 5].into_iter().enumerate() {
            machine.bus.ram[args + 2 * i..][..2].copy_from_slice(&word.to_be_bytes());
        }
        machine.call("hal_lines")
    };
    println!("224 lines of a wave: {}", lines(1, 224));
    println!("224 lines of one scroll: {}", lines(2, 0));
    let gradient = lines(0, 224);
    println!("224 lines of a gradient: {gradient}");
    let list = machine.call("prepare_lines");
    println!("the list of its changes: {list}");
    machine.call("restart_lines");
    // Up to `rte`. That and the exception itself take 20 and 44 cycles (M68000
    // User's Manual, "Instruction Execution Times").
    let handler = machine.run("next_line", |pc, bus| bus.read(pc, 2) != 0x4E73);
    let interrupt = handler + 20 + 44;
    println!("a change of colour: {interrupt}");
    assert!(gradient < 10_000, "{gradient}");
    assert!(list < 15_000, "{list}");
    assert!(interrupt < 230, "{interrupt}");
}
