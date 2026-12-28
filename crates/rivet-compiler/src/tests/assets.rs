//! What declares an asset, and the settings of the manifest.

use rivet_mir::Target;
use rivet_syntax::Diagnostic;

use super::{compiled, messages, options, try_compile, try_with};
use crate::{Canvas, Ink, MANIFEST_FILE, Options};

/// `source` has one problem, whose message has `part` in it.
fn one(source: &str, part: &str) {
    let found = messages(source);
    assert!(
        found.len() == 1 && found[0].contains(part),
        "{source}: {found:?}"
    );
}

#[test]
fn assets_are_declared_by_top_level_lets() {
    compiled(
        "let A: image = image(\"a.png\", 8, 8); let T: tile = tiles(\"a.png\");
        let M: map = map(\"a.map\"); let S: stage = stage(A, T);
        let ALL: [stage; 1] = [S];",
    );
}

#[test]
fn a_constructor_anywhere_else_is_refused() {
    for call in [
        "image(\"a.png\", 8, 8)",
        "tiles(\"a.png\")",
        "map(\"a.map\")",
        "stage()",
    ] {
        for source in [
            format!("fn f() {{ let a = {call}; }}"),
            format!("fn f() {{ log({call}); }}"),
            format!("let mut a = {call};"),
            format!("let A: [u8; 1] = [{call}];"),
        ] {
            let found = messages(&source);
            assert!(
                found.iter().any(|m| m.contains("top-level `let`")),
                "{source}: {found:?}"
            );
        }
    }
    let source = "fn f() { let a = map(\"a.map\"); }";
    let problems = try_compile(source, Target::Pc).expect_err("it has a problem");
    let span = problems[0].at.span().unwrap();
    assert_eq!(&source[span.start as usize..][..3], "map");
}

#[test]
fn constructors_check_what_they_are_given() {
    for (value, part) in [
        ("image(\"a.png\")", "takes 3 values"),
        ("image(\"a.png\", 8, 8, 8, 8)", "takes 3 values"),
        ("image(\"a.png\", 8, 8, W)", "plain numbers"),
        ("image(\"a.png\", 8, 8, 0)", "at least 1 frame"),
        ("image(1, 8, 8)", "written as a string"),
        ("image(\"a.png\", W, 8)", "plain numbers"),
        ("tiles()", "takes 1 value"),
        ("tiles(2)", "written as a string"),
        ("map(\"a.map\", \"a.map\")", "takes 1 value"),
        ("stage(1)", "names of `image` and `tiles`"),
        ("stage(U)", "no `image` or `tiles` `U`"),
    ] {
        one(&format!("let W: i16 = 8; let A = {value};"), part);
    }
    one("let T: tiles = tiles(\"a.png\");", "`T` is of type `tile`");
    one("let M: image = map(\"a.map\");", "`M` is of type `map`");
    one(
        "let T = tiles(\"a.png\"); let S = stage(T); let S = stage(T);",
        "`S`",
    );
    one(
        "let T = tiles(\"a.png\"); let S = stage(T); on start { screen.stage(T); }",
        "expected `stage`, found `tile`",
    );
    one("let C = rgb(1, 2, 3);", "write `color(..)`");
    one("let C = color(1, 2);", "`color` takes 3 values");
}

#[test]
fn a_machine_can_have_a_picture_of_its_own() {
    // Only the branch of the machine is read: the other file does not exist.
    let source = "let A = image(if target.pc { \"a.png\" } else { \"none.png\" },
            if target.snes { 16 } else if target.pc { 8 } else { 32 }, 8);
        on start { log(A.frames as i32); }";
    compiled(source);
    for target in [Target::MegaDrive, Target::Snes] {
        let problems = try_compile(source, target).expect_err("there is no such file");
        assert!(
            problems[0].message.contains("cannot read `none.png`"),
            "{problems:?}"
        );
    }
    for (path, part) in [
        (
            "if true { \"a.png\" } else { \"a.png\" }",
            "only depend on the machine",
        ),
        (
            "if target.amiga { \"a.png\" } else { \"a.png\" }",
            "only depend on the machine",
        ),
        ("if target.snes { \"a.png\" }", "both branches need a value"),
        ("if target.pc { \"a.png\" }", "both branches need a value"),
        // What is written for the other machines is checked as well.
        (
            "if target.pc { \"a.png\" } else { }",
            "both branches need a value",
        ),
        (
            "if target.pc { \"a.png\" } else if target.amiga { \"a.png\" } else { \"a.png\" }",
            "only depend on the machine",
        ),
        (
            "if target.pc { } else { \"a.png\" }",
            "both branches need a value",
        ),
        (
            "if target.pc { log(1); \"a.png\" } else { \"a.png\" }",
            "both branches need a value",
        ),
        (
            "if target.pc { 1 } else { \"a.png\" }",
            "written as a string",
        ),
    ] {
        one(&format!("let T = tiles({path});"), part);
    }
}

/// What is wrong with the settings that `set` makes, all of it in the manifest.
fn manifest(set: impl FnOnce(&mut Options), source: &str) -> Vec<Diagnostic> {
    let mut options = options(Target::Pc);
    set(&mut options);
    let problems = try_with(source, &options).expect_err("it has a problem");
    let there = |p: &Diagnostic| p.at.span().is_some_and(|s| s.file == MANIFEST_FILE);
    assert!(problems.iter().all(there), "{problems:?}");
    problems
}

#[test]
fn letters_need_tiles_to_be_drawn_into() {
    for source in [
        "fn f() { front.write(0, 0, \"x\"); }",
        "fn f() { back.write_number(0, 0, 5); }",
    ] {
        one(source, "no tiles to draw letters into");
    }
    for tiles in [0, 257, u32::MAX] {
        let found = manifest(|o| o.font.letters = Some(tiles), "");
        assert!(found[0].message.starts_with("`[font]`: "), "{found:?}");
        assert!(found[0].message.contains("between 1 and 256 tiles"));
    }
}

#[test]
fn a_font_is_a_picture_of_the_letters() {
    for (file, part) in [
        ("none.png", "cannot read `none.png`"),
        ("a.map", "`[font]`: "),
        ("a.png", "a font has 96 tiles"),
    ] {
        let found = manifest(|o| o.font.file = Some(file.into()), "");
        assert!(found[0].message.contains(part), "{file}: {found:?}");
    }
}

#[test]
fn a_canvas_has_a_size_and_colours() {
    one("fn f() { canvas.clear(); }", "there is no canvas");
    one("fn f() { back.canvas(0, 0); }", "there is no canvas");
    for (width, height, inks, part) in [
        (100, 64, 1, "multiples of 8"),
        (264, 64, 1, "up to 256x224"),
        (64, 0, 1, "multiples of 8"),
        // Cut to 16 bits, it would be 8.
        (65_544, 8, 1, "up to 256x224"),
        (64, 64, 0, "between 1 and 15 colours"),
        (64, 64, 16, "not 16"),
    ] {
        let canvas = Canvas {
            width,
            height,
            inks: vec![Ink([1, 2, 3]); inks],
        };
        let found = manifest(|o| o.canvas = Some(canvas), "");
        assert!(found[0].message.starts_with("`[canvas]`: "), "{found:?}");
        assert!(
            found[0].message.contains(part),
            "{width}x{height}: {found:?}"
        );
    }
}

#[test]
fn what_is_made_from_a_missing_sheet_is_no_second_problem() {
    let uses = [
        "let mut shown: tile = GRASS; on start { shown = shown; back.put(0, 0, shown); }",
        "let mut all: [tile; 2] = [GRASS, GRASS];
        on start { all[1] = all[0]; back.put(0, all.len() as i16, all[0]); }",
        "let ONE: tile = GRASS; on start { back.put(0, 0, ONE + 1); }",
    ];
    for source in uses {
        one(
            &format!("let GRASS = tiles(\"missing.png\"); {source}"),
            "missing.png",
        );
    }
}
