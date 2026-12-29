//! Entities, events, the screen, input and sound.

use rivet_mir::assets::Lettering;
use rivet_mir::{HalOp, Stmt, Target, is_outer_half};

use super::{compiled, logs, options, run, run_with, try_compile, try_sounds, try_with};

const PARTS: &str = "struct Hp { n: i32 = 3, m: i32 } struct Tag; struct Other;";

#[test]
fn queries_visit_what_they_ask_for() {
    let body =
        "spawn(Hp { n: 1 }, Tag); spawn(Hp { n: 2 }); spawn(Tag); spawn(Hp { m: 4 }, Tag, Other);
        for (h: Hp, Tag) { log(h.n * 10 + h.m); }
        for (h: Hp, !Tag) { log(h.n); }
        for (h: mut Hp) { h.n += 100; }
        for (e: Entity, Hp, Other) { log(e[Hp].n); }";
    assert_eq!(logs(PARTS, body), [10, 34, 2, 103]);
}

#[test]
fn entities_change_while_they_are_visited() {
    let body = "for i in 0..3 { spawn(Hp { n: i as i32 }); }
        for (e: Entity, h: Hp) { if h.n == 1 { e.despawn(); } else { e.add(Tag); } }
        let mut n = 0; for (Tag) { n += 1; } log(n as i32);
        let e = spawn(Hp { n: 7 }); log(e.has(Tag) as i32); log(e.alive() as i32);
        e.add(Tag); e.remove(Hp); log(e.has(Hp) as i32); log(e.has(Tag) as i32);
        e.despawn(); log(e.alive() as i32); e.despawn(); let no: Entity = none; log(no.alive() as i32);";
    assert_eq!(logs(PARTS, body), [2, 0, 1, 0, 1, 0, 0]);
}

#[test]
fn a_full_world_gives_none() {
    let body = "let mut made = 0; for i in 0..40 { if spawn(Hp { n: 1 }) != none { made += 1; } }
        log(made as i32); for (e: Entity, Hp) { e.despawn(); } log(__high as i32);
        log((spawn(Tag) == none) as i32);";
    assert_eq!(logs(PARTS, body), [16, 0, 0]);
}

/// Backends weigh the two loops of a query as one, but not those of pairs.
#[test]
fn only_queries_are_loops_in_two_halves() {
    fn halves(body: &[Stmt]) -> usize {
        let within = body.iter().map(|stmt| match stmt {
            Stmt::Loop { body, .. } => usize::from(is_outer_half(body)) + halves(body),
            Stmt::If(_, then, other) => halves(then) + halves(other),
            _ => 0,
        });
        within.sum()
    }
    let query = "for (h: mut Hp) { h.n += 1; }";
    let pairs = "for i in 0..9 as u16 { if live[i] { for j in i + 1..9 { live[j] = false; } } }";
    let both = "for (h: mut Hp) { for j in h.n as u16..9 { live[j] = true; } }";
    for target in Target::FLAT.into_iter().chain(Target::SPACE) {
        for (code, expected) in [(query, 1), (pairs, 0), (both, 1)] {
            let source = format!(
                "{PARTS} let mut live: [bool; 9] = [true; 9]; system code_here {{ {code} }}"
            );
            let program = try_compile(&source, target).expect("it compiles");
            let func = program.funcs.iter().find(|f| f.name == "code_here");
            let found = halves(&func.expect("it is there").body);
            assert_eq!(found, expected, "{code} on {}", target.title());
        }
    }
}

/// Slots 0 to 7 are a group, and 8 to 15 the next.
#[test]
fn queries_go_on_and_stop_in_any_group() {
    let body = "for i in 0..16 { let e = spawn(Hp { n: i as i32 }); if i > 8 { e.add(Tag); } }
        for (h: Hp, Tag) { log(h.n); if h.n == 10 { break; } }
        for (h: Hp) { if h.n == 1 { break; } log(h.n); }
        for (h: Hp, Tag) {
            for (o: Hp) { if o.n == 9 { break; } if o.n == 8 { log(h.n * 10); } }
            if h.n < 11 { continue; }
            if h.n == 11 { break; }
        }";
    assert_eq!(logs(PARTS, body), [9, 10, 0, 90, 100, 110]);
}

#[test]
fn queries_meet_what_changes_in_groups_that_are_ahead() {
    let declarations = format!("{PARTS} let mut all: [Entity; 12] = [none; 12];");
    let body = "for i in 0..12 { all[i] = spawn(Hp { n: i as i32 }, Other); }
        all[0].add(Tag); let mut made = false;
        for (h: Hp, Tag) {
            log(h.n);
            if !made { all[5].add(Tag); all[9].add(Tag); spawn(Hp { n: 12 }, Tag); }
            made = true;
        }
        for (e: Entity, h: Hp, Tag) { if h.n == 9 { e.remove(Tag); } else { e.despawn(); } }
        for (Tag) { log(-1); }
        for (h: Hp, Other, !Tag) { if h.n > 8 { log(h.n); } }";
    assert_eq!(logs(&declarations, body), [0, 5, 9, 12, 9, 10, 11]);
}

/// The last group is whole, though not all of its slots can be used.
#[test]
fn a_world_need_not_end_with_a_group() {
    let source = format!(
        "{PARTS} on start {{ let mut made = 0;
            for i in 0..40 {{ if spawn(Hp {{ n: 1 }}) != none {{ made += 1; }} }}
            log(made as i32); made = 0; for (Hp) {{ made += 1; }} log(made as i32);
            for (e: Entity, Hp) {{ e.despawn(); }}
            log(__groups as i32); log((__group_mask[0] | __group_mask[1]) as i32); }}"
    );
    let mut few = options(Target::Pc);
    few.entities = 13;
    let program = try_with(&source, &few).unwrap_or_else(|p| panic!("{p:#?}"));
    assert_eq!(run(&program, 0, &[]).logs, [13, 13, 0, 0]);
}

#[test]
fn many_components_use_the_second_word() {
    let many: String = (0..20)
        .map(|i| format!("struct C{i} {{ v: i32 = {i} }}\n"))
        .collect();
    let body = "let e = spawn(C1, C19); spawn(C19 { v: 5 }); spawn(C1 { v: 6 });
        for (a: C1, b: C19) { log(a.v + b.v); } for (b: C19, !C1) { log(b.v); }
        e.remove(C19); log(e.has(C19) as i32); for (a: C1, !C19) { log(a.v); }";
    assert_eq!(logs(&many, body), [20, 5, 0, 1, 6]);
}

#[test]
fn events_reach_every_handler_with_the_same_values() {
    let declarations = "let mut n: i32 = 1; fn hit(a: i32, b: i32);
        on hit(a, b) { n = 50; log(a + b); } on hit(x, y) { log(x * y); }";
    assert_eq!(logs(declarations, "hit(n + 1, 3);"), [5, 6]);
}

#[test]
fn systems_run_in_order_when_they_should() {
    let source = "enum Mode { A, B } let mut mode: Mode = Mode::A;
        system first { log(1); if screen.ticks == 2 { mode = Mode::B; } }
        system second if mode == Mode::B { log(2); }
        on start { log(0); }";
    assert_eq!(run_with(source, 3, &[]).logs, [0, 1, 1, 2, 1, 2]);
}

#[test]
fn pads_report_held_and_pressed() {
    let source =
        "system s { log(pad.a as i32 * 100 + pad.pressed.a as i32 * 10 + pad.left as i32); }";
    assert_eq!(run_with(source, 4, &[0, 16, 20, 0]).logs, [0, 110, 101, 0]);
}

#[test]
fn only_3d_projects_have_all_twelve_buttons() {
    for name in ["y", "l", "r", "select"] {
        for state in ["pad", "pad.pressed", "pad2", "pad2.pressed"] {
            let source = format!("system s {{ if {state}.{name} {{ log(1); }} }}");
            assert!(try_compile(&source, Target::Ps1).is_ok(), "{source}");
            let problems = try_compile(&source, Target::Pc).expect_err(&source);
            assert!(
                problems[0].message.starts_with("a 2D project has no `pad"),
                "{}",
                problems[0].message
            );
        }
    }
    let problems = try_compile("system s { if pad.z { log(1); } }", Target::Pc3d);
    assert_eq!(
        problems.expect_err("there is none")[0].message,
        "a pad has no button `z`"
    );
}

#[test]
fn a_stick_is_where_the_directions_go() {
    let source = "system s {
        let way = pad.stick;
        log((way.x * 100.0) as i32); log((way.z * 100.0) as i32); log((pad2.stick.x + way.y) as i32);
    }";
    let program = try_compile(source, Target::Ps1).expect("it is right");
    let logs = run(&program, 3, &[0, 1 | 8, 2]).logs;
    assert_eq!(logs, [0, 0, 0, 70, 70, 0, 0, -100, 0]);
    for (source, problem) in [
        ("on start { pad.stick = vec(0.0, 0.0, 0.0); }", ""),
        (
            "system s { if pad.pressed.stick { log(1); } }",
            "a pad has no button `stick`",
        ),
    ] {
        let problems = try_compile(source, Target::Pc3d).expect_err(source);
        assert!(problems[0].message.contains(problem), "{problems:?}");
    }
    let problems = try_compile("system s { let way = pad.stick; }", Target::Pc);
    let problems = problems.expect_err("it has none");
    assert_eq!(problems[0].message, "a 2D project has no `pad.stick`");
}

#[test]
fn sprites_are_drawn_where_they_are() {
    let source = "let S = image(\"a.png\", 8, 8);
        on start { log(S.frames as i32); spawn(Pos { x: 10.7, y: -3.2 }, Sprite { image: S, frame: 2, flip: 1 }); }";
    let run = run_with(source, 1, &[]);
    assert_eq!(run.logs, [4]);
    assert!(
        run.calls.contains(&(HalOp::Sprite, vec![0, 2, 10, -4, 1])),
        "{:?}",
        run.calls
    );
}

#[test]
fn a_picture_can_be_drawn_without_an_entity() {
    let source = "let S = image(\"a.png\", 8, 8);
        system s { for i in 0..2 { screen.draw(S, i as u8, 5 * i, -3, 2); } }";
    let program = compiled(source);
    let calls = |f: &rivet_mir::Func| format!("{:?}", f.body).contains("Hal(None, Sprite");
    let s = program.funcs.iter().find(|f| f.name == "s").expect("kept");
    assert!(calls(s), "the operation is not called through a function");
    let drawn = run_with(source, 1, &[]).calls;
    let drawn: Vec<_> = drawn.into_iter().filter(|c| c.0 == HalOp::Sprite).collect();
    assert_eq!(
        drawn[..2],
        [
            (HalOp::Sprite, vec![0, 0, 0, -3, 2]),
            (HalOp::Sprite, vec![0, 1, 5, -3, 2])
        ]
    );
}

#[test]
fn playfields_take_text_numbers_and_maps() {
    let source = "let T = tiles(\"a.png\"); let M = map(\"a.map\"); let MAPS: [map; 1] = [M];
        on start { front.text(1, 2, \"AB\"); back.number(0, 0, 70042, 6); back.map(5, 6, MAPS[0], T);
            log(M.width as i32 * 10 + M.height as i32); log(M.at(0, 1) as i32); log(M.at(2, 0) as i32);
            log(M.at(3, 0) as i32); log((T + 2 - T) as u16 as i32); }";
    let source = source.replace("log((T + 2 - T) as u16 as i32);", "");
    let run = run_with(&source, 0, &[]);
    assert_eq!(run.logs, [32, 2, -1, -1]);
    let cells: Vec<_> = run
        .calls
        .iter()
        .filter(|(op, _)| *op == HalOp::SetCell)
        .collect();
    let letter = |c: &(HalOp, Vec<i32>)| c.1[3] & 0x3FF;
    assert_eq!(letter(cells[1]) - letter(cells[0]), 1);
    let digits: Vec<i32> = cells[2..8]
        .iter()
        .rev()
        .map(|c| letter(c) - letter(cells[7]))
        .collect();
    assert_eq!(digits, [0, 7, 0, 0, 4, 2]);
    let places: Vec<&[i32]> = cells[8..].iter().map(|c| &c.1[..3]).collect();
    assert_eq!(places, [[0, 5, 6], [0, 6, 6], [0, 5, 7], [0, 7, 7]]);
}

#[test]
fn sounds_play_fade_and_end() {
    let sounds =
        "sound S { instrument: lead, vibrato: 0, volume: 2, speed: 3, decay: 4, slide: 1, notes: \"C4 . D4\" }
        music M { speed: 2, track { instrument: noise, volume: 5, notes: \"C2 -\" } }";
    let program = try_sounds(sounds, "on start { play(S); play_music(M); }", Target::Pc)
        .unwrap_or_else(|problems| panic!("{problems:#?}"));
    let run = run(&program, 12, &[]);
    let voices: Vec<_> = run
        .calls
        .iter()
        .filter(|(op, _)| *op == HalOp::Voice)
        .map(|c| &c.1)
        .collect();
    assert_eq!(voices[0], &[0, 1, 36 * 16, 5], "the song starts");
    let effect: Vec<_> = voices
        .iter()
        .filter(|v| v[0] >= 4)
        .map(|v| (v[1], v[2], v[3]))
        .collect();
    let (c4, d4) = (60 * 16, 62 * 16);
    assert_eq!(
        effect,
        [
            (0, c4, 2),
            (0, c4 + 1, 1),
            (0, 0, 0),
            (0, d4, 2),
            (0, d4 + 1, 1),
            (0, 0, 0)
        ]
    );
    let notes = voices.iter().filter(|v| v[0] == 0 && v[3] == 5).count();
    assert_eq!(notes, 3, "the song repeats every four frames");
}

#[test]
fn programs_only_carry_what_they_use() {
    let small = compiled("on start { }");
    assert!(
        !small
            .funcs
            .iter()
            .any(|f| f.name == "random" || f.name == "__text")
    );
    assert!(!small.tables.iter().any(|t| t.name == "__TEXT"));
    assert!(!small.globals.iter().any(|g| g.name.starts_with("Hitbox")));
    let plain = compiled("on start { front.text(1, 1, \"PLAIN\"); }");
    assert_eq!(plain.assets.lettering, Lettering::default());
    assert!(!plain.tables.iter().any(|t| t.name == "__WIDTHS"));
    assert!(!plain.globals.iter().any(|g| g.name.starts_with("__letter")));
}

#[test]
fn letters_have_their_own_width() {
    let mut options = options(Target::Pc);
    options.font.letters = Some(20);
    let source = "on start {
        log(letter_width(105) as i32); log(letter_width(77) as i32);
        log(\"iM\".width() as i32); log(front.write(3, 0, \"iM\") as i32);
        log(front.write_number(0, 1, -105) as i32); log(\"-105\".width() as i32);
        // The lowest number has no opposite.
        log(front.write_number(0, 2, -2147483647 - 1) as i32);
        log(\"-2147483648\".width() as i32);
    }";
    let program = try_with(source, &options).expect("it compiles");
    let found = run(&program, 0, &[]).logs;
    let [i, m, both, end, number, digits, lowest, all] = found[..] else {
        panic!("{found:?}")
    };
    assert!(0 < i && i < m && m <= 8, "{found:?}");
    assert_eq!((both, end), (i + m, 3 + i + m));
    assert_eq!((number, lowest), (digits, all));
}

#[test]
fn targets_choose_their_branch() {
    let source = "on start { if target.snes { log(screen.width as i32); } else { log(1); } }";
    let program = try_compile(source, Target::Snes).expect("it compiles");
    let listing = program.to_string();
    assert!(
        listing.contains("256") && !listing.contains("log(1)"),
        "{listing}"
    );
}

#[test]
fn stages_are_values_and_sheets_are_looked_up() {
    let source = "let T = tiles(\"a.png\"); let S = image(\"a.png\", 8, 8);
        let ONE = stage(T); let TWO = stage(S);
        let STAGES: [stage; 2] = [TWO, ONE];
        on start { screen.stage(STAGES[0]); screen.stage(ONE);
            back.put(0, 0, T.at(2)); back.put(1, 0, T + 2); }";
    let run = run_with(source, 0, &[]);
    let of = |wanted: HalOp| {
        let calls = run.calls.iter().filter(move |(op, _)| *op == wanted);
        calls.map(|(_, values)| values.clone()).collect::<Vec<_>>()
    };
    assert_eq!(of(HalOp::Stage), [[1], [0]]);
    let cells = of(HalOp::SetCell);
    assert_eq!(cells[0][3], cells[1][3]);
}

#[test]
fn depth_decides_what_is_drawn_first() {
    let source = "let S = image(\"a.png\", 8, 8);
        fn stand(frame: u8, y: i16, feet: i16) {
            spawn(Pos { x: 0.0, y: y as fix }, Sprite { image: S, frame: frame }, Depth { feet: feet });
        }
        on start { stand(0, 10, 8); stand(1, 30, 8); stand(2, 5, 28); stand(3, 10, 8);
            spawn(Pos, Sprite { image: S, frame: 9 }); }";
    let run = run_with(source, 1, &[]);
    let drawn = run.calls.iter().filter(|(op, _)| *op == HalOp::Sprite);
    let frames: Vec<i32> = drawn.map(|(_, values)| values[1]).collect();
    // Without `Depth` first; then the lowest feet, and in order on one line.
    assert_eq!(frames, [9, 1, 2, 0, 3]);
}
