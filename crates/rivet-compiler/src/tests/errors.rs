//! Every mistake gets one clear message.

use super::values::OPERATORS;
use rivet_mir::{Expr, Stmt, Target, Ty};

use super::{compiled, messages, run, sound_messages, try_compile, try_sounds};

/// Asserts that `source` has exactly one problem, which mentions `part`.
#[track_caller]
fn one(source: &str, part: &str) {
    let found = messages(source);
    assert!(
        found.len() == 1 && found[0].contains(part),
        "wanted `{part}`, found {found:#?}"
    );
}

/// The same for a sound file beside an empty program.
#[track_caller]
fn sound(sounds: &str, part: &str) {
    let found = sound_messages(sounds, "");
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
fn a_length_has_to_fit_where_it_is_wanted() {
    let big = "let BIG: [u8; 300] = [7; 300];";
    let wanting_u8 = [
        "let z: u8 = BIG.len();",
        "let i: u8 = 1; if i < BIG.len() { }",
        "let i: u8 = BIG.len() - 1;",
    ];
    for body in wanting_u8 {
        one(
            &format!("{big} on start {{ {body} }}"),
            "300 does not fit in `u8`",
        );
    }
    let program = compiled(&format!("{big} on start {{ log(BIG.len() as i32); }}"));
    assert_eq!(run(&program, 0, &[]).logs, [300]);
}

#[test]
fn a_length_that_does_not_fit_is_refused_on_either_side_of_every_operator() {
    let big = "let BIG: [u8; 300] = [7; 300]; let mut I: u8 = 9;";
    for op in OPERATORS {
        for expr in [format!("BIG.len() {op} I"), format!("I {op} BIG.len()")] {
            one(
                &format!("{big} on start {{ let x = {expr}; }}"),
                "300 does not fit in `u8`",
            );
        }
    }
}

#[test]
fn a_negated_length_is_checked_like_a_negative_number() {
    let big = "let A: [u8; 200] = [7; 200]; let mut I: u8 = 9;";
    for body in [
        "let x: u8 = -A.len();",
        "let x = -A.len() < I;",
        "let x = I > -A.len();",
    ] {
        one(
            &format!("{big} on start {{ {body} }}"),
            "-200 does not fit in `u8`",
        );
    }
}

/// What the check of debug builds is there to catch.
#[test]
fn constants_out_of_range_are_found() {
    let mut program = compiled("on start { log(1); }");
    assert_eq!(program.out_of_range(), None);
    let wrong = Stmt::Return(Some(Expr::Const(300, Ty::U8)));
    program.funcs[0].body.push(wrong);
    let found = program.out_of_range().expect("300 is no u8");
    assert!(found.contains("300"), "{found}");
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
    one("struct Pos;", "part of the language");
    one("let mut screen: u8 = 0;", "part of the language");
    one("enum E { A } fn f() { let a = E::B; }", "`E` has no `B`");
}

#[test]
fn only_what_is_mutable_changes() {
    body("let a = 1; a = 2;", "`a` cannot change");
    body("for (p: Pos) { p.x = 1.0; }", "not mutable");
    one("let A: i16 = 1; fn f() { A = 2; }", "`A` cannot change");
    one(
        "let A: [u8; 1] = [1]; fn f() { A[0] = 2; }",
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
    one("fn ping(); on ping { ping(); }", "may not call themselves");
    one("fn ping(); fn f() { let a = ping(); }", "no value to give");
    body("break;", "no loop");
    body("1 + 1;", "does nothing");
    one("let A: i16 = B; let B: i16 = A;", "defined by itself");
    one(
        "fn f() -> i16 { 1 } let A: i16 = f();",
        "known when the program is compiled",
    );
    body("hal::log(1);", "no function `hal::log`");
}

#[test]
fn arrays_stay_in_range() {
    one(
        "let mut a: [u8; 4] = [0; 4]; fn f() { a[4] = 1; }",
        "index 4 is out of range",
    );
    one(
        "let mut a: [u8; 2] = [1, 2, 3];",
        "expected 2 elements, found 3",
    );
    one(
        "let mut a: [u8; 2] = [0; 2]; fn f() { let b = a; }",
        "is an array",
    );
}

#[test]
fn assets_are_checked() {
    one(
        "let S = image(\"none.png\", 8, 8); on start { spawn(Sprite { image: S }); }",
        "cannot read `none.png`",
    );
    one("let M = map(\"a.png\");", "");
    one("let S = image(\"a.png\", 7, 8);", "");
    one("let S = image(\"a.png\", 0, 0);", "");
    sound("sound S { notes: \"C4 X\" }", "`X` is not a note");
    sound(
        "instrument I { fm { noise: screen.ticks } }",
        "known when the program is compiled",
    );
    sound("sound S { volume: 16, notes: \"C4\" }", "from 0 to 15");
    sound("music M { speed: 4 }", "between 1 and 4 tracks");
}

#[test]
fn gradients_and_waves_are_checked() {
    let gradient = |args: &str| format!("let A: gradient = gradient({args});");
    for (args, part) in [
        ("", "lines, each with a colour"),
        ("0, color(0, 0, 0), 9", "lines, each with a colour"),
        (
            "9, color(0, 0, 0), 9, color(1, 1, 1)",
            "line 9 has to come after line 9",
        ),
        (
            "9, color(0, 0, 0), 4, color(1, 1, 1)",
            "line 4 has to come after line 9",
        ),
        ("-1, color(0, 0, 0)", "go from 0 to 1023"),
        ("1024, color(0, 0, 0)", "go from 0 to 1023"),
        ("0, 5", "expected `color`, found `i16`"),
        ("0, color(0, 0)", "`color` takes 3 values"),
        (
            "0, if true { color(0, 0, 0) } else { color(1, 1, 1) }",
            "mixes `color(..)`",
        ),
        ("0, B", "there is no `B`"),
    ] {
        one(&gradient(args), part);
    }
    one(
        "let C: color = C; let A: gradient = gradient(0, C);",
        "defined by itself",
    );
    let wave = |args: &str| format!("let A: wave = wave({args});");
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
    one("let mut gradient: u8 = 0;", "part of the language");
    one("fn wave() { }", "part of the language");
    body(
        "screen.bar(wave(1, 9), 0);",
        "expected `gradient`, found `wave`",
    );
    let many: String = (0..16)
        .map(|i| {
            format!(
                "let A{i}: gradient = gradient(0, color({i} * 15, 0, 0), 1023, color(0, 99, 0));"
            )
        })
        .collect();
    one(&many, "take more than 16384 lines");
}

/// A mistake is reported at its own place, not at the function's name.
#[test]
fn a_stop_out_of_order_is_shown_where_it_is() {
    let source = "let A: gradient = gradient(9, color(0, 0, 0), 4, color(1, 1, 1));";
    let problems = try_compile(source, Target::Snes).expect_err("it has a problem");
    let span = problems[0].at.span().unwrap();
    assert_eq!(&source[span.start as usize..span.end as usize], "4");
}

/// Truncated and shuffled programs must never crash the compiler.
#[test]
fn broken_programs_are_only_errors() {
    let source = "enum M { A, B } struct C { v: fix = 1.0 } let mut r: [u8; 4] = [1; 4];
        fn hit(x: fix); on hit(x) { r[0] = x as u8; }
        fn f(a: i16) -> i16 { match a { 1..=3 => a * 2, _ => { if a > 9 { return 4; } a } } }
        system s if screen.ticks > 5 { for (e: Entity, c: mut C, p: Pos, !Sprite) {
            c.v += p.x.abs().min(3.0); if e.has(C) { e.despawn(); } hit(c.v); } }
        let G: gradient = gradient(0, color(1, 2, 3), 9, color(4, 5, 6));
        on start { play(S); front.text(1, 1, \"x\"); f(3);
        screen.gradient(G, 2); back.wave(0, 9, wave(3, 32), 1); }";
    let sounds = "sound S { instrument: P, notes: \"C4 P\" }
        instrument P { note: \"C2\", fm { noise: true } }";
    assert!(try_sounds(sounds, source, Target::MegaDrive).is_ok());
    for end in 0..source.len() {
        let _ = try_sounds(sounds, &source[..end], Target::Snes);
    }
    for end in 0..sounds.len() {
        let _ = try_sounds(&sounds[..end], source, Target::Snes);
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
        let mixed = mixed.join(" ");
        let _ = try_sounds(sounds, &mixed, Target::Pc);
        // Code where there should only be sounds, and the other way around.
        let _ = try_sounds(&mixed, sounds, Target::Pc);
    }
}
