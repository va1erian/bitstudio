//! What is at or beyond a limit, and the small things a review found there.

use rivet_mir::{Program, Target};

use super::{logs, messages, try_compile, try_sounds};

/// The line of `source` at which its only problem is, and its message.
#[track_caller]
fn at_line(source: &str) -> (usize, String) {
    let problems = try_compile(source, Target::Pc).expect_err("it has a problem");
    assert_eq!(problems.len(), 1, "{problems:?}");
    let line = source[..problems[0].at.span().unwrap().start as usize]
        .lines()
        .count();
    (line, problems[0].message.clone())
}

/// The compiler's own functions count too, so that the program's are too many
/// before there are as many of them as the limit.
#[test]
fn too_many_functions_are_an_error_and_no_panic() {
    for count in [8071, 8192, 8300] {
        let source: String = (0..count).map(|i| format!("fn f{i}() {{ }}\n")).collect();
        let found = messages(&source);
        assert!(found[0].contains("at most 8192 functions"), "{found:?}");
    }
}

#[test]
fn an_arm_with_a_block_ends_there() {
    let declarations = "let mut a: i16 = -1;";
    let body = "match a { 1 => { log(1); } -1 => { log(2); } _ => {} }
        a = 1; match a { 1 => { log(3); } -1 => { log(4); } _ => {} }
        log(match a { 1 => { 5 as i32 } -1 => { 6 } _ => 7, });";
    assert_eq!(logs(declarations, body), [2, 3, 5]);
}

/// Whether the number is anywhere in what was compiled.
fn holds(program: &Program, number: i32) -> bool {
    format!("{:?}", program.funcs).contains(&format!("Const({number}, "))
}

#[test]
fn a_constant_on_the_right_decides_and_and_or() {
    let source = |test: &str| {
        format!(
            "let mut x: bool = true; let mut t: [bool; 2] = [true; 2]; let mut i: u8 = 0;
            on start {{ if {test} {{ log(12345); }} }}"
        )
    };
    let compiled = |test: &str, target| try_compile(&source(test), target).expect(test);
    for target in [Target::MegaDrive, Target::Snes] {
        for test in ["x && target.pc", "t[i] && target.pc", "target.pc && x"] {
            assert!(!holds(&compiled(test, target), 12345), "{test}");
        }
        // As if the program had said so itself.
        let start = |test| format!("{:?}", compiled(test, target).funcs.last());
        assert_eq!(start("x || !target.pc"), start("true"));
    }
    // The PC still checks the index, so there the array is still read.
    let program = compiled("t[i] && target.megadrive", Target::Pc);
    assert!(format!("{:?}", program.funcs).contains("Elem("));
    assert!(!holds(
        &compiled("x && target.megadrive", Target::Pc),
        12345
    ));
}

/// A chain of `length` calls, with the callers first or the callees first.
fn chain(length: usize, callers_first: bool) -> String {
    let mut functions: Vec<String> = (0..length)
        .map(|i| format!("fn f{i}() {{ f{}(); }}\n", i + 1))
        .collect();
    functions.push(format!("fn f{length}() {{ }}\n"));
    if !callers_first {
        functions.reverse();
    }
    functions.concat() + "on start { f0(); }"
}

#[test]
fn how_deep_calls_go_does_not_depend_on_the_order() {
    for callers_first in [true, false] {
        let found = messages(&chain(300, callers_first));
        assert!(found[0].contains("in a row"), "{callers_first}: {found:?}");
        assert!(try_compile(&chain(100, callers_first), Target::Pc).is_ok());
    }
    // The longest chain that is accepted is the same one.
    let longest = |callers_first| {
        let fits = |n: &usize| try_compile(&chain(*n, callers_first), Target::Pc).is_ok();
        (100..140).take_while(fits).last()
    };
    assert_eq!(longest(true), longest(false));
}

#[test]
fn a_table_that_is_too_large_is_reported_at_its_declaration() {
    let source = "let SMALL: [i32; 2] = [1, 2];\n\nlet BIG: [i32; 9000] = [0; 9000];\n\
        on start { log(SMALL[0] + BIG[0]); }";
    let (line, message) = at_line(source);
    assert_eq!(line, 3, "{message}");
    assert!(message.contains("BIG"), "{message}");
}

#[test]
fn a_pool_that_is_too_large_is_reported_where_it_crossed_the_limit() {
    let notes = vec!["C4"; 1024].join(" ");
    let sounds: String = (0..40)
        .map(|i| format!("sound S{i} {{ notes: \"{notes}\" }}\n"))
        .collect();
    let problems = try_sounds(&sounds, "", Target::Pc).expect_err("too large");
    assert_eq!(problems.len(), 1, "{problems:?}");
    let span = problems[0].at.span().unwrap();
    assert_eq!(span.file, 1);
    // 32 KiB hold the step before the first sound and those of 31 sounds.
    let name = &sounds[span.start as usize..span.end as usize];
    assert_eq!(name, "S31", "{problems:?}");
}

/// The chain may end in the library, whose lines are not the program's.
#[test]
fn a_chain_that_is_too_long_is_reported_in_the_program() {
    let mut source: String = (0..125)
        .map(|i| format!("fn f{i}() {{ f{}(); }}\n", i + 1))
        .collect();
    source += "fn f125() { front.text(2, 2, \"A\"); }\non start { f0(); }";
    let problems = try_compile(&source, Target::Pc).expect_err("too deep");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].at.span().unwrap().file, 0, "{problems:?}");
}

#[test]
fn what_follows_an_arms_block_is_not_part_of_it() {
    let found = messages("fn f() { let x = match 1 { 1 => { 5 } + 1, _ => 0 }; }");
    assert!(found[0].contains("expected a value"), "{found:?}");
    let body = "let v: i32 = match 1 { 1 => ({ 5 }) + 1, _ => 0 }; log(v);";
    assert_eq!(logs("", body), [6]);
}
