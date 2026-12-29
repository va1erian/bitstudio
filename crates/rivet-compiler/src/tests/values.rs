//! Expressions, statements and functions.

use super::{logs, messages};

#[test]
fn whole_numbers_take_the_type_they_meet() {
    let body = "let a: fix = 3; log((a * 2 + 1) as i32); log((1.5 * 2.0) as i32);
        let b: u8 = 250; log((b + 10) as i32); let c = 40000; log(c); log((-7 / 2) as i32);";
    assert_eq!(logs("", body), [7, 3, 4, 40000, -3]);
}

#[test]
fn conversions_round_down() {
    let body = "let a = -1.5; log(a as i32); log((a * -2.0) as i32); log((3 as fix * 0.5) as i32);
        log((-1 as i16) as u8 as i32); log(true as i32);";
    assert_eq!(logs("", body), [-2, 3, 1, 255, 1]);
}

#[test]
fn operands_keep_their_value_when_later_ones_have_effects() {
    let declarations = "let mut n: i32 = 1;
        fn bump() -> i32 { n = n * 10; n }
        fn pair(a: i32, b: i32, c: i32) { log(a); log(b); log(c); }";
    let body = "log(n + bump()); log(bump() - bump()); pair(n, bump(), n);
        let x = { let t = bump(); t } + { let u = bump(); u } ; log(x);";
    assert_eq!(
        logs(declarations, body),
        [11, 100 - 1000, 1000, 10_000, 10_000, 100_000 + 1_000_000]
    );
}

#[test]
fn an_index_is_what_it_was_before_the_value() {
    let declarations = "let mut a: [i32; 4] = [1, 2, 3, 4]; let mut at: u16 = 0;
        fn next() -> i32 { at += 1; 10 }";
    let body = "a[at] = next(); a[at] += next(); a[at + 1] *= a[at];
        let mut i: u16 = 1; a[i] = { i = 0; 7 };
        for k in 0..4 { log(a[k]); }";
    assert_eq!(logs(declarations, body), [10, 7, 3, 12]);
}

#[test]
fn logic_stops_early() {
    let declarations = "fn seen(n: i32, r: bool) -> bool { log(n); r }";
    let body = "if seen(1, false) && seen(2, true) { log(9); }
        if seen(3, true) || seen(4, true) { log(5); }
        let mut i = 0; while i < 3 && seen(6, true) { i += 1; }";
    assert_eq!(logs(declarations, body), [1, 3, 5, 6, 6, 6]);
}

#[test]
fn blocks_ifs_and_matches_are_values() {
    let declarations = "enum E { A, B, C }
        fn name(e: E) -> i32 { match e { E::A => 1, E::B | E::C => { if e == E::B { 2 } else { 3 } } } }
        fn size(n: i32) -> i32 { match n { ..0 => 0, _ => 0 } }";
    let declarations = declarations.replace(
        "match n { ..0 => 0, _ => 0 }",
        "match n { -5..=-1 => 10, 0 => 20, 1..=9 | 11 => 30, _ => return 40 }",
    );
    let body = "log(name(E::A)); log(name(E::B)); log(name(E::C));
        log(size(-3)); log(size(0)); log(size(11)); log(size(10));";
    assert_eq!(logs(&declarations, body), [1, 2, 3, 10, 20, 30, 40]);
}

#[test]
fn branches_are_converted_after_they_agree() {
    let body = "let small = 300 as i16;
        log((if small > 0 { small } else { 0 }) as i32);
        log((if small < 0 { small } else { 7 }) as i32);
        log((match small { 300 => 9, _ => small }) as i32);
        log((if small > 0 { 70000 } else { 1 }) as i32);";
    assert_eq!(logs("", body), [300, 7, 9, 70000]);
}

#[test]
fn a_conversion_reaches_into_every_branch() {
    let declarations = "let mut A: [u8; 20] = [0; 20];";
    let body = "let n = 20; let a = n > 0; let y = 7 as i32; let b: u8 = 7; let f = 1.5;
        log((if a { 1 << n } else { 1 }) as i32);
        log((if a { 300.max(200) * 200 } else { 1 }) as i32);
        log(((if a { 7.min(9) / 2 } else { 1 }) as fix * 2.0) as i32);
        log((if a { 5.max(3) } else { 70000 }) as i32);
        log((if a { A.len() * 5000 } else { 0 }) as i32);
        log((if a { A.len() } else { 70000 }) as i32);
        log((if a { (1 << n) + y } else { 0 }) as i32);
        log((match a { true => 5.max(3) * y, false => 0 }) as i32);
        log((if a { 2.max(1) + b } else { 0 }) as u8 as i32);
        log(((if a { 3.min(9) / 2 + f } else { 1 }) as fix * 2.0) as i32);
        log((if !a { 1 } else if a { let t = n; if a { t } else { 0 } } else { 2 }) as i32);
        log((if a { b } else { f }) as i32);
        let t = (if a { 5 } else { blank }) as tile; back.put(0, 0, t);";
    let big = 1 << 20;
    let expected = [big, 60000, 7, 5, 100_000, 20, big + 7, 35, 9, 6, 20, 7];
    assert_eq!(logs(declarations, body), expected);
}

#[test]
fn branches_that_leave_need_no_conversion() {
    let declarations = "fn a(n: i16) { log((if n > 0 { 5 } else { return; }) as i32); }
        fn b(n: i16) { log((match n { 1 => { return; } 2 => 7, _ => 70000 }) as i32); }";
    let body = "for i in 0..2 { a(i); } for i in 1..4 { b(i); }
        for i in 0..5 { log((if i < 2 { i } else { break; }) as i32); }
        for i in 0..3 { log((match i { 1 => { continue; } _ => i }) as i32); }";
    assert_eq!(logs(declarations, body), [5, 7, 70000, 0, 1, 0, 2]);
}

#[test]
fn branches_without_a_value_cannot_be_converted() {
    for body in ["(if a {} else {}) as i32", "(if a { 1 } else {}) as i32"] {
        let source = format!("on start {{ let a = screen.ticks > 0; let b = {body}; }}");
        assert_eq!(messages(&source).len(), 1, "{body}");
    }
}

#[test]
fn match_arms_take_short_statements() {
    let declarations = "let mut n: i32 = 0; fn ping(a: i32); on ping(a) { log(a); }
        fn f(k: i16) { match k { 0 => n = 5, 1 => n += 2, 2 => ping(n), 3 => return, _ => {} } log(n); }";
    let body = "for i in 0..5 { f(i); } for i in 0..9 { match i { 2 => break, _ => continue, } }";
    assert_eq!(logs(declarations, body), [5, 7, 7, 7, 7]);
}

#[test]
fn loops_count_break_and_continue() {
    let body = "for i in 0..5 { if i == 1 { continue; } if i == 3 { break; } log(i as i32); }
        for i in 2..=3 { log(i as i32 * 100); }
        let n: u8 = 2; for i in 0..n { log(i as i32 + 50); }
        let mut k = 3; loop { k -= 1; if k == 0 { break; } log(k as i32); }";
    assert_eq!(logs("", body), [0, 2, 200, 300, 50, 51, 2, 1]);
}

#[test]
fn constants_tables_and_variables() {
    let declarations = "let N: u16 = LAST + 1; let LAST: u16 = T.len() - 1;
        let T: [i16; 3] = [5, -6, 7];
        let mut grid: [u8; N] = [1; N];
        struct Game { score: i32 = 5, best: [i32; 2] = [8, 9] }
        let mut game = Game {};";
    let body = "for i in 0..T.len() { log(T[i] as i32); }
        grid[2] += 4; log(grid[2] as i32); log(grid.len());
        game.score -= 7; game.best[1] = game.score; log(game.best[1]);";
    assert_eq!(logs(declarations, body), [5, -6, 7, 5, 3, -2]);
}

#[test]
fn number_methods() {
    let body = "log((-5).abs() as i32); let v = -2.5; log((v.abs() * 2.0) as i32);
        let a: u8 = 9; log(a.min(4) as i32); log(a.max(20) as i32); log(a.clamp(10, 12) as i32);
        log(v.clamp(-1.0, 1.0) as i32);";
    assert_eq!(logs("", body), [5, 5, 4, 20, 10, -1]);
}

#[test]
fn library_functions() {
    let body = "log((sin(64) * 256.0) as i32); log((sin(192) * 256.0) as i32);
        log((cos(0) * 256.0) as i32); log((sin(0) * 256.0) as i32);
        let mut ok = true; let mut low = false; let mut high = false;
        for i in 0..200 { let r = random(6); if r >= 6 { ok = false; }
            if r == 0 { low = true; } if r == 5 { high = true; } }
        log(ok as i32); log(low as i32); log(high as i32);";
    assert_eq!(logs("", body), [256, -256, 256, 0, 1, 1, 1]);
}

#[test]
fn a_series_begins_again_with_its_number() {
    // How often two series have the same number below 100 at the same place.
    let body = "let mut same = 0; let mut others = 0;
        for i in 0..200 {
            seed_random(7); for j in 0..i { seeded_random(9); } let here = seeded_random(100);
            seed_random(7); for j in 0..i { seeded_random(3); random(4); }
            if seeded_random(100) == here { same += 1; }
            seed_random(8); for j in 0..i { seeded_random(9); }
            if seeded_random(100) == here { others += 1; }
        }
        log(same as i32); log((others < 10) as i32);";
    assert_eq!(logs("", body), [200, 1]);
}

#[test]
fn shadowing_and_scopes() {
    let body = "let a = 1; let a = a + 1; { let a = 10; log(a as i32); } log(a as i32);";
    assert_eq!(logs("", body), [10, 2]);
}

#[test]
fn the_sample_of_the_language_reference_compiles() {
    let reference = include_str!("../../../../docs/language.md");
    let sample = reference
        .split("```")
        .nth(1)
        .expect("it starts with a sample");
    let source = sample
        .trim_start_matches("rust")
        .replace("gfx/star.png", "a.png");
    super::compiled(&source);
}

/// Entity 0 is a real one, so it is not what a field starts as.
#[test]
fn an_entity_field_without_a_value_is_none() {
    let declarations = "struct Game { target: Entity, team: [Entity; 3], n: u8 }
        let mut game = Game {}; let mut other = Game { n: 1 };
        struct Aim { at: Entity, then: Entity } struct Tag;";
    let body = "let first = spawn(Tag);
        log((game.target == none) as i32); log(game.target.alive() as i32);
        game.target.despawn(); log(first.alive() as i32);
        let mut none_of = 0;
        for i in 0..3 { if game.team[i] == none && other.team[i] == none { none_of += 1; } }
        log(none_of as i32);
        let a = spawn(Aim); log((a[Aim].at == none && a[Aim].then == none) as i32);
        let b = spawn(Aim { at: first }); log((b[Aim].then == none) as i32);
        first.add(Aim {}); log((first[Aim].at == none) as i32);";
    assert_eq!(logs(declarations, body), [1, 0, 1, 3, 1, 1, 1]);
}

/// The operators that take two whole numbers, without the shifts.
pub(super) const OPERATORS: [&str; 14] = [
    "+", "-", "*", "/", "%", "&", "|", "^", "==", "!=", "<", "<=", ">", ">=",
];

#[test]
fn a_length_takes_the_type_it_meets_on_either_side() {
    let declarations = "let A: [u8; 200] = [7; 200]; let mut I: u8 = 9;
        fn number(n: i32) { log(n); } fn truth(b: bool) { log(if b { 1 } else { 0 }); }";
    // What a written number does is what the length has to do.
    let body = |len: &str| {
        let each = OPERATORS.iter().enumerate().map(|(at, op)| {
            let (show, ty) = if at < 8 {
                ("number", " as i32")
            } else {
                ("truth", "")
            };
            format!("{show}(({len} {op} I){ty}); {show}((I {op} {len}){ty});")
        });
        let rest = format!(
            "let a: u8 = {len} << I; number(a as i32); let b: u8 = I << {len}; number(b as i32);
            let c: u8 = {len} >> I; number(c as i32); let d: u8 = I >> {len}; number(d as i32);
            truth({len} + 1 > I); truth(-{len} < I as i16);
            number((if I > 0 {{ {len} }} else {{ I }}) as i32);
            number((match I {{ 0 => I, _ => {len} }}) as i32);
            for n in {len}..I + 195 {{ number(n as i32); }}"
        );
        each.collect::<String>() + &rest
    };
    let expected = logs(declarations, &body("200"));
    assert_eq!(expected.len(), 40);
    assert_eq!(logs(declarations, &body("A.len()")), expected);
}

#[test]
fn a_length_is_a_fix_where_a_written_number_would_be() {
    let declarations = "let A: [u8; 200] = [7; 200]; let mut I: u8 = 9; let mut S: fix = 0.5;";
    let body = |len: &str| {
        format!(
            "let a: fix = {len}; log(a as i32); log((5 + {len}) as fix as i32);
            log((100 * {len}) as fix as i32);
            log((if I > 0 {{ 5 + {len} }} else {{ 0 }}) as fix as i32);
            log(({len} + if I > 0 {{ 1 }} else {{ 2 }}) as fix as i32);
            log((S * {len}) as i32); log(({len} * S) as i32); log((-{len} + S) as i32);"
        )
    };
    let expected = logs(declarations, &body("200"));
    assert_eq!(logs(declarations, &body("A.len()")), expected);
}
