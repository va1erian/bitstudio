//! Programs with more texts than one table holds, run on every machine.

mod common;

use std::fmt::Write;

use common::machine;
use rivet_machine::Pad;
use rivet_project::{MANIFEST, Manifest, Project, Target, Unsaved};

/// The texts that are shown. Each is short enough to fit on a line of every
/// machine, and they are interned in this order.
const FIRST: &str = "First: gypsy quilt.";
const MIDDLE: &str = "Middle: a jovial fox?";
const LAST: &str = "Last: 42 { dwarves }";

/// Letters in the texts that only take room.
const FILLER: usize = 200;

const LETTERS: &str = "title = \"Test\"\n[font]\nletters = 200";

/// Constants of `count` different texts that are never shown.
fn filler(name: &str, from: usize, count: usize) -> String {
    let mut source = String::new();
    for block in 0..count.div_ceil(100) {
        let first = from + block * 100;
        let len = (count - block * 100).min(100);
        write!(source, "let {name}{block}: [text; {len}] = [").expect("written");
        for number in first..first + len {
            let letters = "quo vadis ".repeat(FILLER / 10);
            write!(source, "\"{number:05} {}\", ", &letters[..FILLER - 6]).expect("written");
        }
        source.push_str("];\n");
    }
    source
}

/// Shows `FIRST`, `MIDDLE` and `LAST`, which it keeps in a variable, an array
/// a component and a constant array. `before` and `between` are declarations that come before
/// `MIDDLE` and `LAST`.
fn program(before: &str, between: &str) -> String {
    // A long filler that no longer fits leaves a hole at the end of `__TEXT`,
    // which short texts would fall into. These fill it first.
    let plug: Vec<String> = (0..40).map(|n| format!("\"p{n:03}\"")).collect();
    let plug = format!("let PLUG: [text; 40] = [{}];", plug.join(", "));
    format!(
        r#"
        let OPENING = "{FIRST}";
        {before}
        {plug}
        let CENTRE = "{MIDDLE}";
        {between}
        let END = "{LAST}";
        let ENDS: [text; 2] = [OPENING, END];

        let mut kept: text = "";
        let mut lines: [text; 3] = ["", "", ""];
        struct Says {{ words: text }}

        fn show(row: i16, words: text) {{
            front.text(1, row, words);
            front.write(8, row + 1, words);
            front.number(1, row + 2, words.len() as i32, 3);
            front.number(5, row + 2, words.width() as i32, 4);
            for i in 0..8 {{ front.put(10 + i, row + 2, letter(words.at(i))); }}
            front.number(20, row + 2, words.at(words.len() - 1) as i32, 3);
        }}

        on start {{
            kept = OPENING;
            lines[1] = CENTRE;
            spawn(Says {{ words: END }});
        }}

        system draw {{
            show(1, kept);
            show(5, lines[1]);
            for (says: Says) {{ show(9, says.words); }}
            show(13, ENDS[1]);
        }}
        "#
    )
}

fn files() -> Unsaved {
    Unsaved::from([(MANIFEST.into(), LETTERS.into())])
}

/// The project of `tests/data`, with tiles to draw letters into.
fn project() -> Project {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
    let mut project = Project::open(root).expect("a manifest");
    project.manifest = Manifest::parse(LETTERS).expect("a manifest");
    project
}

/// The picture after the program has drawn a few frames.
fn picture(source: &str, target: Target) -> Vec<u8> {
    let mut machine = machine(source, &files(), target);
    for _ in 0..20 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    machine.picture().to_vec()
}

/// The bytes of every table of texts, `__TEXT` first.
fn tables(source: &str) -> Vec<Vec<i32>> {
    let mut unsaved = files();
    unsaved.insert("src/main.rv".into(), source.into());
    let program = project().check(Target::Pc, &unsaved).expect("it compiles");
    let names = [
        "__TEXT",
        "__FAR_TEXT_0",
        "__FAR_TEXT_1",
        "__FAR_TEXT_2",
        "__FAR_TEXT_3",
    ];
    let data = |name: &&str| program.tables.iter().find(|t| t.name == *name);
    names
        .iter()
        .map(|n| data(n).map_or(Vec::new(), |t| t.data.clone()))
        .collect()
}

/// The tables that hold `FIRST`, `MIDDLE` and `LAST`, by their places in `tables`.
fn homes(tables: &[Vec<i32>]) -> [usize; 3] {
    [FIRST, MIDDLE, LAST].map(|text| {
        let mut stored = vec![text.len() as i32];
        stored.extend(text.bytes().map(i32::from));
        let holds = |t: &Vec<i32>| t.windows(stored.len()).any(|w| w == stored);
        tables.iter().position(holds).expect("it is stored")
    })
}

/// The long program looks like the short one, which keeps all its texts in the
/// first table.
fn looks_like_the_short_one(long: &str) {
    let short = program("", "");
    for target in Target::FLAT {
        println!("{}", target.title());
        let wanted = picture(&short, target);
        assert!(
            wanted.chunks(4).any(|p| p != &wanted[..4]),
            "a blank picture"
        );
        assert!(picture(long, target) == wanted, "the pictures differ");
    }
}

#[test]
fn eighty_thousand_bytes_of_texts_show_on_every_machine() {
    let long = program(&filler("A", 0, 200), &filler("B", 200, 200));
    let held = tables(&long);
    assert!(held.iter().map(Vec::len).sum::<usize>() > 80_000);
    // The middle text is in the first far table and the last in the second.
    assert_eq!(homes(&held), [0, 1, 2]);
    looks_like_the_short_one(&long);
}

#[test]
fn texts_in_every_table_are_read() {
    // The middle text is in the second far table and the last in the fourth.
    let long = program(&filler("A", 0, 330), &filler("B", 330, 420));
    let held = tables(&long);
    assert!(held.iter().all(|table| table.len() > 1));
    assert_eq!(homes(&held), [0, 2, 4]);
    looks_like_the_short_one(&long);
}

#[test]
fn more_texts_than_fit_are_one_error() {
    // Just over the limit, and twice over it.
    for count in [820, 1600] {
        let mut unsaved = files();
        unsaved.insert(
            "src/main.rv".into(),
            program(&filler("A", 0, count), "").into(),
        );
        let problems = project()
            .check(Target::Snes, &unsaved)
            .expect_err("too many");
        let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains("the texts take more than 160 KiB"),
            "{problems:?}"
        );
        assert!(!problems[0].contains(":1:1:"), "no position: {problems:?}");
    }
}
