//! That a computed array does only what is taken, that ordinary functions are as free as
//! they were, and that what is told says for which number it is.

use rivet_mir::Target;

use super::{logs, messages, try_compile};

/// The tables and the lines of the picture of a program, as compiled.
fn data(declarations: &str, target: Target) -> String {
    let source = format!(
        "on start {{ back.wave(0, 9, T[0], 1); }}\nfn a() {{}} fn b() {{}}\n{declarations}"
    );
    let program = try_compile(&source, target).unwrap_or_else(|problems| panic!("{problems:#?}"));
    format!("{:?} {:?}", program.tables, program.assets.lines)
}

/// What is not taken adds nothing to the program: no lines, no text and no script.
#[test]
fn a_branch_that_is_not_taken_is_not_in_the_program() {
    let waves = "let T: [wave; 40] = [for i in 0..40 {
            if i < 99 { wave(1, 32) } else { wave(2, 900 + i) }
        }];
        let Z: wave = wave(5, 1000);";
    let typed = "let T: [wave; 40] = [wave(1, 32); 40];\nlet Z: wave = wave(5, 1000);";
    for target in [Target::Pc, Target::MegaDrive, Target::Snes] {
        assert_eq!(data(waves, target), data(typed, target));
    }
    let more = "let T: [wave; 2] = [for i in 0..2 {
            let s: text = if i < 9 { \"a\" } else { \"never\" };
            let r: script = match i { 5 => b, _ => a };
            if i > 9 && \"nor\".len() > 0 { wave(9, 99) } else { wave(1, 32) }
        }];";
    let typed = "let T: [wave; 2] = [for i in 0..2 {
            let s: text = \"a\"; let r: script = a; wave(1, 32) }];";
    assert_eq!(data(more, Target::Pc), data(typed, Target::Pc));
}

#[test]
fn a_pattern_that_is_not_reached_is_not_worked_out() {
    for value in [
        "match i { 0 => 7, (4 / i) => 1, _ => 2 }",
        "match i { 0 | (4 / i) => 1, _ => 2 }",
        "match i { 0 => 7, (4 / i)..=9 => 1, _ => 2 }",
        "match i { -5..=-1 => 7, 2..=(4 / (i - 1)) => 1, _ => 2 }",
        "match i == 0 { true => 1, (4 / i > 9) => 2, false => 3 }",
        "if i == 0 || 4 / i > 1 { 1 } else { 0 }",
    ] {
        let source = format!("let T: [i16; 3] = [for i in 0..3 {{ {value} }}];\non start {{ }}");
        if let Err(problems) = try_compile(&source, Target::Pc) {
            panic!("{value}: {problems:#?}");
        }
    }
    for value in [
        "match i { (4 / i) => 1, _ => 2 }",
        "match i == 0 { false => 1, (4 / i > 9) => 2, true => 3 }",
    ] {
        let source = format!("let T: [i16; 3] = [for i in 0..3 {{ {value} }}];\non start {{ }}");
        let found = messages(&source);
        assert!(
            found.len() == 1 && found[0].contains("by zero"),
            "{value}: {found:?}"
        );
    }
}

/// An `if` or a block is a constant in a function wherever it was one before.
#[test]
fn an_ordinary_function_can_choose_a_constant() {
    let source = "let DAY: bool = true;
        on start {
            let c = color(if DAY { 200 } else { 100 }, { 0 }, { let unused = 1; 0 });
            screen.backdrop(c);
            back.wave(0, 9, wave(if DAY { 1 } else { 2 }, { 32 }), 1);
            screen.spotlight(spotlight(if DAY { 1 } else { 2 }, { 32 }), 1, 1);
            screen.gradient(gradient(if DAY { 0 } else { 2 }, if DAY { color(0, 0, 0) } else { color(1, 1, 1) }), 0);
            let x = 3;
            log(match x { (if true { 3 } else { 4 }) => 1, 5..={ 6 } => 2, _ => 0 });
        }";
    // `if` as the colour of a gradient never was one to mix.
    let source = source.replace(
        "if DAY { color(0, 0, 0) } else { color(1, 1, 1) }",
        "color(0, 0, 0)",
    );
    for target in [Target::Pc, Target::Snes] {
        if let Err(problems) = try_compile(&source, target) {
            panic!("{problems:#?}");
        }
    }
}

#[test]
fn a_cast_of_what_is_no_number_is_exact() {
    for value in [
        "color(255, 255, 255) as u8",
        "(A.at(i) + 300) as u8",
        "Way.at(i, Way::Up) as u8 as i16 + (color(255, 255, 255) as u8) as i16",
    ] {
        let source = format!(
            "enum Way {{ Up, Down }}\nlet A = tiles(\"a.png\");
            let T: [i16; 2] = [for i in 0..2 {{ ({value}) as i16 }}];\non start {{ }}"
        );
        let found = messages(&source);
        assert!(
            found.len() == 1 && found[0].contains("does not fit"),
            "{value}: {found:?}"
        );
    }
}

#[test]
fn an_overflow_says_for_which_number() {
    let source = "let T: [u8; 9] = [for i in 0..9 { i as u8 * 50 }];\non start { }";
    let problems = try_compile(source, Target::Pc).expect_err("it does not fit");
    let help = problems[0].help.clone().unwrap_or_default();
    assert!(
        help.contains("with `i` = 6") && help.contains("larger type"),
        "{help}"
    );
}

/// What nothing uses, by what a program is told about it.
fn unused(source: &str, target: Target) -> Vec<String> {
    let sources = [crate::Source {
        name: "main.rv".into(),
        text: source.into(),
    }];
    let found = crate::warnings(&sources, 1, &super::Project, &super::options(target));
    let found = found.unwrap_or_else(|problems| panic!("{source}: {problems:#?}"));
    found.unused.into_iter().map(|d| d.message).collect()
}

/// A branch for another machine names what it needs there.
#[test]
fn what_a_branch_names_is_used_whether_it_is_taken_or_not() {
    let tables = "let W: [u8; 2] = [1, 2]; let N: [u8; 2] = [3, 4];";
    for element in [
        "if target.snes { W[i] } else { N[i] }",
        "let a = i as u8; if target.snes { a + N[0] + W[0] } else { 7 }",
        "if target.snes && W[i] > N[i] { 1 } else { 0 }",
        "if target.pc || W[i] > N[i] { 1 } else { 0 }",
        "match i { 0 | 1 => 1, 5 => W[0] + N[0], _ => 2 }",
        "match i { 0 | 1 => 1, (W[0] + N[0]) => 3, _ => 2 }",
        "if target.snes { let b = W[0]; { let c = b + N[0]; c } } else { 7 }",
        "let N = i as u8; if target.snes { N + W[0] } else { N }",
    ] {
        let tables = match element.starts_with("let N") {
            true => "let W: [u8; 2] = [1, 2];",
            false => tables,
        };
        let source = format!(
            "{tables}\nlet T: [u8; 2] = [for i in 0..2 {{ {element} }}];\non start {{ log(T[0] as i32); }}"
        );
        for target in [Target::Pc, Target::Snes] {
            assert_eq!(unused(&source, target), [""; 0], "{element}");
        }
    }
    // A name that the block gives is not the constant that it hides, and a `let` that no
    // branch reads is still one that nothing uses.
    let source = "let N: [u8; 2] = [3, 4];
        let T: [u8; 2] = [for i in 0..2 { let N = i as u8; if target.snes { let lost = 1; N } else { N } }];
        on start { log(T[0] as i32); }";
    for target in [Target::Pc, Target::Snes] {
        let wanted = [
            "nothing uses the constant `N`",
            "nothing uses the variable `lost`",
        ];
        assert_eq!(unused(source, target), wanted);
    }
}

/// The elements of a computed array are those that a function gives for the same formula.
#[test]
fn a_branch_that_is_only_a_number_takes_the_type_that_a_function_gives_it() {
    let tables = "let D: [u8; 3] = [5, 6, 7];
        let E: [i32; 3] = [1, 2, 300000];
        let F: [fix; 3] = [1.5, 2.5, 3.5];
        struct P { x: u8 } let S: [P; 3] = [P { x: 9 }, P { x: 10 }, P { x: 11 }];";
    for (ty, element) in [
        ("u8", "let p = if i == 0 { 0 } else { D[i - 1] }; p + 1"),
        ("bool", "(if i == 0 { 0 } else { E[i] }) > 2"),
        ("i32", "let x = if i == 0 { 0 } else { 70000 }; x"),
        ("i32", "let x = if i == 0 { 3 } else { 70000 }; x * 2"),
        ("fix", "let x = if i == 0 { 3 } else { 2.5 }; x / 2"),
        ("fix", "let x = if i == 0 { 2.5 } else { 3 }; x / 2"),
        (
            "u8",
            "let x = if i == 0 { 200 } else if i == 1 { 1 } else { D[i] }; x + 50",
        ),
        (
            "u16",
            "let x = match i { 0 => 40000, _ => i as u16 }; x + 1",
        ),
        (
            "u8",
            "let x = match i { 0 => 1, 1 => 1 + 1, _ => { let q = D[i]; q * 2 } }; x",
        ),
        ("u8", "let x = if i == 0 { 1 + 2 } else { D[i].max(4) }; x"),
        ("u8", "let x = if i == 0 { 4 } else { S[i].x }; x + 1"),
        ("fix", "let x = if i == 0 { 4 } else { F[i] * 2.0 }; x / 3"),
        ("i32", "let x = if i == 0 { 0 } else { -70000 }; x"),
        ("i16", "let x = if i == 0 { 3 } else { -32768 }; x"),
        (
            "u8",
            "let x = if i == 0 { 0 } else { let q: u8 = 7; { let r = q; r } }; x + 1",
        ),
    ] {
        let declarations = format!(
            "{tables}\nlet T: [{ty}; 3] = [for i in 0..3 {{ {element} }}];
            fn f(i: i16) -> {ty} {{ {element} }}"
        );
        let body = "for i in 0..3 { log((T[i] == f(i)) as i32); }";
        assert_eq!(logs(&declarations, body), [1, 1, 1], "{element}");
    }
}

/// Where the syntax does not tell a type and the branches differ, the help says what to do.
#[test]
fn branches_that_differ_are_told_to_name_their_type() {
    let source = "let D: [u8; 2] = [5, 6];
        let T: [u8; 2] = [for i in 0..2 { let p = if i == 0 { D[0] } else { i }; p }];
        on start { }";
    let problems = try_compile(source, Target::Pc).expect_err("they differ");
    let help = problems[0].help.clone().unwrap_or_default();
    assert!(help.contains("let p: u8 = .."), "{problems:#?}");
}

/// The type of a constant is written at it, so none is worked out to find a type.
#[test]
fn a_branch_that_is_not_taken_may_name_what_needs_the_array() {
    let declarations = "struct P { x: u8 }
        let A: [u8; 2] = [for i in 0..2 { let p = if target.pc { 5 } else { B[i] }; p }];
        let B: [u8; 2] = [for i in 0..2 { A[i] + 1 }];
        let C: [u8; 2] = [for i in 0..2 { let p = if target.pc { 7 } else { S[i].x }; p }];
        let S: [P; 2] = [for i in 0..2 { P { x: C[i] + 1 } }];";
    let body = "log(A[1] as i32); log(B[1] as i32); log(C[1] as i32); log(S[1].x as i32);";
    assert_eq!(logs(declarations, body), [5, 6, 7, 8]);
}
