//! Calls that a console does without, and the sines that are made for it.

use rivet_mir::{Program, Target};

use super::{options, run, try_compile};
use crate::{Source, compile_debug};

fn on(target: Target, source: &str) -> Program {
    try_compile(source, target).unwrap_or_else(|problems| panic!("{problems:#?}"))
}

/// What a program logs on every kind of machine, and its functions on a console.
fn alike(source: &str) -> (Vec<i32>, Vec<String>) {
    let logs = |target| run(&on(target, source), 0, &[]).logs;
    let wanted = logs(Target::Pc);
    for target in [Target::MegaDrive, Target::Snes] {
        assert_eq!(logs(target), wanted, "{}", target.title());
    }
    let funcs = on(Target::Snes, source).funcs;
    (wanted, funcs.into_iter().map(|f| f.name).collect())
}

#[test]
fn a_function_that_is_an_expression_costs_no_call() {
    let (logs, functions) = alike(
        "let HARD: [bool; 3] = [false, true, true];
        let mut x: i16 = 5;
        fn hard(kind: u8) -> bool { kind < 3 && HARD[kind] }
        fn free(kind: u8) -> bool { !hard(kind) }
        fn scaled(a: i16) -> i16 { a * 3 + x }
        fn twice(a: i16) -> i16 { a + a }
        fn next(a: u8) -> u8 { a + 1 }
        on start {
            let mut kind: u8 = 1;
            log(hard(kind) as i32); log(free(kind) as i32); log(hard(9) as i32);
            // The value is of before the change, and the argument too.
            x = scaled(x); log(x as i32);
            let before = scaled(1); x = 100; log(before as i32);
            kind = next(kind); log(kind as i32); log(next(255) as i32); log(twice(4) as i32);
            for i in 0..3 as u8 { if free(i) { log(i as i32 + 50); } }
        }",
    );
    assert_eq!(logs, [1, 0, 0, 20, 23, 2, 0, 8, 50]);
    for name in ["hard", "free", "scaled", "twice", "next"] {
        assert!(!functions.iter().any(|f| f == name), "{name} is left");
    }
}

#[test]
fn an_argument_is_never_computed_twice() {
    let source = "fn twice(a: i32) -> i32 { a * a }
        on start { let mut x: i32 = 3; x += 1; log(twice(x / 3 + x % 3)); }";
    let (logs, functions) = alike(source);
    assert_eq!(logs, [4]);
    assert!(functions.iter().any(|f| f == "twice"));
}

/// The names of the functions that a program for a Super Nintendo has.
fn left(source: &str) -> Vec<String> {
    let funcs = on(Target::Snes, source).funcs;
    funcs.into_iter().map(|f| f.name).collect()
}

#[test]
fn what_is_called_often_is_copied_only_if_it_is_small() {
    let program = |times: usize| {
        format!(
            "let T: [u8; 4] = [1, 2, 3, 4]; let mut sum: i32 = 0;
            fn light(a: i16) -> i16 {{ a + 1 }}
            fn heavy(a: i32) -> i32 {{ (a >> 3) * (sum + 5) / (sum * sum + 9) }}
            fn mark(x: i16, y: i16) {{ front.put(x * 3 + 7 & 31, y * 5 + 9 & 15, (T[sum as u16 & 3]) as tile); }}
            on start {{ {} }}",
            "sum += heavy(sum) + light(3) as i32; mark(sum as i16, 2);".repeat(times)
        )
    };
    let names = ["light", "heavy", "mark"];
    let has = |left: &[String]| names.map(|name| left.iter().any(|f| f == name));
    assert_eq!(has(&left(&program(3))), [false, false, false]);
    assert_eq!(has(&left(&program(90))), [false, true, true]);
}

#[test]
fn a_value_is_computed_before_what_changes_it() {
    let (logs, _) = alike(
        "let mut a: [i16; 4] = [1, 2, 3, 4];
        let mut n: u16 = 0;
        fn at(i: u16) -> i16 { a[i] }
        fn count() -> u16 { n += 1; n }
        on start {
            let old = at(1);
            a[1] = 9;
            log(old as i32);
            // One read in a loop is many reads.
            let limit = at(2);
            while count() < limit as u16 { a[2] = 1; }
            log(n as i32);
            let first = at(0); let second = count();
            log(first as i32 * 10 + second as i32);
            a[at(0) as u16] = at(1) + at(3);
            log(a[1] as i32);
        }",
    );
    assert_eq!(logs, [2, 3, 14, 13]);
}

#[test]
fn a_debugger_can_stop_in_every_function() {
    let code = "fn next(a: u8) -> u8 { a + 1 } on start { log(next(4) as i32); }";
    let sources = [Source {
        name: "main.rv".into(),
        text: code.into(),
    }];
    let (program, _) = compile_debug(&sources, &super::Project, &options(Target::Snes))
        .unwrap_or_else(|problems| panic!("{problems:#?}"));
    assert!(program.funcs.iter().any(|f| f.name == "next"));
}

#[test]
fn sines_are_right_at_every_angle() {
    let sizes = [1, 3, 64, 127, 256, 20_000, -7];
    let logs = sizes.map(|size| {
        format!("log(sin_times(a, size({size})) as i32); log(cos_times(a, {size}) as i32);")
    });
    let source = format!(
        "fn size(n: i16) -> i16 {{ n }}
        on start {{ for i in 0..256 {{ let a = i as u8;
            log((sin(a) * 256.0) as i32); log((cos(a) * 256.0) as i32); {} }} }}",
        logs.concat()
    );
    let (found, _) = alike(&source);
    assert_eq!(found.len(), 256 * 16);
    for (angle, found) in found.chunks(16).enumerate() {
        let (sin, cos) = (angle as f64 / 256.0 * std::f64::consts::TAU).sin_cos();
        assert_eq!(found[0], (sin * 256.0).round() as i32, "{angle}");
        assert_eq!(found[1], (cos * 256.0).round() as i32, "{angle}");
        for (size, found) in sizes.iter().zip(found[2..].chunks(2)) {
            // The table is off by half of 1/256 at most, and the result by a half.
            let most = f64::from(*size).abs() / 512.0 + 0.5 + 1e-9;
            for (found, exact) in found.iter().zip([sin, cos]) {
                let off = f64::from(*found) - exact * f64::from(*size);
                assert!(off.abs() <= most, "{size} at {angle}: {found}");
            }
        }
    }
}
