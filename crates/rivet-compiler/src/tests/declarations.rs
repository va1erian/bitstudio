//! `let` and `struct`.

use super::{logs, messages};

/// Asserts that `source` has exactly one problem, which mentions `part`.
#[track_caller]
fn one(source: &str, part: &str) {
    let found = messages(source);
    assert!(
        found.len() == 1 && found[0].contains(part),
        "wanted `{part}`, found {found:#?}"
    );
}

#[test]
fn a_value_settles_the_type_of_a_global() {
    let declarations = "enum Mode { Title, Play } let HALF = 0.5; let mut mode = Mode::Title;
        let mut count = 40000; let mut small = 7; let DOUBLE = HALF * 4.0;";
    let body = "log(DOUBLE as i32); count += 1; log(count); small = -small; log(small as i32);
        mode = Mode::Play; log(mode as i32); log((HALF * 10.0) as i32);";
    assert_eq!(logs(declarations, body), [2, 40001, -7, 1, 5]);
}

#[test]
fn a_struct_global_has_a_global_for_each_field() {
    let declarations = "struct Game { score: i32 = 3, lives: u8, seen: [bool; 2] }
        let mut one = Game {}; let mut two: Game = Game { lives: 5, seen: [true; 2] };";
    let body = "one.score += 10; log(one.score); log(two.score);
        log(one.lives as i32); log(two.lives as i32);
        log(one.seen[1] as i32); log(two.seen[1] as i32); log(two.seen.len() as i32);";
    assert_eq!(logs(declarations, body), [13, 3, 0, 5, 0, 1, 2]);
}

#[test]
fn a_struct_can_be_a_global_and_a_component() {
    let declarations = "struct Stats { hp: i16 = 4 } let mut boss = Stats { hp: 9 };";
    let body = "let e = spawn(Stats); e[Stats].hp += 1; log(e[Stats].hp as i32);
        log(boss.hp as i32); for (s: Stats) { log(s.hp as i32); }";
    assert_eq!(logs(declarations, body), [5, 9, 5]);
}

#[test]
fn only_structs_that_entities_use_count_as_components() {
    let structs = |n: u32| (0..n).map(|i| format!("struct C{i}; ")).collect::<String>();
    let used = |n: u32| {
        let all: String = (0..n).map(|i| format!("spawn(C{i}); ")).collect();
        format!("struct G {{ a: u8 }} let mut g = G {{}}; {} ", structs(n))
            + &format!("on start {{ {all} }}")
    };
    super::compiled(&used(27));
    one(&used(28), "at most 27 components");
    let twice = used(28) + " on start { spawn(C27); spawn(C27); }";
    one(&twice, "at most 27 components");
    super::compiled(&structs(100));
}

#[test]
fn a_struct_is_only_a_component_or_a_global() {
    let with = |rest: &str| format!("struct G {{ a: u8 }} {rest}");
    for rest in [
        "fn f() { let g = G { a: 1 }; }",
        "fn f() { let g: G = 0; }",
        "fn f(g: G) { }",
        "fn f() -> G { }",
        "struct H { g: G }",
        "let mut all: [G; 2] = [0; 2];",
        "fn ping(g: G);",
        "fn f() { let a = 1 as G; }",
    ] {
        one(&with(rest), "can only be a component or a global");
    }
    let found = messages(&with("let mut g = G {}; fn f() { let a = g; }"));
    assert!(found[0].contains("use one of its fields"), "{found:?}");
    one(
        &with("let mut g = G {}; fn f() { g = 1; }"),
        "fields instead",
    );
}

#[test]
fn struct_globals_are_checked() {
    let with = |rest: &str| format!("struct G {{ a: u8 }} struct H; {rest}");
    one(&with("let g = G {};"), "must be `let mut`");
    one(&with("let mut g = G { b: 1 };"), "`G` has no field `b`");
    one(&with("let mut g = G { a: 1, a: 2 };"), "given twice");
    one(&with("let mut g = G { a: 300 };"), "does not fit");
    one(&with("let mut g = Nope {};"), "no struct `Nope`");
    one(&with("let mut g: H = G {};"), "the value is a `G`");
    one(&with("let mut g: G = 1;"), "is written `G { .. }`");
    one("struct A { a: u8, a: u8 }", "there twice");
    one(
        "struct A { a: [u8; 2] } on start { spawn(A); spawn(A); }",
        "has an array, so it cannot be a component",
    );
}

#[test]
fn a_global_without_a_type_needs_a_single_known_value() {
    one("let A = [1, 2];", "an array needs its type");
    one("let mut a = [0; 4];", "an array needs its type");
    one(
        "fn f() -> u8 { 1 } let mut a = f();",
        "known when the program is compiled",
    );
    one("fn f() { } let A = f();", "no value");
    one("let A = A + 1;", "defined by itself");
}

/// Values are worked out before there are entities, or functions.
#[test]
fn entities_in_a_value_are_only_errors() {
    for source in [
        "struct A { v: bool = none.has(A) }",
        "struct A { v: bool = none.alive() }",
        "struct A { v: Entity = spawn(A) }",
        "struct A; let B = spawn(A);",
        "let B = none.alive();",
        "struct A; sound S { notes: \"C4\", volume: spawn(A) }",
        "sound S { notes: \"C4\", volume: spawn() }",
        "sound S { notes: \"C4\", volume: none.alive() }",
        "sound S { notes: \"C4\", volume: random(3) }",
        "sound S { notes: \"C4\", volume: front.get(0, 0) }",
        "sound S { notes: \"C4\", volume: \"a\".len() }",
    ] {
        assert!(!messages(source).is_empty(), "{source}");
    }
}

#[test]
fn a_program_cannot_take_the_names_of_the_librarys_own() {
    for source in [
        "struct __mask;",
        "struct __high;",
        "struct __frame;",
        "let __high = 0;",
        "enum __mask { A }",
        "struct random;",
        "let touching = 1;",
    ] {
        one(source, "part of the language");
    }
}
