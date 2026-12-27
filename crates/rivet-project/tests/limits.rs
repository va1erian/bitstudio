//! Maps and paintings that are far too large for one table of 32 KiB each: what a
//! program reads from them is right on every machine, and beyond the limits there
//! is an error.

mod common;
#[path = "common/large.rs"]
mod large;

use std::fmt::Write as _;

use common::machine;
use large::{COLOURS, FULL, PAINTED, SIDE, block, bright, colour, map, paintings, parts};
use rivet_machine::{Pad, encode_png};
use rivet_project::{Project, Target, Unsaved};

/// How many numbers a table of the compiler's holds.
const TABLE: usize = 16 * 1024;
/// How many different blocks the maps of [`reading`] have: with the empty one, more
/// than three tables of them hold.
const BLOCKS: usize = 13_000;
/// The maps of [`reading`]: their name, sides in blocks and first block.
const MAPS: [(&str, usize, usize, usize); 4] = [
    ("A", SIDE / 2, SIDE / 2, 0),
    ("B", SIDE / 2, SIDE / 2, FULL),
    ("C", SIDE / 2, SIDE / 2, FULL * 2),
    ("D", 16, 8, FULL * 3),
];

/// The paintings that are shown, and the tiles of each: among them the last one of a
/// table and the first one of the next, where the painting crosses from one to the other.
fn shown() -> Vec<(usize, usize)> {
    // Position 0 of the cells is the blank one of no painting.
    let start = |number: usize| 1 + number * PAINTED;
    let mut shown = vec![
        (0, 0),
        (0, PAINTED - 1),
        (20, 5),
        (36, 100),
        (43, PAINTED - 1),
    ];
    for (table, number) in [(1, 14), (2, 29), (3, 43)] {
        let first = table * TABLE - start(number);
        assert!(
            first > 0 && first < PAINTED,
            "painting {number} does not cross"
        );
        shown.extend([(number, first - 1), (number, first)]);
    }
    shown
}

/// A program that checks cells of all maps itself, turns the backdrop yellow if they
/// are right and magenta if not, and shows tiles of paintings.
fn reading() -> (String, Unsaved) {
    let mut files = Unsaved::new();
    let mut source = paintings(45, &mut files);
    const { assert!(1 + 44 * PAINTED > 3 * TABLE) };
    let mut checks = String::new();
    // Which tables of places and of blocks were looked into.
    let (mut places, mut blocks) = ([false; 4], [false; 4]);
    for (name, width, height, first) in MAPS {
        let data = map(width, height, first, |n| n % BLOCKS);
        files.insert(format!("maps/{name}.map"), data);
        let _ = writeln!(source, "let {name} = map(\"maps/{name}.map\");");
        let _ = writeln!(source, "let mut far_{name}: map = {name};");
        for local in [0, 5, 4100, 8200, 12_300, width * height - 1] {
            if local >= width * height {
                continue;
            }
            let (x, y) = (
                local % width * 2 + local % 2,
                local / width * 2 + local / 3 % 2,
            );
            let n = (first + local) % BLOCKS;
            let value = block(n)[y % 2 * 2 + x % 2];
            places[(first + local) / TABLE] = true;
            // The empty block is the first one; block `n` follows it.
            blocks[(n + 1) * 4 / TABLE] = true;
            let _ = writeln!(checks, "if {name}.at({x}, {y}) != {value} {{ bad += 1; }}");
            let _ = writeln!(
                checks,
                "if far_{name}.at({x}, {y}) != {value} {{ bad += 1; }}"
            );
            // The first cells of these paintings are each in a table of their own.
            for painting in [0, 15, 30, 44] {
                let _ = writeln!(
                    checks,
                    "back.part({x}, {y}, 1, 1, {name}, P{painting});
                    if back.get({x}, {y}) != P{painting}.at({value}) {{ bad += 1; }}"
                );
            }
        }
        let (wide, high) = (width * 2, height * 2);
        let _ = writeln!(
            checks,
            "if far_{name}.width != {wide} || far_{name}.height != {high} {{ bad += 1; }}
            if {name}.width != {wide} || far_{name}.at({wide}, 0) != -1 {{ bad += 1; }}
            if far_{name}.at(0, -1) != -1 || far_{name}.at(-1, 0) != -1 {{ bad += 1; }}"
        );
    }
    assert_eq!((places, blocks), ([true; 4], [true; 4]));
    let puts: String = shown()
        .iter()
        .enumerate()
        .map(|(column, (number, at))| format!("front.put({column}, 1, P{number}.at({at}));\n"))
        .collect();
    source += &format!(
        "let mut bad: i16 = 0;
        fn check() {{ {checks} }}
        on start {{
            check();
            screen.backdrop(if bad == 0 {{ color(255, 255, 0) }} else {{ color(255, 0, 255) }});
            back.clear();
            {puts}
        }}"
    );
    (source, files)
}

#[test]
fn cells_of_every_table_are_read_on_every_machine() {
    let (source, files) = reading();
    for target in Target::FLAT {
        let mut machine = machine(&source, &files, target);
        for _ in 0..240 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        let width = machine.size().0;
        let backdrop = bright(machine.picture(), width, (200, 100));
        assert_eq!(backdrop, [true, true, false], "{}: a map", target.title());
        for (column, (number, at)) in shown().into_iter().enumerate() {
            let seen = bright(machine.picture(), width, (column * 8 + 4, 12));
            let wanted = parts(COLOURS[colour(number, at)]);
            let what = format!("{}: tile {at} of painting {number}", target.title());
            assert_eq!(seen, wanted, "{what}");
        }
    }
}

/// What the compiler says of a program with these files.
fn problems(source: String, mut files: Unsaved, target: Target) -> Vec<String> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
    let project = Project::open(root).expect("a manifest");
    files.insert("src/main.rv".into(), source.into_bytes());
    match project.check(target, &files) {
        Ok(_) => Vec::new(),
        Err(problems) => problems.iter().map(ToString::to_string).collect(),
    }
}

/// `full` maps of the largest size and, if `more`, one of a single block, whose blocks
/// are the `kind(n)`th different ones.
fn many_maps(full: usize, more: bool, kind: impl Fn(usize) -> usize) -> Vec<String> {
    let mut files = Unsaved::new();
    let mut source = String::new();
    let sides = (0..full).map(|_| SIDE / 2).chain(more.then_some(1));
    for (number, side) in sides.enumerate() {
        files.insert(
            format!("{number}.map"),
            map(side, side, number * FULL, &kind),
        );
        let _ = writeln!(source, "let M{number} = map(\"{number}.map\");");
    }
    problems(source, files, Target::MegaDrive)
}

fn says(problems: &[String], message: &str) -> bool {
    problems.len() == 1 && problems[0].contains(message)
}

#[test]
fn a_program_may_have_65536_blocks_and_no_more() {
    let same = |_| 0;
    assert_eq!(many_maps(4, false, same), Vec::<String>::new());
    for (full, more) in [(4, true), (9, false)] {
        let found = many_maps(full, more, same);
        assert!(says(&found, "more than 65536 blocks"), "{found:?}");
    }
}

#[test]
fn a_program_may_have_16384_different_blocks_and_no_more() {
    // One of them is the empty block.
    let most = TABLE - 1;
    assert_eq!(many_maps(1, false, |n| n % most), Vec::<String>::new());
    for (full, kinds) in [(1, most + 1), (2, 2 * FULL)] {
        let found = many_maps(full, false, |n| n % kinds);
        assert!(
            says(&found, "more than 16384 different blocks"),
            "{found:?}"
        );
    }
}

#[test]
fn a_program_may_have_65535_painted_tiles_and_no_more() {
    let count = |count| {
        let mut files = Unsaved::new();
        let source = paintings(count, &mut files);
        problems(source, files, Target::Pc)
    };
    assert_eq!(count(58), Vec::<String>::new());
    for number in [59, 130] {
        let found = count(number);
        let message = "the paintings have more than 65535 tiles";
        assert!(says(&found, message), "{found:?}");
    }
}

/// A pool may be one number too long for its first table: the last one of all is then
/// the only one of the second.
#[test]
fn the_first_number_past_a_table_is_read() {
    let mut files = Unsaved::new();
    let mut source = String::new();
    // With the blank one, 16 paintings of 1024 tiles are one cell too many for a table.
    for number in 0..16 {
        let pixels = (0..256 * 256).flat_map(|pixel| {
            let tile = pixel / 256 / 8 * 32 + pixel % 256 / 8;
            COLOURS[colour(number, tile)]
        });
        let png = encode_png(256, 256, &pixels.collect::<Vec<u8>>()).expect("a picture");
        files.insert(format!("p{number}.png"), png);
        let _ = writeln!(source, "let P{number} = tiles(\"p{number}.png\");");
    }
    // A full map and one of one block are one place too many.
    files.insert("full.map".into(), map(SIDE / 2, SIDE / 2, 0, |_| 0));
    files.insert("one.map".into(), map(1, 1, 0, |_| 0x1234));
    source += "let FULL = map(\"full.map\");
        let ONE = map(\"one.map\");
        let mut far: map = ONE;
        on start {
            let right = far.at(1, 1) == 4 && far.at(0, 0) == 1 && FULL.at(255, 255) == 0;
            screen.backdrop(if right { color(255, 255, 0) } else { color(255, 0, 255) });
            front.put(0, 1, P15.at(1023));
            front.put(1, 1, P15.at(1022));
        }";
    for target in Target::FLAT {
        let mut machine = machine(&source, &files, target);
        for _ in 0..240 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        let width = machine.size().0;
        let backdrop = bright(machine.picture(), width, (200, 100));
        assert_eq!(backdrop, [true, true, false], "{}: a map", target.title());
        for (column, at) in [1023, 1022].into_iter().enumerate() {
            let seen = bright(machine.picture(), width, (column * 8 + 4, 12));
            assert_eq!(seen, parts(COLOURS[colour(15, at)]), "{}", target.title());
        }
    }
}

/// A program whose `match`es have `patterns` patterns in all: arms, then `|`
/// patterns, then a `match` inside the last arm, inside 55 blocks, about as
/// many as may be nested around them.
fn matches(patterns: usize) -> String {
    let outer = patterns / 2;
    let arms: String = (0..outer - 1)
        .map(|i| format!("{i} => {{ log({i}); }}\n"))
        .collect();
    // The inner `match` has the rest, one of them its `_`.
    let inner: Vec<String> = (0..patterns - outer - 1).map(|i| i.to_string()).collect();
    let inner = format!(
        "match x {{ {} => {{ log(1); }} _ => {{}} }}",
        inner.join(" | ")
    );
    let chain = format!("match x {{ {arms} _ => {{ {inner} }} }}");
    let (open, close) = ("if x == 0 { ".repeat(55), "} ".repeat(55));
    format!("let mut x: i32 = 0;\non start {{ {open}{chain}{close} }}")
}

/// Every pass over a program recurses as deeply as its `match`es are long, so the
/// longest there may be is built where the least stack is: the 1 MiB of a main
/// thread on Windows.
#[test]
fn the_longest_match_builds_on_every_machine_with_a_small_stack() {
    let build = || {
        for target in Target::FLAT {
            machine(&matches(512), &Unsaved::new(), target);
        }
    };
    let thread = std::thread::Builder::new().stack_size(1 << 20);
    let done = thread.spawn(build).expect("a thread").join();
    assert!(done.is_ok(), "it did not build");
}
