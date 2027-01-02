//! Arrays that are a formula of their index, `[for i in 0..4 { i * 2 }]`.

use rivet_mir::Target;

use super::{logs, messages, try_compile};
use crate::warnings;

/// The tables and the first values of the globals of a program, as compiled.
fn data(source: &str, target: Target) -> String {
    let program = try_compile(source, target).unwrap_or_else(|problems| panic!("{problems:#?}"));
    format!("{:?}", (&program.globals, &program.tables, &program.funcs))
}

/// A computed array is the same program as the one with its elements typed out.
#[test]
fn a_formula_is_the_table_that_is_typed_out() {
    let computed = "let FLAGS: [u16; 16] = [for i in 0..16 { 1 << i }];
        let OVER: [fix; 5] = [for n in 0..5 { if n == 0 { 256.0 } else { 256.0 / n as fix } }];
        let FALL: [u8; 4] = [for d in 0..=3 { (32640 / (168 + d as i32)) as u8 }];";
    let typed = "let FLAGS: [u16; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096,
            8192, 16384, 32768];
        let OVER: [fix; 5] = [256.0, 256.0, 128.0, 85.33332824707031, 64.0];
        let FALL: [u8; 4] = [194, 193, 192, 190];";
    let body =
        "on start { for i in 0..4 { log(FLAGS[i] as i32 + OVER[i] as i32 + FALL[i] as i32); } }";
    for target in [Target::Pc, Target::MegaDrive, Target::Snes] {
        // The body comes first, so that its lines are the same in both.
        let with = |declarations: &str| data(&format!("{body}\n{declarations}"), target);
        assert_eq!(with(computed), with(typed));
    }
}

#[test]
fn it_works_wherever_an_array_is_known() {
    let declarations = "let BASE: [u8; 3] = [10, 20, 30];
        let SUM: [u8; 3] = [for i in 0..3 { let twice = BASE[i] * 2; twice + i as u8 }];
        let mut seen: [i16; 4] = [for i in -2..2 { i * i }];
        struct Block { x: i16, y: i16 = 7, home: [u8; 2] = [for i in 1..3 { i as u8 * 5 }] }
        let mut block = Block { x: 1 };
        struct Spot { x: i16, y: i16 }
        let SPOTS: [Spot; 3] = [for i in 0..3 { let x = 16 * i; Spot { x: x, y: x + 1 } }];
        let mut spots: [Spot; 2] = [for i in 5..7 { Spot { x: i } }];
        struct Path { at: [i16; 3] }
        let mut path = Path { at: [for i in 0..3 { i + 100 }] };";
    let body = "for i in 0..3 { log(SUM[i] as i32); }
        for i in 0..4 { log(seen[i] as i32); }
        log(block.home[0] as i32); log(block.home[1] as i32);
        for i in 0..3 { log(SPOTS[i].x as i32); log(SPOTS[i].y as i32); }
        log(spots[1].x as i32); log(path.at[2] as i32);";
    let wanted = [20, 41, 62, 4, 1, 0, 1, 5, 10, 0, 1, 16, 17, 32, 33, 6, 102];
    assert_eq!(logs(declarations, body), wanted);
}

/// `let`, `if` and `match` choose and name what an element is, also where what is not
/// taken would be a mistake.
#[test]
fn only_what_is_taken_counts() {
    let declarations = "enum Way { Up, Down }
        let DATA: [i16; 3] = [5, 6, 7];
        let WAYS: [Way; 4] = [for i in 0..4 { match i % 2 { 0 => Way::Up, _ => Way::Down } }];
        let BEFORE: [i16; 3] = [for i in 0..3 { if i > 0 { DATA[i - 1] } else { -1 } }];
        let SHARE: [i16; 3] = [for i in 0..3 { match i { 0 => 99, _ => 100 / i } }];
        let SAFE: [bool; 3] = [for i in 0..3 { i != 0 && 100 / i > 60 }];
        let OTHER: [bool; 3] = [for i in 0..3 { i == 0 || 100 / i > 60 }];
        let NESTED: [u16; 3] = [for i in 0..3 {
            if i == 0 { let one: u16 = 1; one } else { let two = 1000 / i as u16; two + 1 }
        }];
        let NAMES: [text; 2] = [for i in 0..2 { if i == 0 { \"a\" } else { \"bc\" } }];
        let VECS: [vec; 1] = [for i in 0..1 { i }];";
    let declarations =
        declarations.replace("\n        let VECS: [vec; 1] = [for i in 0..1 { i }];", "");
    let body = "for i in 0..4 { log(WAYS[i] as i32); }
        for i in 0..3 { log(BEFORE[i] as i32); log(SHARE[i] as i32); log(SAFE[i] as i32); log(OTHER[i] as i32); }
        for i in 0..3 { log(NESTED[i] as i32); }
        log(NAMES[1].len() as i32);";
    let wanted = [
        0, 1, 0, 1, -1, 99, 0, 1, 5, 100, 1, 1, 6, 50, 0, 0, 1, 1001, 501, 2,
    ];
    assert_eq!(logs(&declarations, body), wanted);
}

/// The type of the name is what a `for` loop would give it, and a constant that the
/// block reads does not see it.
#[test]
fn the_name_is_of_the_type_of_the_range() {
    let declarations = "let FROM: u8 = 200; let N: [u8; 2] = [for i in FROM..FROM + 2 { i }];
        let BIG: [i32; 2] = [for i in 0..2 { i as i32 * 100000 }];";
    assert_eq!(
        logs(declarations, "log(N[1] as i32); log(BIG[1]);"),
        [201, 100_000]
    );
    let found = messages(
        "let T: [i16; 2] = [for i in 0..2 { LATER }]; let LATER: i16 = i;
        on start { log(T[0] as i32); }",
    );
    assert!(found[0].contains("there is no `i` here"), "{found:?}");
}

#[test]
fn a_listed_sheet_can_be_named_in_a_formula() {
    let source = "let SHEET = tiles(\"a.png\"); let ALL: [tiles; 2] = [for i in 0..2 { SHEET }];
        on start { log(ALL[1].at(0) as i32); }";
    assert!(try_compile(source, Target::Pc).is_ok());
}

/// The only problem of a program: the line, the message and the help.
#[track_caller]
fn problem(source: &str) -> (usize, String, String) {
    let problems = try_compile(source, Target::Pc)
        .err()
        .unwrap_or_else(|| panic!("{source}"));
    let [problem] = &problems[..] else {
        panic!("{source}: {problems:#?}");
    };
    let start = problem.at.span().expect("in the source").start as usize;
    let line = source[..start].matches('\n').count() + 1;
    let help = problem.help.clone().unwrap_or_default();
    (line, problem.message.clone(), help)
}

#[track_caller]
fn refused(value: &str, ty: &str, wanted: &str) {
    let source = format!(
        "let mut g: i16 = 0;\nfn five() -> i16 {{ 5 }}\nlet T: {ty} =\n    {value};\n\
         on start {{ g = five(); log(T.len() as i32 + g as i32); }}"
    );
    let (line, message, help) = problem(&source);
    let all = format!("{message}\n{help}");
    assert!(all.contains(wanted), "`{wanted}` is not in: {all}");
    assert!(line == 3 || line == 4, "{value}: line {line}");
}

#[test]
fn a_wrong_range_is_an_error() {
    let eight = "[i16; 8]";
    refused(
        "[for i in 0..7 { i }]",
        eight,
        "expected 8 elements, found 7",
    );
    refused(
        "[for i in 0..=8 { i }]",
        eight,
        "expected 8 elements, found 9",
    );
    refused("[for i in 4..4 { i }]", eight, "the range has no numbers");
    refused("[for i in 8..0 { i }]", eight, "the range has no numbers");
    refused("[for i in 0..2000000000 { i }]", eight, "found 2000000000");
    refused(
        "[for i in -2000000000..=2000000000 { i }]",
        eight,
        "found 4000000001",
    );
    refused(
        "[for i in 0..g { i }]",
        eight,
        "known when the program is compiled",
    );
    refused(
        "[for i in 0..five() { i }]",
        eight,
        "known when the program is compiled",
    );
    refused(
        "[for i in 0.0..8.0 { i }]",
        eight,
        "a range counts whole numbers",
    );
}

#[test]
fn a_wrong_block_is_an_error() {
    let two = "[i16; 2]";
    refused("[for i in 0..2 { }]", two, "no value");
    refused(
        "[for i in 0..2 { g }]",
        two,
        "known when the program is compiled",
    );
    refused(
        "[for i in 0..2 { five() }]",
        two,
        "known when the program is compiled",
    );
    refused("[for i in 0..2 { g = i; i }]", two, "only `let`");
    refused("[for i in 0..2 { let mut a = i; a }]", two, "only `let`");
    refused("[for i in 0..2 { while true { } i }]", two, "only `let`");
    refused("[for i in 0..2 { i = 3; i }]", two, "only `let`");
    refused(
        "[for i in 0..2 { i + if true { i = 3; 1 } else { 2 } }]",
        two,
        "cannot change",
    );
    refused("[for i in 0..2 { return i; i }]", two, "only `let`");
    refused(
        "[for i in 0..2 { i + if true { return; } else { 2 } }]",
        two,
        "known when",
    );
    refused("[for i in 0..2 { break; i }]", two, "only `let`");
    refused(
        "[for i in 0..2 { true }]",
        two,
        "expected `i16`, found `bool`",
    );
    refused(
        "[for i in 0..2 { [for j in 0..2 { j }] }]",
        two,
        "an array can only be",
    );
    refused("[for i in 0..2 { [1, 2] }]", two, "an array can only be");
    refused("[for i in 0..2 { T[i] }]", two, "`T` is defined by itself");
    refused(
        "[for i in 0..2 { nothing }]",
        two,
        "there is no `nothing` here",
    );
    let lets: String = (0..65).map(|n| format!("let a{n} = i; ")).collect();
    refused(
        &format!("[for i in 0..2 {{ {lets} i }}]"),
        two,
        "more than 64 `let`s",
    );
}

#[test]
fn arithmetic_that_does_not_fit_is_an_error() {
    let four = "[i16; 4]";
    refused("[for i in 0..4 { 100 / i }]", four, "divides by zero");
    refused("[for i in 0..4 { 100 % (i - 3) }]", four, "divides by zero");
    refused(
        "[for i in 0..4 { (1.0 / i as fix) as i16 }]",
        four,
        "divides by zero",
    );
    refused(
        "[for i in 0..4 { i * 20000 }]",
        four,
        "does not fit in `i16`",
    );
    refused(
        "[for i in 0..4 { 32000 + i * 500 }]",
        four,
        "does not fit in `i16`",
    );
    refused(
        "[for i in 0..4 { -32000 - i * 500 }]",
        four,
        "does not fit in `i16`",
    );
    refused(
        "[for i in 0..4 { -(i - 32767 - 1) }]",
        four,
        "does not fit in `i16`",
    );
    refused(
        "[for i in 0..4 { 1 << (i + 12) }]",
        four,
        "does not fit in `i16`",
    );
    refused(
        "[for i in 0..4 { 1 << (i * 8) }]",
        four,
        "a shift of this type goes from 0 to 15",
    );
    refused(
        "[for i in 0..4 { (i * 100) as u8 as i16 }]",
        four,
        "does not fit in `u8`",
    );
    refused(
        "[for i in 0..4 { (i as fix * 20000.0) as i16 }]",
        four,
        "does not fit in `fix`",
    );
    refused(
        "[for i in 0..4 { let a = 100 / i; a }]",
        four,
        "divides by zero",
    );
    refused(
        "[for i in 0..4 { [1, 2][i] }]",
        four,
        "an array can only be",
    );
    refused("[for i in 0..4 { T2[i] }]", four, "there is no `T2`");
}

/// Reported once, and for the first number of the range where it goes wrong.
#[test]
fn a_mistake_says_for_which_number_it_came_about() {
    let (line, message, help) = problem(
        "let DATA: [u8; 2] = [1, 2];\nlet T: [u8; 100] = [for i in 0..100 {\n    DATA[i]\n}];\n\
         on start { log(T[0] as i32); }",
    );
    assert_eq!((line, help.as_str()), (3, "with `i` = 2"));
    assert!(message.contains("index 2 is out of range"), "{message}");
    let (_, message, _) = problem(
        "struct S { a: i16, b: i16 }\nlet T: [S; 50] = [for i in 0..50 { S { a: nothing, b: other } }];
         on start { log(T[0].a as i32); }".replacen("b: other", "b: 1", 1).as_str(),
    );
    assert!(message.contains("nothing"), "{message}");
}

#[test]
fn other_places_for_an_array_have_none() {
    let found = messages("let T = [for i in 0..4 { i }];\non start { }");
    assert!(found[0].contains("an array needs its type"), "{found:?}");
    let found = messages("on start { let a: i16 = [for i in 0..4 { i }]; log(a as i32); }");
    assert!(found[0].contains("an array can only be"), "{found:?}");
    let found = messages(
        "enum E { A, B } let T: [i16; E] = [for i in 0..2 { i }];\non start { log(T[E::A] as i32); }",
    );
    assert!(found[0].contains("name each value"), "{found:?}");
    let found = messages("let T: [i16; 2] = [for i in Foe { 1 }];\non start { log(T[0] as i32); }");
    assert!(found[0].contains("expected `..`"), "{found:?}");
}

#[test]
fn the_largest_array_can_be_computed() {
    let source = "let T: [u16; 16384] = [for i in 0..16384 { i as u16 * 2 }];";
    assert_eq!(logs(source, "log(T[16383] as i32);"), [32766]);
}

/// Any number of lines can ask for the largest array, so all share one limit.
#[test]
fn the_work_of_all_computed_arrays_is_limited() {
    let tables: String = (0..200)
        .map(|n| format!("let T{n}: [i16; 16384] = [for i in 0..16384 {{ (i & 1) + (i & 2) + (i & 4) + (i & 8) + (i & 16) + (i & 32) + (i & 64) + (i & 128) + (i & 256) }}];\n"))
        .collect();
    let found = messages(&format!("{tables}on start {{ log(T0[0] as i32); }}"));
    let limit = "take more than";
    assert_eq!(found.iter().filter(|m| m.contains(limit)).count(), 1);
    assert_eq!(found.len(), 1, "{found:?}");
    // Patterns are work too, and so are the fields of structs.
    let arms: String = (0..500).map(|n| format!("{n} => 0, ")).collect();
    let tables: String = (0..20)
        .map(|n| {
            format!(
                "let T{n}: [i16; 16384] = [for i in 0..16384 {{ match i {{ {arms} _ => 1 }} }}];\n"
            )
        })
        .collect();
    let found = messages(&format!("{tables}on start {{ log(T0[0] as i32); }}"));
    assert!(found.len() == 1 && found[0].contains(limit), "{found:?}");
}

#[test]
fn only_an_unused_let_is_warned_of() {
    let source = "let DATA: [u8; 2] = [1, 2];
        let T: [u8; 2] = [for i in 0..2 { let a = DATA[i]; let b = 1; a }];
        let U: [u8; 3] = [for i in 0..3 { 4 }];
        on start { log(T[0] as i32 + U[0] as i32); }";
    let sources = [crate::Source {
        name: "main.rv".into(),
        text: source.into(),
    }];
    let found =
        warnings(&sources, 1, &super::Project, &super::options(Target::Pc)).expect("it is fine");
    let found: Vec<_> = found.unused.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(found, ["nothing uses the variable `b`"]);
}

#[test]
fn a_chain_of_computed_arrays_is_limited() {
    let chain: String = (0..100)
        .map(|n| {
            format!(
                "let A{n}: [i16; 1] = [for i in 0..1 {{ A{}[i] }}];\n",
                n + 1
            )
        })
        .collect();
    let found = messages(&format!("{chain}let A100: [i16; 1] = [1];\non start {{ }}"));
    assert!(found[0].contains("too many constants"), "{found:?}");
}
