//! Structs as elements of arrays, as fields and as values.

use rivet_mir::{Program, Target};

use super::{compiled, logs, messages, try_compile};

const BLOCK: &str = "enum Kind { Free, Crate, Gate }
    struct Block { x: i16, y: i16 = 5, kind: Kind = Kind::Free }";

/// Asserts that `source` has exactly one problem, which is this one, at the first `at`.
#[track_caller]
fn one(source: &str, at: &str, message: &str) {
    let problems = try_compile(source, Target::Pc).expect_err("it has a problem");
    let found: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
    assert_eq!(found, [message], "{source}");
    let span = problems[0].at.span().expect("it is in the source");
    let start = source.find(at).expect("the text of the place");
    assert_eq!(span.start as usize, start, "{message}");
}

#[test]
fn an_array_of_structs_has_an_array_for_each_field() {
    let declarations = format!("{BLOCK} let mut blocks: [Block; 3] = [Block {{ x: 2 }}; 3];");
    let body = "blocks[1].x += 1; blocks[1].kind = Kind::Gate; blocks[2].y -= blocks[1].x;
        for i in 0..blocks.len() {
            log(blocks[i].x as i32); log(blocks[i].y as i32); log(blocks[i].kind as i32);
        }";
    assert_eq!(logs(&declarations, body), [2, 5, 0, 3, 5, 2, 2, 2, 0]);
}

/// In the program there is nothing left of the structs.
#[test]
fn it_costs_what_parallel_arrays_do() {
    let apart = "enum Kind { Free, Crate }
        let mut block_x: [i16; 4] = [3; 4]; let mut block_kind: [Kind; 4] = [Kind::Crate; 4];
        fn at(i: i16) -> i16 { i + 1 }
        on start { for i in 0..3 { block_x[i] += block_x[at(i)] * 2; block_kind[i] = Kind::Free; } }
        system s { log((block_x[0] + block_kind[1] as i16) as i32); }";
    let together = apart
        .replace(
            "let mut block_x: [i16; 4] = [3; 4]; let mut block_kind: [Kind; 4] = [Kind::Crate; 4];",
            "struct Block { x: i16 = 3, kind: Kind = Kind::Crate }
            let mut blocks: [Block; 4] = [Block {}; 4];",
        )
        .replace("block_x[at(i)]", "blocks[at(i)].x");
    let together = ["i", "0", "1"].iter().fold(together, |text, i| {
        text.replace(&format!("block_x[{i}]"), &format!("blocks[{i}].x"))
            .replace(&format!("block_kind[{i}]"), &format!("blocks[{i}].kind"))
    });
    assert!(!together.contains("block_"));
    // The names of the arrays and the lines are all that differs.
    let bare = |mut program: Program| {
        for (at, global) in program.globals.iter_mut().enumerate() {
            global.name = at.to_string();
        }
        for func in &mut program.funcs {
            func.body = without_lines(std::mem::take(&mut func.body));
        }
        (program.globals, program.funcs)
    };
    for target in Target::FLAT {
        let [apart, together] =
            [apart, &together].map(|source| try_compile(source, target).expect("it compiles"));
        assert_eq!(
            format!("{:?}", bare(apart)),
            format!("{:?}", bare(together))
        );
    }
}

fn without_lines(body: Vec<rivet_mir::Stmt>) -> Vec<rivet_mir::Stmt> {
    use rivet_mir::Stmt;
    let rest = body.into_iter().filter(|s| !matches!(s, Stmt::Line(_)));
    rest.map(|stmt| match stmt {
        Stmt::If(cond, then, other) => Stmt::If(cond, without_lines(then), without_lines(other)),
        Stmt::Loop { cond, body, step } => Stmt::Loop {
            cond,
            body: without_lines(body),
            step,
        },
        other => other,
    })
    .collect()
}

#[test]
fn an_array_of_structs_is_written_like_any_other() {
    let declarations = format!(
        "{BLOCK} let COUNT: u16 = 2;
        let mut listed: [Block; COUNT] = [Block {{ x: 1 }}, Block {{ x: 2, y: COUNT as i16 }}];
        let mut named: [Block; Kind] = [Gate: Block {{ x: 9 }}, _: Block {{ kind: Kind::Crate }}];
        struct Gate {{ x: i16, y: i16, wide: u16 = 8, kind: Kind }}
        let GATES: [Gate; 2] = [Gate {{ x: 7 }}, Gate {{ y: 8, kind: Kind::Gate }}];
        let WIDE: [i16; GATES[1].wide] = [4; 8];
        struct Seen {{ by: Entity, n: u8 }} let mut seen: [Seen; 2] = [Seen {{ n: 1 }}; 2];"
    );
    let body = "let mut i: u8 = 1;
        log(listed[i].x as i32); log(listed[i].y as i32); log(listed.len());
        for k in Kind { log(named[k].x as i32); } log(named[Kind::Free].kind as i32);
        log(GATES[0].x as i32); log(GATES[i].y as i32); log(GATES[i].kind as i32);
        log(GATES.len()); log(WIDE.len());
        log((seen[i].by == none) as i32); log(seen[0].n as i32);";
    let expected = [2, 2, 2, 0, 0, 9, 1, 7, 8, 2, 2, 8, 1, 1];
    assert_eq!(logs(&declarations, body), expected);
}

#[test]
fn a_struct_is_copied_as_a_whole() {
    let declarations = format!(
        "{BLOCK} let mut blocks: [Block; 3] = [Block {{}}; 3]; let mut game = Block {{ x: 40 }};
        let GATES: [Block; 2] = [Block {{ x: 7 }}, Block {{ x: 8 }}];
        fn show(i: u8) {{ log(blocks[i].x as i32); log(blocks[i].y as i32); }}"
    );
    let body = "blocks[0] = Block { x: 1, y: 2 }; show(0);
        let old = blocks[0]; blocks[0].x = 50; log(old.x as i32);
        let mut b: Block = old; b.y += 10; blocks[1] = b; show(1);
        blocks[2] = blocks[1]; show(2); blocks[2] = Block {}; show(2);
        blocks[1] = game; show(1); game = blocks[0]; log(game.x as i32);
        let i = screen.ticks as u8 + 1; b = GATES[i]; log(b.x as i32); blocks[i] = GATES[0]; show(i);
        let made = Block { x: 3 }; log(made.y as i32);
        match i { 1 => blocks[i] = made, _ => {} } show(1);";
    let expected = [1, 2, 1, 1, 12, 1, 12, 0, 5, 40, 5, 50, 8, 7, 5, 5, 3, 5];
    assert_eq!(logs(&declarations, body), expected);
}

#[test]
fn an_assignment_reads_everything_before_it_writes() {
    let declarations = "struct P { x: i16, y: i16, at: u8 }
        let mut ps: [P; 2] = [P { x: 1, y: 2, at: 1 }, P { x: 3, y: 4 }];
        fn show(p: i16, q: i16) { log(p as i32 * 10 + q as i32); }";
    let body = "ps[0] = P { x: ps[0].y, y: ps[0].x, at: 1 }; show(ps[0].x, ps[0].y);
        let mut p = ps[1]; p = P { x: p.y, y: p.x }; show(p.x, p.y);
        ps[ps[0].at] = P { x: 7, y: 8, at: ps[1].at }; show(ps[1].x, ps[1].y);
        ps[ps[0].at - 1] = P { at: 0, x: 5, y: ps[0].at as i16 }; show(ps[0].x, ps[0].y);";
    assert_eq!(logs(declarations, body), [21, 43, 78, 51]);
}

/// Whether it has an effect or only takes time, an index is worked out once.
#[test]
fn an_index_is_computed_once() {
    let declarations = "struct P { x: i16, y: i16, z: i16 } let mut ps: [P; 4] = [P {}; 4];
        let mut at: u8 = 0; fn next() -> u8 { at += 1; log(at as i32); at }
        fn far() -> i16 { at = 0; 6 }";
    let body = "ps[next()].x += 5; ps[next()] = P { x: 1, y: 2, z: 3 }; let p = ps[next()];
        ps[at] = P { x: far(), y: far() }; log(ps[3].x as i32); log(p.x as i32);
        at = 1; ps[at + 1].y = far(); log(ps[2].y as i32);
        at = 1; ps[at + 1] = P { x: far() }; log(ps[2].x as i32); log(ps[1].x as i32);";
    assert_eq!(logs(declarations, body), [1, 2, 3, 6, 0, 6, 6, 5]);
    let quotients = |body: &str| {
        let source = format!("{declarations} on start {{ {body} log(ps[1].z as i32); }}");
        let program = try_compile(&source, Target::MegaDrive).expect("it compiles");
        format!("{:?}", program.funcs).matches("Binary(Rem").count()
    };
    let before = quotients("");
    for body in [
        "ps[at % 3] = P { x: 1 };",
        "let p = ps[at % 3]; log((p.x + p.y + p.z) as i32);",
        "ps[at % 3].x += 1;",
        "ps[0] = ps[at % 3];",
    ] {
        assert_eq!(quotients(body), before + 1, "{body}");
    }
}

#[test]
fn structs_in_structs_are_flat() {
    let declarations = "struct Place { x: i16 = 1, y: i16 = 2 }
        struct Size { w: u8 = 3 }
        struct Box { at: Place, home: Place = Place { y: 9 }, size: Size, n: u8 = 4 }
        struct Game { best: Box = Box { n: 8 }, list: List } struct List { all: [u8; 3] = [5, 6, 7] }
        let mut boxes: [Box; 2] = [Box { at: Place { x: 6 } }, Box {}];
        let mut game = Game {};
        fn show(p: i16, q: i16) { log(p as i32 * 10 + q as i32); }";
    let body = "show(boxes[0].at.x, boxes[0].at.y); show(boxes[1].home.x, boxes[1].home.y);
        boxes[1].at = boxes[0].home; boxes[1].at.x += 1; show(boxes[1].at.x, boxes[1].at.y);
        let b = boxes[1]; let at = b.at; show(at.x, b.size.w as i16);
        boxes[0] = Box { home: at, at: Place { y: 0 }, size: b.size };
        show(boxes[0].home.y, boxes[0].at.y); game.best.home = at; show(game.best.home.y, game.best.n as i16);
        game.list.all[1] += 1; log(game.list.all[1] as i32); log(game.list.all.len());
        let e = spawn(Box { at: at, n: 2 }); show(e[Box].at.y, e[Box].n as i16);
        e[Box].home = Place { x: 4 }; for (b: mut Box) { b.at.x = b.home.x; show(b.at.x, b.home.y); }
        let whole = e[Box]; show(whole.at.x, whole.home.y);";
    let expected = [62, 19, 29, 23, 90, 98, 7, 3, 92, 42, 42];
    assert_eq!(logs(declarations, body), expected);
}

#[test]
fn mistakes_are_told_at_their_place() {
    let with = |rest: &str| format!("{BLOCK} {rest}");
    let array = |rest: &str| {
        with(&format!(
            "let mut all: [Block; 2] = [Block {{}}; 2]; {rest}"
        ))
    };
    let body = |rest: &str| array(&format!("on start {{ {rest} }}"));
    let not_one = "`Block` is a struct, not a single value";
    one(&body("log(all[1]);"), "all[1]", not_one);
    one(&body("all[1] += all[0];"), "all[1]", not_one);
    one(&body("let b = all[0] == all[1];"), "all[0]", not_one);
    let found = messages(&body("let b = if true { all[0] } else { all[1] };"));
    assert_eq!(found, [not_one; 2]);
    one(&array("fn f(b: Block) { }"), "Block) { }", not_one);
    one(&array("fn f() -> Block { }"), "Block { }", not_one);
    one(
        &body("all[2].x = 1;"),
        "2].x",
        "index 2 is out of range for 2 elements",
    );
    one(
        &body("all[Kind::Free].x = 1;"),
        "Kind::Free].x",
        "this array is indexed by a number, not `Kind`",
    );
    one(&body("all[0].z = 1;"), "z = 1", "`Block` has no field `z`");
    one(
        &body("all[0].x = Kind::Free;"),
        "Kind::Free;",
        "expected `i16`, found `Kind`",
    );
    one(
        &body("all[0] = 3;"),
        "3; }",
        "expected `Block`, found `i16`",
    );
    one(
        &body("all[0] = Block { x: 1, x: 2 };"),
        "x: 2",
        "`x` is given twice",
    );
    one(
        &body("all = all;"),
        "all = all",
        "arrays are assigned one element at a time",
    );
    one(
        &body("log(all.x);"),
        "all.x",
        "`all` is an array; use `all[index]`",
    );
    one(
        &body("let b = all[0]; b.x = 1;"),
        "b.x",
        "`b` cannot change",
    );
    one(&body("let b: Kind = all[0];"), "all[0];", not_one);
    one(
        &body("let b = Nope { };"),
        "Nope",
        "there is no struct `Nope`",
    );
    one(
        &array("struct Other { x: i16 } let mut o = Other {}; on start { all[0] = o; }"),
        "o; }",
        "expected `Block`, found `Other`",
    );
    let constant = with("let GATES: [Block; 1] = [Block {}]; on start { GATES[0].x = 1; }");
    one(&constant, "GATES[0].x", "`GATES` is a constant");
}

#[test]
fn wrong_declarations_are_told_at_their_place() {
    let with = |rest: &str| format!("{BLOCK} {rest}");
    let is_written = "a `Block` is written `Block { .. }`";
    one(&with("let mut a: [Block; 2] = [7; 2];"), "7;", is_written);
    one(
        &with("let mut a: [Block; 2] = [Block {}];"),
        "[Block {}]",
        "expected 2 elements, found 1",
    );
    one(
        &with("let mut a = [Block {}; 2];"),
        "[Block {}",
        "an array needs its type",
    );
    one(
        &with("let A: Block = Block {};"),
        "A:",
        "a global that is a struct must be `let mut`",
    );
    one(
        &with("struct B { all: [u8; 2] } let mut a: [B; 2] = [B {}; 2];"),
        "B; 2]",
        "`B` has an array, so an array cannot hold it",
    );
    one(
        &with("struct B { all: [Block; 2] }"),
        "Block; 2]",
        "a field cannot be an array of structs",
    );
    one(
        "struct B { all: [u8; 2] } let mut a = B {}; on start { let b = a; }",
        "a; }",
        "`B` has an array, so it cannot be copied as a whole",
    );
    one(
        "struct A { b: B } struct B { a: A }",
        "A }",
        "`A` is defined by itself",
    );
    one(
        "struct A { n: i16 = T[0].n } let T: [A; 1] = [A {}];",
        "A; 1]",
        "`A` is defined by itself",
    );
    one(
        &with("struct B { at: Block = Block { z: 1 } }"),
        "z: 1",
        "`Block` has no field `z`",
    );
}

/// A few lines cannot ask for any amount of memory or stack.
#[test]
fn structs_have_limits() {
    let doubled = (0..64).fold("struct S0 { a: i16 }".to_owned(), |all, n| {
        all + &format!(" struct S{} {{ a: S{n}, b: S{n} }}", n + 1)
    });
    let found = messages(&doubled);
    assert_eq!(
        found[0],
        "with the structs in it, this has more than 256 fields"
    );
    let chain: String = (0..5000)
        .map(|n| format!("struct S{n} {{ a: S{} }} ", n + 1))
        .collect();
    let found = messages(&format!("{chain} struct S5000 {{ a: i16 }}"));
    assert_eq!(found[0], "too many structs are in one another");
    let large = "struct S { a: i16, b: i16, c: i16, d: i16, e: i16 }
        let mut all: [S; 16384] = [S {}; 16384];";
    let message = "an array has at most 65536 fields in all of its structs";
    one(large, "S; 16384]", message);
    let copies = "let b = all[0]; ".repeat(300);
    let too_many = "variables, the fields of structs included";
    let fields: String = (0..256).map(|n| format!("f{n}: i16, ")).collect();
    let many =
        format!("struct S {{ {fields} }} let mut all: [S; 1] = [S {{}}]; on start {{ {copies} }}");
    assert_eq!(
        messages(&many),
        [format!("a function has at most 65535 {too_many}")]
    );
    let copies: String = (0..300)
        .map(|n| format!("let mut a{n} = S {{}}; "))
        .collect();
    let many = format!("struct S {{ {fields} }} {copies}");
    assert_eq!(
        messages(&many),
        [format!("a program has at most 32768 {too_many}")]
    );
}

#[test]
fn a_component_without_a_mark_of_change_stays() {
    let source = "struct A { x: i16 } on start { spawn(A {}); }
        system s { for (a: A) { a = A { x: 1 }; } }";
    one(source, "a = A", "this component is not mutable here");
    let source = "struct A { x: i16 } struct B { a: A }
        on start { spawn(B {}); for (b: mut B) { b.a = A { x: 4 }; log(b.a.x as i32); } }
        system s { }";
    assert_eq!(super::run(&compiled(source), 1, &[]).logs, [4]);
}

/// The last of them have numbers that would be those of others, and nothing reads there.
#[test]
fn what_is_beyond_the_limits_is_not_read() {
    let too_many = "variables, the fields of structs included";
    let fields: String = (0..256).map(|n| format!("f{n}: i16, ")).collect();
    let program = format!("a program has at most 32768 {too_many}");
    for (mutable, value) in [("", "S {}; 10"), ("mut ", "S {}; 10")] {
        let all: String = (0..270)
            .map(|n| format!("let {mutable}T{n}: [S; 10] = [{value}];\n"))
            .collect();
        let reads: String = (0..270)
            .map(|n| format!("log(T{n}[9].f255 as i32); "))
            .collect();
        let source = format!("struct S {{ {fields} }} {all} on start {{ {reads} }}");
        assert_eq!(messages(&source), [program.as_str()]);
    }
    let all: String = (0..66000)
        .map(|n| format!("let T{n}: [u8; 1] = [0];\n"))
        .collect();
    let source = format!("{all} on start {{ log(T65999[0] as i32); }}");
    assert_eq!(messages(&source), [program]);
    let copies = "let b = all[0]; ".repeat(300);
    let source = format!(
        "struct S {{ {fields} }} let mut all: [S; 1] = [S {{}}];
        on start {{ {copies} let c = all[0]; log(c.f0 as i32); }}"
    );
    let function = format!("a function has at most 65535 {too_many}");
    assert_eq!(messages(&source), [function.as_str()]);
    let lets = "let b: u8 = all;\n".repeat(66000);
    let source = format!("let mut all: u8 = 1; on start {{ {lets} log(b as i32); }}");
    assert_eq!(messages(&source), [function.as_str()]);
    let sources = [crate::Source {
        name: "main.rv".into(),
        text: source,
    }];
    let options = super::options(Target::Pc);
    let found = crate::compile_debug(&sources, &super::Project, &options);
    assert_eq!(found.expect_err("there are too many")[0].message, function);
}

/// A constant is evaluated when something needs it, which may be before the structs are known.
#[test]
fn a_constant_finds_the_fields_of_structs() {
    let unknown = "this must be known when the program is compiled";
    for (value, at) in [
        ("{ let p = P {}; let q = T[0].x; p.x }", "{ let p"),
        ("{ let p = P { x: 1 }; p.x }", "{ let p"),
        ("{ let p: P = T[0]; p.x }", "{ let p"),
    ] {
        let source = format!(
            "struct A {{ a: [u8; N] }} struct P {{ x: u16 = 3 }}
            let T: [P; 1] = [P {{}}]; let N: u16 = {value};"
        );
        one(&source, at, unknown);
    }
    let source = "struct A { a: [u8; N] } struct P { x: u16 = 3 }
        let T: [P; 1] = [P {}]; let N: u16 = { let p = P {}; T[0].x };
        let mut a = A {};";
    assert_eq!(logs(source, "log(a.a.len());"), [3]);
}

#[test]
fn a_variable_may_have_the_name_of_a_struct() {
    let declarations = "struct speed { x: i16 } struct Hp { n: i16 = 3 }
        let mut t: [i16; 3] = [1, 2, 3]; let mut all: [Hp; 2] = [Hp {}; 2];
        let T: [i16; 2] = [7, 8];
        struct In { list: [i16; 2] = [1, 2] } struct Game { all: [i16; 2] = [5, 6], of: In }
        let mut game = Game {};";
    let body = "let e = spawn(speed { x: 6 }); let speed = 1;
        t[speed] = 4; all[speed].n += T[speed];
        log(t[speed] as i32); log(all[speed].n as i32); log(e[speed].x as i32);
        log(game.all[speed] as i32); game.of.list[speed] = 9; log(game.of.list[speed] as i32);";
    assert_eq!(logs(declarations, body), [4, 11, 6, 6, 9]);
}

/// Each line that has two of the one before doubles what it begins with.
#[test]
fn structs_in_structs_do_not_begin_with_too_much() {
    let doubled: String = (1..9)
        .map(|n| format!("struct S{n} {{ a: S{0}, b: S{0} }}\n", n - 1))
        .collect();
    let source = format!("struct S0 {{ a: [i32; 16384] = [1; 16384] }} {doubled}");
    let found = messages(&source);
    let message = "with the structs in it, this begins with more than 65536 values";
    assert!(
        !found.is_empty() && found.iter().all(|m| m == message),
        "{found:?}"
    );
}

/// What a sound is made with is worked out before everything else.
#[test]
fn a_sound_may_read_structs_that_name_functions() {
    let code = "struct Cue { loud: i16 = 14, then: script = go }
        let CUES: [Cue; 1] = [Cue {}]; fn go() { log(1); } on start { play(BOOM); }";
    let sound = "sound BOOM { instrument: noise, volume: CUES[0].loud, speed: 24, notes: \"C4\" }";
    if let Err(problems) = super::try_sounds(sound, code, Target::Pc) {
        panic!("{problems:#?}");
    }
}

/// Its number depends on the sounds before it, whose settings are being read.
#[test]
fn a_setting_of_a_sound_cannot_read_structs_that_name_one() {
    let code = "struct Cue { loud: i16 = 14, plays: sound = BOOM }
        let CUES: [Cue; 2] = [Cue {}, Cue { plays: BAM }];
        on start { play(CUES[1].plays); }";
    let sound = |name, volume| {
        format!("sound {name} {{ instrument: noise, volume: {volume}, notes: \"C4\" }}\n")
    };
    let sounds = sound("BOOM", "CUES[0].loud") + &sound("BAM", "9");
    let unknown = |name| format!("`{name}` is not known yet where a sound or song needs this");
    let told = super::sound_messages(&sounds, code);
    assert_eq!(told, [unknown("BOOM"), unknown("BAM")]);
    let sounds = sound("BOOM", "14") + &sound("BAM", "9");
    if let Err(problems) = super::try_sounds(&sounds, code, Target::Pc) {
        panic!("{problems:#?}");
    }
}
