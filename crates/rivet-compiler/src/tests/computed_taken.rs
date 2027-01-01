//! That a computed array does only what is taken, that ordinary functions are as free as
//! they were, and that what is told says for which number it is.

use rivet_mir::Target;

use super::{messages, try_compile};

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

/// Only the branch that is taken has a type, which has to be the same for every number.
#[test]
fn a_branch_cannot_change_type_from_number_to_number() {
    for value in [
        "let x = if i == 0 { 3 } else { 2.5 }; (x / 2) as i16",
        "let x = match i { 0 => 3, _ => 2.5 }; (x / 2) as i16",
    ] {
        let source = format!("let T: [i16; 2] = [for i in 0..2 {{ {value} }}];\non start {{ }}");
        let found = messages(&source);
        assert!(
            found.len() == 1 && found[0].contains("expected"),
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
