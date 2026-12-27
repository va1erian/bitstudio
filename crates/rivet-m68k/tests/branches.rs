//! That the runtime of a built ROM has no branch longer than it needs to be.

use rivet_m68k::build;
use rivet_mir::assets::Assets;
use rivet_mir::{Func, FuncId, Program, Stmt, Target};

/// A program that does nothing: its ROM is the runtime.
fn idle() -> Program {
    let forever = Stmt::Loop {
        cond: None,
        body: vec![],
        step: vec![],
    };
    Program {
        target: Target::MegaDrive,
        title: "TEST".into(),
        files: vec![],
        globals: vec![],
        tables: vec![],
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

/// The displacement of the word branch on a line of the listing: `6x00 dddd`.
fn word_displacement(line: &str) -> Option<i64> {
    let bytes = line.split_whitespace().nth(1)?;
    let is_word_branch = bytes.len() == 8 && bytes.starts_with('6') && &bytes[2..4] == "00";
    let value = u16::from_str_radix(bytes.get(4..)?, 16).ok()?;
    is_word_branch.then_some(i64::from(value as i16))
}

#[test]
fn no_branch_of_the_runtime_is_longer_than_its_distance_needs() {
    let listing = build(&idle()).expect("it builds").listing;
    let needless = |line: &&str| {
        word_displacement(line).is_some_and(|distance| {
            // Behind a short branch, a target further on is 2 bytes nearer.
            let short = if distance > 0 { distance - 2 } else { distance };
            (-0x80..0x80).contains(&short) && short != 0
        })
    };
    let long: Vec<&str> = listing.lines().filter(needless).collect();
    assert_eq!(long, Vec::<&str>::new());
}
