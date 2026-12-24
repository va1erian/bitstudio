//! Every mistake gets one clear message.

use rivet_mir::Target;

use super::{messages, try_compile};

/// Asserts that `source` has exactly one problem, which mentions `part`.
#[track_caller]
fn one(source: &str, part: &str) {
    let found = messages(source);
    assert!(
        found.len() == 1 && found[0].contains(part),
        "wanted `{part}`, found {found:#?}"
    );
}

#[track_caller]
fn body(body: &str, part: &str) {
    one(&format!("fn f() {{ {body} }}"), part);
}

#[test]
fn types_must_match() {
    body(
        "let a: u8 = 1; let b: i16 = a;",
        "expected `i16`, found `u8`",
    );
    body("let a = 1.5 + 1 as i16;", "expected `fix`");
    body("let a: u8 = 300;", "300 does not fit in `u8`");
    body("if 1 { }", "expected `bool`, found `i16`");
    body("let a = true + false;", "does not apply to `bool`");
    body(
        "let a = if true { 1 } else { false };",
        "expected `i16`, found `bool`",
    );
    one("fn f() -> i16 { }", "expected `i16`, found `no value`");
    one("fn f() { 5 }", "no result");
    one(
        "fn f(a: i16) { } fn g() { f(1, 2); }",
        "takes 1 values, not 2",
    );
}

#[test]
fn names_must_exist_and_be_unique() {
    body("a = 1;", "there is no `a`");
    body("let a = b; a + 1; let c = a;", "there is no `b`");
    body("g();", "no function `g`");
    one("fn f(a: what) { }", "no type `what`");
    one("fn f() { } fn f() { }", "already declared");
    one("component Pos;", "part of the language");
    one("resource screen: u8 = 0;", "part of the language");
    one("enum E { A } fn f() { let a = E::B; }", "`E` has no `B`");
}

#[test]
fn only_what_is_mutable_changes() {
    body("let a = 1; a = 2;", "`a` cannot change");
    body("for (p: Pos) { p.x = 1.0; }", "not mutable");
    one("const A: i16 = 1; fn f() { A = 2; }", "`A` cannot change");
    one(
        "const A: [u8; 1] = [1]; fn f() { A[0] = 2; }",
        "`A` is a constant",
    );
}

#[test]
fn components_are_checked() {
    body("spawn(Pos { z: 1.0 });", "`Pos` has no field `z`");
    body("spawn(Pos, Pos);", "there twice");
    body("spawn(Nope);", "no component `Nope`");
    body("for (Pos, !Pos) { }", "both have and not have");
    body(
        "for (e: Entity, !Pos) { }",
        "needs a component that must be there",
    );
    body("spawn(1);", "expected a component");
    one("fn spawn() { }", "part of the language");
    body("let e = spawn(Pos); e.add(Sprite);", "has fields");
}

#[test]
fn matches_cover_everything() {
    one(
        "enum E { A, B } fn f(e: E) { match e { E::A => { } } }",
        "does not cover B",
    );
    body("match 5 { 1 => { } }", "does not cover every value");
    body("match 5 { _ => { }, 1 => { } }", "takes everything");
}

#[test]
fn recursion_and_misplaced_words() {
    one("fn a() { b(); } fn b() { a(); }", "a calls b calls a");
    one("event E(); on E() { E(); }", "may not call themselves");
    one("event E(); fn f() { let a = E(); }", "no value to give");
    body("break;", "no loop");
    body("1 + 1;", "does nothing");
    one("const A: i16 = B; const B: i16 = A;", "defined by itself");
    one(
        "fn f() -> i16 { 1 } const A: i16 = f();",
        "known when the program is compiled",
    );
    body("hal::log(1);", "no function `hal::log`");
}

#[test]
fn arrays_stay_in_range() {
    one(
        "resource a: [u8; 4] = [0; 4]; fn f() { a[4] = 1; }",
        "index 4 is out of range",
    );
    one(
        "resource a: [u8; 2] = [1, 2, 3];",
        "expected 2 elements, found 3",
    );
    one(
        "resource a: [u8; 2] = [0; 2]; fn f() { let b = a; }",
        "is an array",
    );
}

#[test]
fn assets_are_checked() {
    one(
        "sprite S: (8, 8) = \"none.png\"; start { spawn(Sprite { image: S }); }",
        "cannot read `none.png`",
    );
    one("map M = \"a.png\";", "");
    one("sprite S: (7, 8) = \"a.png\";", "");
    one("sprite S: (0, 0) = \"a.png\";", "");
    one("sound S { notes: \"C4 X\" }", "`X` is not a note");
    one(
        "instrument I { fm { noise: screen.ticks } }",
        "known when the program is compiled",
    );
    one("sound S { volume: 16, notes: \"C4\" }", "from 0 to 15");
    one("music M { speed: 4 }", "between 1 and 4 tracks");
}

#[test]
fn stages_are_checked() {
    one(
        "tiles T = \"a.png\"; stage S { T, U }",
        "there are no `tiles` or `sprite` `U`",
    );
    one("tiles T = \"a.png\"; stage S { T } stage S { T }", "`S`");
    one(
        "tiles T = \"a.png\"; stage S { T } start { screen.stage(T); }",
        "expected `stage`, found `tile`",
    );
}

#[test]
fn letters_need_tiles_to_be_drawn_into() {
    body("front.write(0, 0, \"x\");", "no tiles to draw letters into");
    body(
        "back.write_number(0, 0, 5);",
        "no tiles to draw letters into",
    );
    for tiles in ["0", "257", "2000000000"] {
        one(&format!("font: {tiles};"), "between 1 and 256 tiles");
    }
    one("font: 9; font: 8;", "one font");
}

#[test]
fn a_canvas_is_declared_once_with_a_size_and_colours() {
    body("canvas.clear();", "there is no canvas");
    body("back.canvas(0, 0);", "there is no canvas");
    let canvas = |size: &str, inks: &str| format!("canvas: {size} = [{inks}];");
    one(&canvas("(100, 64)", "rgb(1, 2, 3)"), "multiples of 8");
    one(&canvas("(264, 64)", "rgb(1, 2, 3)"), "up to 256x224");
    one(&canvas("(64, 0)", "rgb(1, 2, 3)"), "multiples of 8");
    one(&canvas("(64, 64)", ""), "between 1 and 15 colours");
    one(
        &canvas("(64, 64)", &["rgb(1, 2, 3)"; 16].join(", ")),
        "not 16",
    );
    one(&canvas("(64, 64)", "5"), "expected `color`");
    one(&canvas("(8, 8)", "rgb(0, 0, 0)").repeat(2), "one canvas");
}

#[test]
fn gradients_and_waves_are_checked() {
    let gradient = |args: &str| format!("const A: gradient = gradient({args});");
    for (args, part) in [
        ("", "lines, each with a colour"),
        ("0, rgb(0, 0, 0), 9", "lines, each with a colour"),
        (
            "9, rgb(0, 0, 0), 9, rgb(1, 1, 1)",
            "line 9 has to come after line 9",
        ),
        (
            "9, rgb(0, 0, 0), 4, rgb(1, 1, 1)",
            "line 4 has to come after line 9",
        ),
        ("-1, rgb(0, 0, 0)", "go from 0 to 1023"),
        ("1024, rgb(0, 0, 0)", "go from 0 to 1023"),
        ("0, 5", "expected `color`, found `i16`"),
        ("0, rgb(0, 0)", "`rgb` takes 3 values"),
        (
            "0, if true { rgb(0, 0, 0) } else { rgb(1, 1, 1) }",
            "mixes `rgb(..)`",
        ),
        ("0, B", "there is no `B`"),
    ] {
        one(&gradient(args), part);
    }
    one(
        "const C: color = C; const A: gradient = gradient(0, C);",
        "defined by itself",
    );
    let wave = |args: &str| format!("const A: wave = wave({args});");
    for (args, part) in [
        ("3", "`wave` takes 2 values"),
        ("-1, 32", "from 0 to 256"),
        ("3, 1", "from 2 to 1024"),
        ("3, 1025", "from 2 to 1024"),
    ] {
        one(&wave(args), part);
    }
    body(
        "let b = wave(screen.ticks as i16, 9);",
        "known when the program is compiled",
    );
    one("resource gradient: u8 = 0;", "part of the language");
    one("fn wave() { }", "part of the language");
    body(
        "screen.bar(wave(1, 9), 0);",
        "expected `gradient`, found `wave`",
    );
    let many: String = (0..16)
        .map(|i| {
            format!("const A{i}: gradient = gradient(0, rgb({i} * 15, 0, 0), 1023, rgb(0, 99, 0));")
        })
        .collect();
    one(&many, "take more than 16384 lines");
}

/// A mistake is reported at its own place, not at the function's name.
#[test]
fn a_stop_out_of_order_is_shown_where_it_is() {
    let source = "const A: gradient = gradient(9, rgb(0, 0, 0), 4, rgb(1, 1, 1));";
    let problems = try_compile(source, Target::Snes).expect_err("it has a problem");
    let span = problems[0].span;
    assert_eq!(&source[span.start as usize..span.end as usize], "4");
}

/// Truncated and shuffled programs must never crash the compiler.
#[test]
fn broken_programs_are_only_errors() {
    let source = "enum M { A, B } component C { v: fix = 1.0 } resource r: [u8; 4] = [1; 4];
        event Hit(x: fix); on Hit(x) { r[0] = x as u8; }
        fn f(a: i16) -> i16 { match a { 1..=3 => a * 2, _ => { if a > 9 { return 4; } a } } }
        system s when screen.ticks > 5 { for (e: Entity, c: mut C, p: Pos, !Sprite) {
            c.v += p.x.abs().min(3.0); if e.has(C) { e.despawn(); } Hit(c.v); } }
        sound S { instrument: P, notes: \"C4 P\" }
        instrument P { note: \"C2\", fm { noise: true } wave { waves: \"9 | 5 3\" } }
        const G: gradient = gradient(0, rgb(1, 2, 3), 9, rgb(4, 5, 6));
        start { play(S); front.text(1, 1, \"x\"); f(3);
        screen.gradient(G, 2); back.wave(0, 9, wave(3, 32), 1); }";
    assert!(try_compile(source, Target::MegaDrive).is_ok());
    for end in 0..source.len() {
        let _ = try_compile(&source[..end], Target::Snes);
    }
    let words: Vec<&str> = source.split(' ').collect();
    let mut state = 7_usize;
    for _ in 0..600 {
        let mut mixed = words.clone();
        for _ in 0..3 {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let (a, b) = ((state >> 8) % words.len(), (state >> 20) % words.len());
            mixed.swap(a, b);
        }
        let _ = try_compile(&mixed.join(" "), Target::Pc);
    }
}
