//! `vec`: what can be done with one, and everywhere that one can be.

use std::f64::consts::TAU;

use rivet_mir::Target;

use super::{run, try_compile};

const SHOW: &str = "fn show(v: vec) { log((v.x * 100.0) as i32); log((v.y * 100.0) as i32);
    log((v.z * 100.0) as i32); }";

/// What a program logs, in hundredths for each `show(v)`.
#[track_caller]
fn logs(source: &str) -> Vec<i32> {
    let source = format!("{SHOW}\n{source}");
    let program = try_compile(&source, Target::Ps1).unwrap_or_else(|p| panic!("{p:#?}"));
    run(&program, 0, &[]).logs
}

#[track_caller]
fn shown(body: &str) -> Vec<i32> {
    logs(&format!("on start {{ {body} }}"))
}

/// The first problem of a function's body.
#[track_caller]
fn problem(body: &str) -> String {
    let source = format!("fn f() {{ {body} }}");
    let problems = try_compile(&source, Target::Ps1).expect_err(body);
    problems[0].message.clone()
}

#[test]
fn numbers_of_a_vec_are_apart() {
    let v = "let mut v = vec(1.0, 2.0, 3.0); let w = vec(0.5, -1.0, 4.0);";
    for (does, wanted) in [
        ("show(v + w);", [150, 100, 700]),
        ("show(v - w);", [50, 300, -100]),
        ("show(v * 2.5);", [250, 500, 750]),
        ("show(v * 2);", [200, 400, 600]),
        ("show(-w);", [-50, 100, -400]),
        ("v += w; show(v);", [150, 100, 700]),
        ("v -= w; show(v);", [50, 300, -100]),
        ("v *= 0.5; show(v);", [50, 100, 150]),
        ("v.y = 9.0; v.z += v.x; show(v);", [100, 900, 400]),
        ("v = vec(v.z, v.x, v.y); show(v);", [300, 100, 200]),
        ("v = v.cross(w) + v; show(v);", [1200, -50, 100]),
        (
            "log(v.dot(w) as i32); log((v == w) as i32); log((v != w) as i32);",
            [10, 0, 1],
        ),
    ] {
        assert_eq!(shown(&format!("{v} {does}")), wanted, "{does}");
    }
}

#[test]
fn a_vec_is_equal_only_if_all_numbers_are() {
    for (other, same) in [
        ("vec(1.0, 2.0, 3.0)", 1),
        ("vec(9.0, 2.0, 3.0)", 0),
        ("vec(1.0, 9.0, 3.0)", 0),
        ("vec(1.0, 2.0, 9.0)", 0),
    ] {
        // Once when it is run, and once when it is compiled.
        let source = format!(
            "let mut a = vec(1.0, 2.0, 3.0); let B = vec(1.0, 2.0, 3.0) == {other};
             on start {{ log((a == {other}) as i32); log((a != {other}) as i32); log(B as i32); }}"
        );
        assert_eq!(logs(&source), [same, 1 - same, same], "{other}");
    }
}

#[test]
fn a_vec_is_a_value_like_others() {
    let source = "
        let UP = vec(0.0, 1.0, 0.0);
        let TWICE = UP * 2.0 + vec(UP.y, 0.0, 0.0);
        let WAY: [vec; 3] = [vec(1.0, 2.0, 3.0), UP, TWICE];
        struct Body { at: vec = UP, speed: vec, mass: u8 }
        struct Game { goal: vec = vec(7.0, 8.0, 9.0), marks: [vec; 2] }
        let mut game = Game { };
        let mut here: vec = vec(4.0, 5.0, 6.0);
        let mut trail: [vec; 3] = [UP; 3];
        fn moved(by: vec, n: i16);
        on moved(by, n) { show(by * (n as fix)); }
        fn half(v: vec, n: u8) -> vec { if n == 0 { return v; } v * 0.5 }
        fn swapped(v: vec) -> vec { vec(v.y, v.x, v.z) }
        on start {
            for n in 0..3 { show(WAY[n]); }
            show(TWICE);
            here.y -= 1.0;
            show(half(here, 1));
            show(half(swapped(here), 0) + swapped(half(here, 1)));
            trail[1] = here;
            trail[2].z = WAY[2].y;
            for n in 0..3 { show(trail[n]); }
            game.marks[1] = game.goal;
            game.goal.x = 1.0;
            show(game.marks[1] - game.goal);
            moved(here, 3);
            let e = spawn(Body { speed: vec(1.0, 0.0, 0.0) });
            for (b: mut Body) { b.at += b.speed; b.at.z = 5.0; }
            show(e[Body].at);
            e[Body].at.x = 0.25;
            show(e[Body].at);
            show(if here.x > 3.0 { here } else { UP });
        }";
    let wanted = [
        [100, 200, 300],
        [0, 100, 0],
        [100, 200, 0],
        [100, 200, 0],
        [200, 200, 300],
        [600, 600, 900],
        [0, 100, 0],
        [400, 400, 600],
        [0, 100, 200],
        [600, 0, 0],
        [1200, 1200, 1800],
        [100, 100, 500],
        [25, 100, 500],
        [400, 400, 600],
    ];
    assert_eq!(logs(source), wanted.as_flattened());
}

#[test]
fn an_index_with_an_effect_is_worked_out_once() {
    let source = "let mut n: u16 = 0; let mut all: [vec; 3] = [vec(1.0, 1.0, 1.0); 3];
        fn next() -> u16 { n += 1; n }
        on start { all[next()] = vec(2.0, 3.0, 4.0); all[next()] *= 5.0; all[next() - 3].y = 0.0;
            for i in 0..3 { show(all[i]); } }";
    let wanted = [100, 0, 100, 200, 300, 400, 500, 500, 500];
    assert_eq!(logs(source), wanted);
}

#[test]
fn a_value_saved_before_a_call_is_the_old_one() {
    let source = "let mut v = vec(1.0, 2.0, 3.0);
        fn change() -> vec { v = vec(9.0, 9.0, 9.0); vec(1.0, 1.0, 1.0) }
        on start { show(v + change()); show(v); }";
    assert_eq!(logs(source), [200, 300, 400, 900, 900, 900]);
}

/// A length is right to one part in 4000 and to the smallest step of a `fix`.
#[test]
fn lengths_are_right_at_every_size() {
    let sizes = [0.01, 0.4, 1.0, 9.7, 180.0, 4000.0, 18000.0];
    let ways = [[1.0, 0.0, 0.0], [0.3, -0.9, 0.5], [-1.0, 1.0, 1.0]];
    let sizes = sizes.map(|size| ways.map(|way: [f64; 3]| way.map(|part| part * size)));
    for way in sizes.as_flattened() {
        let [x, y, z] = way.map(|part| (part * 65536.0).round() / 65536.0);
        let source = format!(
            "on start {{ let v = vec({x:.16}, {y:.16}, {z:.16});
                log((v.length() * 0.5) as i32); log((v.length() * 256.0) as i32 & 0x7FFFFF);
                let n = v.normal() * 256.0; log((n.x * 16.0) as i32); log((n.y * 16.0) as i32);
                log((n.z * 16.0) as i32); }}"
        );
        let found = logs(&source);
        let length = (x * x + y * y + z * z).sqrt();
        let near = |found: i32, wanted: f64, allowed: f64| {
            let off = (f64::from(found) - wanted).abs();
            assert!(off <= allowed, "{off} off for {x} {y} {z}: {found}");
        };
        near(found[0], length / 2.0, 1.0 + length / 8000.0);
        if length < 100.0 {
            near(found[1], length * 256.0, 1.0 + length / 16.0);
        }
        // What a `fix` cannot hold is lost before.
        for (found, part) in found[2..].iter().zip([x, y, z]) {
            near(*found, part / length * 4096.0, 4.0);
        }
    }
    assert_eq!(
        shown("show(vec(0.0, 0.0, 0.0).normal()); log(vec(0.0, 0.0, 0.0).length() as i32);"),
        [0; 4]
    );
}

#[test]
fn a_way_has_its_yaw_and_pitch() {
    for n in 0..24 {
        let yaw = f64::from(n) / 24.0 * TAU;
        let pitch = f64::from(n - 12) / 50.0 * TAU;
        let way = [
            yaw.sin() * pitch.cos(),
            -pitch.sin(),
            yaw.cos() * pitch.cos(),
        ];
        let [x, y, z] = way.map(|part| part * 7.0);
        let found = shown(&format!(
            "let v = vec({x:.6}, {y:.6}, {z:.6}); log(v.yaw() as i32); log(v.pitch() as i32);"
        ));
        for (found, wanted) in found.into_iter().zip([yaw, pitch]) {
            let off = found - (wanted / TAU * 65536.0).round() as i32;
            let off = i32::from(off as u16 as i16);
            assert!(off.abs() <= 12, "{off} off for {n}");
        }
    }
    assert_eq!(
        shown("show(vec(0.0, 2.0, 1.0).turned(16384)); show(vec(1.0, 0.0, 0.0).turned(16384));"),
        [100, 200, 0, 0, 0, -100]
    );
    let straight = "log(vec(0.0, 3.0, 0.0).yaw() as i32); log(vec(0.0, 3.0, 0.0).pitch() as i32);
        log(vec(0.0, 0.0, 0.0).pitch() as i32);";
    let found = shown(straight);
    assert!((found[1] - 49152).abs() <= 12, "{found:?}");
    assert_eq!((found[0], found[2]), (0, 0));
}

#[test]
fn what_cannot_be_done_with_a_vec_is_reported() {
    for (body, message) in [
        ("let v = vec(1.0, 2.0);", "`vec` takes 3 values, not 2"),
        (
            "let v = vec(1.0, 2.0, true);",
            "expected `fix`, found `bool`",
        ),
        (
            "let v = vec(1.0, 2.0, 3.0) / 2.0;",
            "this operator does not apply to `vec`",
        ),
        (
            "let v = 2.0 * vec(1.0, 2.0, 3.0);",
            "a `vec` is multiplied from the left",
        ),
        (
            "let v = vec(1.0, 2.0, 3.0) + 2.0;",
            "expected `vec`, found `fix`",
        ),
        (
            "let v = vec(1.0, 2.0, 3.0); log(v.w as i32);",
            "`vec` has no field `w`",
        ),
        (
            "let v = vec(1.0, 2.0, 3.0); v.x = 1.0;",
            "`v` cannot change",
        ),
        ("vec(1.0, 2.0, 3.0).x = 1.0;", "this cannot be assigned"),
        (
            "let mut v = vec(1.0, 2.0, 3.0); v.w = 1.0;",
            "this cannot be assigned",
        ),
        (
            "match vec(1.0, 2.0, 3.0) { _ => {} }",
            "a `vec` cannot be matched; use `if`",
        ),
        (
            "log(vec(1.0, 2.0, 3.0).size());",
            "`vec` has no method `size`",
        ),
    ] {
        assert_eq!(problem(body), message, "{body}");
    }
    for body in [
        "log(vec(1.0, 2.0, 3.0) as i32);",
        "let v = 3 as vec;",
        "let b = vec(1.0, 2.0, 3.0) < vec(1.0, 2.0, 3.0);",
        "let b = !vec(1.0, 2.0, 3.0);",
    ] {
        assert!(!problem(body).is_empty());
    }
}

#[test]
fn a_constant_vec_is_known_early() {
    let source = "let V = vec(3.0, 4.0, 0.0).length(); fn f() { log(V as i32); }";
    let problems = try_compile(source, Target::Ps1).expect_err("a call");
    let message = "this must be known when the program is compiled";
    assert_eq!(problems[0].message, message);
}

#[test]
fn a_2d_project_may_use_the_name() {
    let source = "fn vec(x: i32) -> i32 { x + 1 } on start { log(vec(2)); }";
    let program = try_compile(source, Target::Snes).expect("the name is free");
    assert_eq!(run(&program, 0, &[]).logs, [3]);
}
