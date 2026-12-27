//! Programs that were once compiled wrongly.

use rivet_mir::Target;

use super::{logs, messages, run_with, try_compile};

#[test]
fn a_blocks_result_survives_what_follows() {
    let declarations = "let mut g: i16 = 100; let mut h: i16 = 7; let mut w: u16 = 77;
        struct Foo { n: u16 } fn two(a: i16, b: i16);
        on two(a, b) { log(a as i32); log(b as i32); } on two(a, b) { log(a as i32); log(b as i32); }";
    let body = "log({ let a = h; a }.min(g) as i32); two(g, { let a = h; a });
        log((if target.pc { let t = g; t } else { 0 as i16 }).max(h) as i32);
        log({ let a = h; { let b = a; b + a } }.clamp(h, g) as i32);
        for i in 0..5 { spawn(Foo); }
        let e = spawn(Foo { n: { let a = w; a } }); log(e[Foo].n as i32);";
    assert_eq!(logs(declarations, body), [7, 100, 7, 100, 7, 100, 14, 77]);
}

#[test]
fn fields_are_read_before_any_is_written() {
    let declarations = "struct Speed { x: i16, y: i16 }";
    let body = "let e = spawn(Speed { x: 1, y: 2 });
        e.add(Speed { x: e[Speed].y, y: e[Speed].x });
        log(e[Speed].x as i32); log(e[Speed].y as i32);
        for (x: Entity, s: Speed) { x.despawn(); spawn(Speed { x: s.y * 5, y: -s.x }); break; }
        for (s: Speed) { log(s.x as i32); log(s.y as i32); }";
    assert_eq!(logs(declarations, body), [2, 1, 5, -2]);
}

#[test]
fn fields_are_evaluated_as_written() {
    let declarations = "struct P { x: i16, y: i16 } fn t(n: i16) -> i16 { log(n as i32); n }";
    let body = "let e = spawn(P { y: t(1), x: t(2) }); log(e[P].x as i32);";
    assert_eq!(logs(declarations, body), [1, 2, 2]);
}

#[test]
fn entities_that_are_gone_stay_gone() {
    let declarations = "struct Hp { n: i32 } struct Tag;";
    let body = "let e = spawn(Hp); e.despawn(); e.add(Tag); e.add(Hp { n: 1 }); e.remove(Hp);
        log(e.alive() as i32); log(e.has(Tag) as i32);
        let no: Entity = none; no.add(Tag); no.remove(Tag); log(no.has(Tag) as i32);
        for i in 0..16 { spawn(Hp); } for (a: Entity, Hp) { a.despawn(); a.add(Tag); }
        let mut n = 0; for i in 0..16 { if spawn(Hp) != none { n += 1; } } log(n as i32);";
    assert_eq!(logs(declarations, body), [0, 0, 0, 16]);
}

#[test]
fn inclusive_ranges_end_at_the_maximum() {
    let body = "for i in 253..=n { if i == 254 { continue; } log(i as i32); }
        for i in 1..=z { log(9); } for i in z..=z { log(8); }";
    let declarations = "let mut n: u8 = 255; let mut z: u8 = 0;";
    assert_eq!(logs(declarations, body), [253, 255, 8]);
}

#[test]
fn numbers_take_the_type_of_the_other_branch() {
    let declarations = "let mut b: u8 = 200; let mut w: i32 = 70000;";
    let body = "let c = if b > 3 { 1 } else { b }; log((c + b + 100) as i32);
        let d = match b { 1 => 0, 200 => 60, _ => b }; log((d + b) as i32);
        for i in 2 - 1..b { if i > 1 { break; } log(i as i32); }
        for i in 69999..w { log(i); }";
    assert_eq!(logs(declarations, body), [45, 4, 1, 69999]);
}

#[test]
fn loops_without_a_break_never_end() {
    let declarations = "fn f(n: i16) -> i16 { let mut i = 0;
        loop { i += 1; loop { break; } if i > n { return i; } } }
        fn g(b: bool) -> i16 { match b { true => 1, false => 2 } }";
    assert_eq!(
        logs(
            declarations,
            "log(f(3) as i32); log((g(true) * 10 + g(false)) as i32);"
        ),
        [4, 12]
    );
}

#[test]
fn negative_numbers_have_a_sign() {
    let cells = |n: &str| {
        let run = run_with(
            &format!("on start {{ front.number(1, 5, {n}, 4); }}"),
            0,
            &[],
        );
        let mut row = [0; 4];
        for (_, args) in &run.calls {
            row[args[1] as usize - 1] = args[3] & 0x3FF;
        }
        row
    };
    let zero = cells("0")[0];
    assert_eq!(cells("-25"), [zero - 3, zero, zero + 2, zero + 5]);
}

#[test]
fn bad_maps_are_only_errors() {
    let found = messages("let L = map(\"no.map\"); on start { log(L.height as i32); }");
    assert_eq!(found, ["cannot read `no.map`: no such file"]);
}

#[test]
fn names_are_there_once() {
    for source in [
        "fn f(a: i16, a: i16) { }",
        "fn ping(x: u8, y: u8); on ping(x, x) { }",
        "on start { for (q: Pos, q: Sprite) { } }",
        "on start { for (q: Entity, q: Pos) { } }",
    ] {
        let found = messages(source);
        assert!(found[0].contains("there twice"), "{source}: {found:?}");
    }
    assert!(messages("system s { } system s { }")[0].contains("already a system"));
}

#[test]
fn large_indices_are_refused() {
    let found =
        messages("let mut i: i32 = 0; let T: [u8; 2] = [1, 2]; on start { log(T[i] as i32); }");
    assert!(found[0].contains("too large for an index"), "{found:?}");
}

/// Sources that would need a deep stack are refused, not followed.
#[test]
fn deep_programs_are_refused() {
    let chain = |op: &str| vec!["x"; 120].join(op);
    let mixed: Vec<String> = [" * ", " + ", " << ", " & ", " ^ ", " | "]
        .map(chain)
        .into();
    let flat = format!("fn f(x: i16) -> i16 {{ {} }}", mixed.join(" | "));
    let casts = format!("fn f(x: i16) -> i16 {{ x{} }}", " as i16".repeat(5000));
    let parens = format!(
        "fn f(x: i16) -> i16 {{ {}x{} }}",
        "(".repeat(40),
        " + x + x + x + x + x + x + x)".repeat(40)
    );
    let constants: String = (0..3000)
        .map(|i| format!("let A{i}: i16 = A{};\n", i + 1))
        .collect::<String>()
        + "let A3000: i16 = 1;";
    let functions: String = (0..5000)
        .map(|i| format!("fn f{i}() {{ f{}(); }}\n", i + 1))
        .collect::<String>()
        + "fn f5000() { }";
    let many = (0..70_000)
        .map(|i| format!("fn f{i}() {{ }}\n"))
        .collect::<String>();
    for source in [flat, casts, parens, constants, functions, many] {
        assert!(
            try_compile(&source, Target::Pc).is_err(),
            "{}",
            &source[..60]
        );
    }
}

/// What is just below the limits compiles.
#[test]
fn long_programs_compile() {
    let sum = vec!["x"; 200].join(" + ");
    assert!(try_compile(&format!("fn f(x: i16) -> i16 {{ {sum} }}"), Target::Snes).is_ok());
    let table = vec!["1 + 2 * 3"; 2000].join(", ");
    assert!(try_compile(&format!("let T: [i16; 2000] = [{table}];"), Target::Snes).is_ok());
}

#[test]
fn a_byte_order_mark_is_no_problem() {
    assert!(try_compile("\u{FEFF}on start { log(1); }", Target::Pc).is_ok());
}

#[test]
fn a_match_with_too_many_patterns_is_refused_where_it_gets_too_long() {
    let arms = |n: usize| {
        let arms: String = (1..n).map(|i| format!("{i} => {{}}\n")).collect();
        format!("fn f(x: i32) {{ match x {{ {arms} _ => {{}} }} }}")
    };
    let joined = |n: usize| {
        let patterns: Vec<String> = (1..n).map(|i| i.to_string()).collect();
        let patterns = patterns.join(" | ");
        format!("fn f(x: i32) {{ match x {{ {patterns} => {{}} _ => {{}} }} }}")
    };
    // The `match` inside adds to what the outer one has up to there.
    let nested = |n: usize| {
        let outer: String = (0..300).map(|i| format!("{i} => {{}}\n")).collect();
        let inner: String = (0..n - 302).map(|i| format!("{i} => {{}}\n")).collect();
        let inner = format!("match x {{ {inner} _ => {{}} }}");
        format!("fn f(x: i32) {{ match x {{ {outer} _ => {{ {inner} }} }} }}")
    };
    for source in [
        arms(513),
        joined(513),
        nested(513),
        arms(5000),
        joined(50_000),
    ] {
        let problems = try_compile(&source, Target::Pc).expect_err("too long");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].message.contains("at most 512 patterns"));
        assert!(problems[0].at.span().unwrap().start > 0);
    }
    for source in [arms(512), joined(512), nested(512)] {
        assert!(try_compile(&source, Target::Pc).is_ok());
    }
    // Where the `match` is, it takes nothing else with it: no other message.
    let outer: String = (0..600).map(|i| format!("{i} => {{}}\n")).collect();
    let inner = "match x { 0 => {} _ => {} }";
    for body in [
        format!("match x {{ {outer} _ => {{}} }}\n let a = 1; log(a as i32);"),
        format!("match x {{ {outer} _ => {inner} }}"),
        format!("let v: i32 = match x {{ {outer} _ => 0 }}; log(v);"),
        // As a statement of its own it has no value to be found missing.
        format!("match x {{ {outer} _ => {{ log(1); }} }};"),
    ] {
        let source = format!("fn f(x: i32) {{ {body} }}\nfn g() {{}}\non start {{ f(1); g(); }}");
        let found = messages(&source);
        assert_eq!(found.len(), 1, "{found:?}");
    }
    let source = format!(
        "fn f(x: i32) -> i32 {{ match x {{ {outer} _ => {{ return 0; }} }}; }}
        on start {{ log(f(1)); }}"
    );
    assert_eq!(messages(&source).len(), 1);
    // Those beside each other do not add up.
    let one = "match x { 1 | 2 | 3 => {} _ => {} }";
    let many = format!("fn f(x: i32) {{ {} }}", one.repeat(500));
    assert!(try_compile(&many, Target::Pc).is_ok());
}

/// The calls that are open and the `match`es they are in do not add up on the
/// stack.
#[test]
fn long_matches_that_call_each_other_need_little_stack() {
    let arms: String = (0..511).map(|i| format!("{i} => {{}}\n")).collect();
    let functions: String = (0..40)
        .map(|i| {
            let next = i + 1;
            format!("fn f{i}(x: i32) {{ match x {{ {arms} _ => {{ f{next}(x); }} }} }}\n")
        })
        .collect();
    let source = format!("{functions}fn f40(x: i32) {{}}\non start {{ f0(1); }}");
    let thread = std::thread::Builder::new().stack_size(1 << 20);
    let build = move || try_compile(&source, Target::Pc).map(|_| ());
    let done = thread.spawn(build).expect("a thread").join();
    assert!(done.expect("it did not overflow").is_ok());
}
