//! Arrays with a value for each name of an enum, and what an enum itself has.

use rivet_mir::Target;

use super::{logs, try_compile};

const FOE: &str = "enum Foe { Slime, Bat, Newt, Wyrm }";

/// The only problem of a program: its message, and its help.
fn problem(declarations: &str, body: &str) -> (String, String) {
    let source = format!("{FOE} enum Item {{ Herb, Key }} {declarations}\nfn f() {{ {body} }}");
    let problems = try_compile(&source, Target::Pc).expect_err("it has a problem");
    let [problem] = &problems[..] else {
        panic!("{source}: {problems:#?}");
    };
    let help = problem.help.clone().unwrap_or_default();
    (problem.message.clone(), help)
}

#[track_caller]
fn refused(declarations: &str, body: &str, wanted: &str) {
    let (message, help) = problem(declarations, body);
    let all = format!("{message}\n{help}");
    assert!(all.contains(wanted), "`{wanted}` is not in: {all}");
}

#[test]
fn tables_are_in_the_order_of_the_enum() {
    let declarations = format!(
        "{FOE}
        let HP: [i16; Foe] = [Wyrm: 280, Bat | Newt: 11, Slime: 13];
        let NAMES: [text; Foe] = [Slime: \"a\", _: \"bcd\"];
        let mut met: [bool; Foe] = [false; Foe];
        struct Fight {{ left: [u8; Foe] = [Newt: 2, _: 1], hurt: [i16; Foe] }}
        let mut fight = Fight {{ hurt: [Bat: 5, _: 0] }};"
    );
    let body = "for foe in Foe { log(HP[foe] as i32); }
        log(HP[Foe::Wyrm] as i32); log(NAMES[Foe::Newt].len() as i32);
        met[Foe::Bat] = true; fight.left[Foe::Newt] += 7;
        for foe in Foe { log(met[foe] as i32 * 100 + fight.left[foe] as i32 * 10 + fight.hurt[foe] as i32); }
        log(HP.len() as i32 + met.len() as i32 + fight.left.len() as i32);";
    let wanted = [13, 11, 11, 280, 280, 3, 10, 115, 90, 10, 12];
    assert_eq!(logs(&declarations, body), wanted);
}

/// A table takes no more room than the array that it stands for, and is the same code.
#[test]
fn tables_cost_what_arrays_do() {
    let table = "let HP: [i16; Foe] = [Slime: 1, Bat: 2, Newt: 3, Wyrm: 4]; let mut bag: [u8; Foe] = [0; Foe];
        fn f(foe: Foe) -> i16 { bag[foe] += 1; HP[foe] }
        on start { for foe in Foe { log(f(foe) as i32); } }";
    let array = "let HP: [i16; 4] = [1, 2, 3, 4]; let mut bag: [u8; 4] = [0; 4];
        fn f(foe: u8) -> i16 { bag[foe] += 1; HP[foe] }
        on start { for foe in 0..4 as u8 { log(f(foe) as i32); } }";
    for target in [Target::Pc, Target::MegaDrive, Target::Snes] {
        let program = |code: &str| {
            let source = format!("{FOE} {code}");
            let program = try_compile(&source, target).expect("it is fine");
            let found = (&program.globals, &program.tables, &program.funcs);
            format!("{found:?}")
        };
        assert_eq!(program(table), program(array));
    }
}

#[test]
fn enums_have_a_length() {
    let declarations =
        format!("{FOE} let ALL: u8 = Foe.len(); let mut lines: [u8; Foe.len() * 2] = [0; 8];");
    let body = "log(ALL as i32); log(lines.len() as i32); let many: i32 = Foe.len(); log(many);
        for i in 0..Foe.len() { log(i as i32); } log(-Foe.len() as i32);";
    assert_eq!(logs(&declarations, body), [4, 8, 4, 0, 1, 2, 3, -4]);
}

#[test]
fn loops_visit_the_first_and_the_last_name() {
    let body = "for foe in Foe { if foe == Foe::Bat { continue; } if foe == Foe::Wyrm { break; } log(foe as i32); }";
    assert_eq!(logs(FOE, body), [0, 2]);
    assert_eq!(
        logs("enum One { Only }", "for one in One { log(one as i32); }"),
        [0]
    );
    for count in [255, 256] {
        let names: Vec<String> = (0..count).map(|n| format!("N{n}")).collect();
        let declarations = format!(
            "enum Many {{ {} }} let mut seen: [u8; Many] = [0; Many];",
            names.join(", ")
        );
        let body = "for n in Many { seen[n] += 1; } let mut sum: i32 = 0;
            for n in Many { sum += seen[n] as i32; } log(sum);
            log(Many.len() as i32); log(Many.at(255, Many::N3) as i32); log(Many.at(256, Many::N3) as i32);";
        let last = if count == 256 { 255 } else { 3 };
        assert_eq!(logs(&declarations, body), [count, count, last, 3]);
    }
}

#[test]
fn numbers_become_names_when_there_is_one() {
    let declarations = format!(
        "{FOE} let FIXED: Foe = Foe.at(2, Foe::Slime);
        fn other() -> Foe {{ log(99); Foe::Bat }}
        fn at(n: i16) -> i32 {{ Foe.at(n, Foe::Wyrm) as i32 }}
        fn wide(n: i32) -> i32 {{ Foe.at(n, Foe::Bat) as i32 }}
        fn small(n: u8) -> i32 {{ Foe.at(n, Foe::Bat) as i32 }}
        fn large(n: u16) -> i32 {{ Foe.at(n, Foe::Bat) as i32 }}"
    );
    let body = "log(FIXED as i32); log(at(0)); log(at(2)); log(at(4)); log(at(-1)); log(at(256));
        log(wide(3)); log(wide(65536)); log(wide(-65535)); log(small(2)); log(small(255));
        log(large(1)); log(large(65535)); log(Foe.at(2, other()) as i32); log(Foe.at(9, other()) as i32);";
    let wanted = [2, 0, 2, 3, 3, 3, 3, 1, 1, 2, 1, 1, 1, 99, 2, 99, 1];
    assert_eq!(logs(&declarations, body), wanted);
}

#[test]
fn every_name_has_one_value() {
    let table = |values: &str| format!("let HP: [i16; Foe] = [{values}];");
    let wrong = |values, wanted| refused(&table(values), "", wanted);
    wrong("Slime: 1, Bat: 2, Wyrm: 3", "`HP` has no value for `Newt`");
    wrong("Bat: 2", "no value for `Slime`, `Newt`, `Wyrm`");
    wrong(
        "Slme: 1, _: 2",
        "`Foe` has no `Slme`\ndid you mean `Slime`?",
    );
    wrong("Zebra: 1, _: 2", "it has Slime, Bat, Newt, Wyrm");
    wrong("Slime: 1, Slime: 2, _: 3", "`Slime` is there twice");
    wrong("Slime | Bat | Slime: 1, _: 3", "`Slime` is there twice");
    wrong(
        "Slime | Bat | Newt | Wyrm: 1, _: 3",
        "every `Foe` already has a value",
    );
    wrong("_: 3, Slime: 1", "so it comes last");
    wrong("1, 2, 3, 4", "name each value: `Slime: ..`");
    wrong("0; 4", "write `; Foe]`");
    wrong("0; Item", "write `; Foe]`");
    wrong("Slime: true, _: 1", "expected `i16`");
    wrong(
        "Foe::Slime: 1, _: 1",
        "a table's names stand without `Foe::`",
    );
    refused("let A: [i16; 2] = [Slime: 1, Bat: 2];", "", "have no names");
    refused("let A = [Slime: 1, _: 2];", "", "an array needs its type");
    refused("", "let a = [Slime: 1, _: 2];", "an array can only be");
    refused("fn g(a: [u8; Foe]) { }", "", "only constants and globals");
}

#[test]
fn many_missing_names_are_counted() {
    let names: Vec<String> = (0..20).map(|n| format!("N{n}")).collect();
    let many = format!(
        "enum Many {{ {} }} let A: [u8; Many] = [N0: 1];",
        names.join(", ")
    );
    refused(&many, "", "`N1`, `N2`, `N3`, `N4`, `N5` and 14 more");
}

#[test]
fn only_its_enum_indexes_a_table() {
    let tables = "let HP: [i16; Foe] = [1; Foe]; let mut bag: [u8; Foe] = [0; Foe];
        let ROW: [i16; 4] = [1; 4]; let mut row: [i16; 4] = [1; 4];";
    let wrong = |body, wanted| refused(tables, body, wanted);
    wrong(
        "log(HP[1] as i32);",
        "this table is indexed by `Foe`, not `u16`",
    );
    wrong(
        "let i: i16 = 1; bag[i] = 2;",
        "indexed by `Foe`, not `i16`\n`Foe.at(",
    );
    wrong("log(HP[Item::Key] as i32);", "indexed by `Foe`, not `Item`");
    wrong("log(HP[true] as i32);", "indexed by `Foe`, not `bool`");
    wrong(
        "log(ROW[Foe::Bat] as i32);",
        "indexed by a number, not `Foe`\ngive it a value for each name, `[..; Foe]`",
    );
    wrong("row[Foe::Bat] = 1;", "indexed by a number, not `Foe`");
    let body = "log(ROW[Foe::Bat as i16] as i32); log(HP[Foe.at(7, Foe::Bat)] as i32);";
    let declarations = format!("{FOE} {tables}");
    assert_eq!(logs(&declarations, body), [1, 1]);
}

#[test]
fn what_an_enum_has_is_checked() {
    refused("", "for a in Fo { }", "`Fo` is not an enum");
    refused(
        "let A: i16 = 1;",
        "for a in A { log(a as i32); }",
        "`A` is not an enum",
    );
    refused("", "let Foe = 1; for a in Foe { }", "`Foe` is not an enum");
    refused(
        "",
        "for foe in Foe { foe = Foe::Bat; }",
        "`foe` cannot change",
    );
    refused("", "log(Foe.at(1) as i32);", "`Foe` has no `at` like this");
    refused(
        "",
        "log(Foe.first() as i32);",
        "`Foe` has no `first` like this",
    );
    refused(
        "",
        "log(Foe.first(1, Foe::Bat) as i32);",
        "an enum has `len()`",
    );
    refused(
        "",
        "log(Foe.at(1.5, Foe::Bat) as i32);",
        "a position is a whole number",
    );
    refused(
        "",
        "log(Foe.at(1, Item::Key) as i32);",
        "expected `Foe`, found `Item`",
    );
    refused("", "log(Foe.at(1, 2) as i32);", "expected `Foe`");
}

/// Mistakes in an enum are reported where it is, and what uses it does not panic.
#[test]
fn broken_enums_are_no_trouble() {
    let many: String = (0..70000).map(|n| format!("N{n}, ")).collect();
    for names in ["", "A, A", &many] {
        let source = format!(
            "enum E {{ {names} }} let T: [u8; E] = [_: 1]; let mut u: [u8; E] = [0; E];
            on start {{ for e in E {{ u[e] = T[e]; }} log(E.len()); log(T[E.at(3, E.at(0, E::A))] as i32); }}"
        );
        assert!(try_compile(&source, Target::Pc).is_err());
    }
}
