//! What is placed in levels, and when it is there.

use rivet_mir::Target;
use rivet_syntax::{Diagnostic, Site};

use super::{Recorder, options, run};
use crate::{Files, Source, compile};

/// A project whose maps are given as text, by name.
struct Levels<'a>(&'a [(&'a str, &'a str)]);

impl Files for Levels<'_> {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let found = self.0.iter().find(|(name, _)| *name == path);
        found
            .map(|(_, text)| text.as_bytes().to_vec())
            .ok_or_else(|| "no such file".into())
    }
}

/// A problem's message, after the file and line when it is not in a source.
fn told(problem: Diagnostic) -> String {
    match problem.at {
        Site::File(at) => format!("{}:{}: {}", at.path, at.line, problem.message),
        Site::Source(_) => problem.message,
    }
}

fn try_run(maps: &[(&str, &str)], source: &str, frames: u32) -> Result<Recorder, Vec<String>> {
    let sources = [Source {
        name: "main.rv".into(),
        text: source.into(),
    }];
    let program = compile(&sources, &Levels(maps), &options(Target::Pc))
        .map_err(|problems| problems.into_iter().map(told).collect::<Vec<_>>())?;
    Ok(run(&program, frames, &[]))
}

/// What a program logs whose only level has `things` below one row of tiles.
fn logs(things: &str, source: &str, frames: u32) -> Vec<i32> {
    let map = format!("map 1 1\n.\n{things}");
    let source = format!("let L = map(\"l.map\");\n{source}");
    try_run(&[("l.map", &map)], &source, frames)
        .unwrap_or_else(|problems| panic!("{problems:#?}"))
        .logs
}

fn problems(things: &str, source: &str) -> Vec<String> {
    let map = format!("map 1 1\n.\n{things}");
    let source = format!("let L = map(\"l.map\");\n{source}");
    match try_run(&[("l.map", &map)], &source, 0) {
        Ok(_) => panic!("it has a problem"),
        Err(problems) => problems,
    }
}

/// A thing that says when it comes, and a system that says when it is gone.
const FOE: &str = "struct Foe { n: u8 }
    @place fn foe(x: i16, y: i16, n: u8 = 1) -> Entity {
        log(n as i32);
        spawn(Foe { n: n })
    }
    fn count() -> i32 { let mut n: i32 = 0; for (Foe) { n += 1; } n }
    // Looks at one place until everything had its turn.
    fn stay(x: i16, y: i16) { for i in 0..20 { things.look(x, y); } }";

#[test]
fn values_come_from_the_level_or_the_declaration() {
    let source = "enum Mood { Calm, Angry }
        let BIG = 70000;
        @place(always) fn all(x: i16, y: i16, a: i32, b: Mood = Mood::Calm, c: fix = 0.5, d: bool = false) {
            log(x as i32); log(y as i32); log(a);
            log((b == Mood::Angry) as i32); log((c * 100.0) as i32); log(d as i32);
        }
        on start { things.open(L); }";
    let things = "thing all 300 5 a=BIG+1 b=Mood::Angry c=-1.5 d=true\nthing all 7 8 a=-9\n";
    assert_eq!(
        logs(things, source, 0),
        [7, 8, -9, 0, 50, 0, 300, 5, 70001, 1, -150, 1]
    );
}

#[test]
fn things_come_and_go_with_the_camera() {
    let source = format!(
        "{FOE} on start {{
            things.open(L); log(count());
            stay(0, 0); log(count());
            stay(1000, 0); log(count());
            stay(1000, 900); log(count());
            stay(0, 0); log(count());
        }}"
    );
    let things = "margin 16\nthing foe 100 50 n=5\nthing foe 1100 50 n=6\n";
    assert_eq!(logs(things, &source, 0), [0, 5, 1, 6, 1, 0, 5, 1]);
}

#[test]
fn the_margin_is_where_they_come() {
    // The screen of the PC is 320 pixels wide.
    let source = format!(
        "{FOE} on start {{
            things.open(L);
            for x in 0..200 {{ things.look(x, 0); if count() > 0 {{ log(x as i32); break; }} }}
        }}"
    );
    assert_eq!(logs("margin 48\nthing foe 400 9\n", &source, 0), [1, 33]);
}

#[test]
fn a_camera_that_glides_misses_nothing() {
    // Both ways, over a hundred things at different heights.
    let source = format!(
        "{FOE} on start {{
            things.open(L);
            let mut most: i32 = 0;
            for x in 0..3200 {{ things.look(x, 0); most = most.max(count()); }}
            for i in 0..40 {{ things.look(3200, 0); }}
            log(count()); log((most <= 8) as i32);
            for x in 0..3200 {{ things.look(3199 - x, 0); }}
            for i in 0..40 {{ things.look(0, 0); }}
            log(count());
        }}"
    )
    .replace("log(n as i32);", "");
    let things: String = (0..60)
        .map(|i| format!("thing foe {} {}\n", i * 60 + 10, i % 5 * 40))
        .collect();
    assert_eq!(logs(&format!("margin 32\n{things}"), &source, 0), [7, 1, 6]);
}

#[test]
fn what_the_game_took_away_stays_away() {
    let source = format!(
        "{FOE} fn slay() {{ for (e: Entity, Foe) {{ e.despawn(); }} }}
        on start {{
            things.open(L); stay(0, 0); slay();
            stay(0, 0); log(count()); stay(1000, 0); stay(0, 0); log(count());
            things.open(L); stay(0, 0); log(count());
        }}"
    );
    assert_eq!(logs("thing foe 9 9\n", &source, 0), [1, 0, 0, 1, 1]);
    // `again` waits for the camera to have been elsewhere.
    assert_eq!(
        logs("thing foe 9 9 again\n", &source, 0),
        [1, 0, 1, 1, 1, 1]
    );
}

#[test]
fn who_is_seen_stays() {
    // `Pos` is where something is on the screen, wherever it came from.
    let source = format!(
        "{FOE} fn walk(x: fix) {{ for (e: Entity, Foe) {{ e.add(Pos {{ x: x, y: 9.0 }}); }} }}
        on start {{
            things.open(L); stay(0, 0);
            walk(100.0); stay(1000, 0); log(count());
            walk(-300.0); stay(1000, 0); log(count());
            stay(0, 0); log(count());
        }}"
    );
    assert_eq!(logs("thing foe 9 9\n", &source, 0), [1, 1, 0, 1, 1]);
}

#[test]
fn always_is_wherever_the_camera_is() {
    let source = format!(
        "{FOE} on start {{ things.open(L); log(count()); stay(3000, 3000); log(count()); }}"
    );
    assert_eq!(logs("thing foe 9 9 always\n", &source, 0), [1, 1, 1]);
    let declared = source.replace("@place fn", "@place(always) fn");
    assert_eq!(logs("thing foe 9 9\n", &declared, 0), [1, 1, 1]);
    assert_eq!(logs("thing foe 9 9 near\n", &declared, 0), [0, 0]);
}

#[test]
fn a_thing_without_an_entity_happens_once() {
    let source = "@place fn bell(x: i16, y: i16) { log(x as i32); }
        fn stay(x: i16) { for i in 0..20 { things.look(x, 0); } }
        on start { things.open(L); stay(0); stay(1000); stay(0); }";
    assert_eq!(logs("thing bell 9 9\n", source, 0), [9]);
    assert_eq!(logs("thing bell 9 9 again\n", source, 0), [9, 9]);
}

#[test]
fn another_level_takes_the_things_of_the_first_away() {
    let source = format!(
        "let A = map(\"a.map\"); let B = map(\"b.map\"); let C = map(\"c.map\"); {FOE}
        on start {{
            things.open(A); stay(0, 0); things.open(B); log(count()); stay(0, 0); log(count());
            things.open(C); log(count()); stay(0, 0); things.open(A); stay(0, 0);
            things.clear(); stay(0, 0); log(count());
        }}"
    );
    let maps = [
        (
            "a.map",
            "map 1 1\n.\nthing foe 1 1 n=2\nthing foe 5 5 n=3\n",
        ),
        ("b.map", "map 1 1\n.\nthing foe 1 1 n=4\n"),
        ("c.map", "map 1 1\n.\n"),
    ];
    let logs = try_run(&maps, &source, 0).expect("it compiles").logs;
    assert_eq!(logs, [2, 3, 0, 4, 1, 0, 2, 3, 0]);
}

#[test]
fn full_levels_wait_for_room() {
    // There are 16 entities, and one is taken.
    let source = format!(
        "{FOE} struct Wall; on start {{
            let wall = spawn(Wall); things.open(L); stay(0, 0); log(count());
            wall.despawn(); stay(0, 0); log(count());
        }}"
    )
    .replace("log(n as i32);", "");
    let things = "thing foe 9 9\n".repeat(16);
    assert_eq!(logs(&things, &source, 0), [15, 16]);
}

#[test]
fn a_jump_makes_room_before_it_needs_it() {
    // There are 16 entities, and 12 things at each end of the level.
    let source = format!(
        "{FOE} on start {{
            things.open(L); things.look(0, 0); log(count());
            things.look(2000, 0); log(count());
        }}"
    )
    .replace("log(n as i32);", "");
    let things = "thing foe 9 9\n".repeat(12) + &"thing foe 2009 9\n".repeat(12);
    assert_eq!(logs(&things, &source, 0), [12, 12]);
}

#[test]
fn a_thing_is_a_function_too() {
    let source = format!("{FOE} on start {{ foe(1, 2, 3); stay(5000, 0); log(count()); }}");
    assert_eq!(logs("", &source, 0), [3, 1]);
    assert_eq!(logs("thing foe 9 9 n=8\n", &source, 0), [3, 1]);
}

#[test]
fn levels_without_things_can_be_opened() {
    let source = "on start { things.open(L); things.look(0, 0); things.clear(); log(1); }";
    assert_eq!(logs("", source, 0), [1]);
}

#[test]
fn problems_name_the_line_of_the_level() {
    let has = |things: &str, source: &str, wanted: &str| {
        let found = problems(things, source);
        assert!(found.iter().any(|m| m == wanted), "{found:#?}");
    };
    has("thing cat 1 1\n", FOE, "l.map:3: there is no thing `cat`");
    has(
        "\nthing foe 1 1 m=1\n",
        FOE,
        "l.map:4: `foe` has no value `m`",
    );
    let need = "@place fn cat(x: i16, y: i16, lives: u8) {}";
    has(
        "thing cat 1 1\n",
        need,
        "l.map:3: `cat` needs a value for `lives`",
    );
    for value in ["300", "\"a\"", "lives", "1+", "cat(1)"] {
        let found = problems(&format!("thing cat 1 1 lives={value}\n"), need);
        assert!(found[0].starts_with("l.map:3: "), "{found:#?}");
    }
    // The rest of its line is inside, so the file cannot be read.
    let open = problems("thing cat 1 1 lives=(1 near=2\n", need);
    assert!(open[0].starts_with("line 3: `lives`: a "), "{open:#?}");
}

#[test]
fn declarations_are_checked() {
    let has = |source: &str, wanted: &str| {
        let found = problems("", source);
        assert!(found.iter().any(|m| m.contains(wanted)), "{found:#?}");
    };
    has(
        "@place fn a() {}",
        "a map can only place `a` if it begins with its place",
    );
    has("@place fn a(x: i16, z: i16) {}", "it begins with its place");
    has("@place fn a(x: i16, y: u8) {}", "it begins with its place");
    has(
        "@place fn a(x: i16, y: i16) -> u8 { 1 }",
        "gives the `Entity` it made",
    );
    has("@place fn a(x: i16, y: i16, n: u8 = 256) {}", "256");
    has("@place(x) fn a(x: i16, y: i16) {}", "image");
    has(
        "@place fn a(x: i16, y: i16) { a(x, y); }",
        "may not call themselves",
    );
}

#[test]
fn things_do_not_open_levels() {
    let found = problems(
        "thing a 1 1\n",
        "@place fn a(x: i16, y: i16) { b(); } fn b() { things.open(L); } on start { b(); }",
    );
    assert_eq!(found, ["a thing cannot open or look at a level: a calls b"]);
    let found = problems(
        "thing a 1 1\n",
        "@place fn a(x: i16, y: i16) { wait(1); } system s { things.look(1, 1); } on start { things.open(L); }",
    );
    assert_eq!(found, ["a system cannot wait: s calls a calls wait"]);
    // A name like those of the library is no trouble.
    let found = problems(
        "thing __a 1 1\n",
        "@place fn __a(x: i16, y: i16) { things.open(L); } on start { things.open(L); }",
    );
    assert!(found[0].contains("__a calls __things_open"), "{found:?}");
}

#[test]
fn a_program_without_things_has_none_of_it() {
    let sources = [Source {
        name: "main.rv".into(),
        text: "on start { let e = spawn(Pos); e.despawn(); }".into(),
    }];
    let program = compile(&sources, &Levels(&[]), &options(Target::Pc)).expect("it compiles");
    let names = program.funcs.iter().map(|f| &f.name);
    let globals = program.globals.iter().map(|g| &g.name);
    let tables = program.tables.iter().map(|t| &t.name);
    for name in names.chain(globals).chain(tables) {
        let theirs = ["thing", "THING", "LEVEL", "__make"];
        assert!(!theirs.iter().any(|part| name.contains(part)), "{name}");
    }
}

#[test]
fn a_level_says_how_many_it_has() {
    let source = format!(
        "{FOE} @place fn bell(x: i16, y: i16) {{}}
        let NONE = map(\"none.map\");
        on start {{
            log(things.count(L, foe)); log(things.count(L, bell)); log(things.count(NONE, foe));
        }}"
    );
    let source = format!("let L = map(\"l.map\");\n{source}");
    let level = "map 1 1\n.\nthing foe 1 1\nthing bell 2 2\nthing foe 3 3\n";
    let maps = [("l.map", level), ("none.map", "map 1 1\n.\n")];
    let logs = try_run(&maps, &source, 0).expect("it compiles").logs;
    assert_eq!(logs, [2, 1, 0]);
    let found = problems("", "on start { log(things.count(L, 1)); }");
    assert_eq!(found, ["expected the name of a thing"]);
}

/// Runs what each thing names, once.
const DOORS: &str = "enum Area { Lake, Village }
    let GATE = 7;
    @place(always) fn door(x: i16, y: i16, to: script) { run(to); }
    fn warp(area: Area, x: i16, far: fix, open: bool) {
        log((area == Area::Village) as i32); log(x as i32); log((far * 2.0) as i32);
        log(open as i32);
    }
    fn say(words: text) { log(words.len() as i32); wait(1); log(-1); }
    fn rings(n: i16);
    on rings(n) { log(n as i32); }
    on rings(n) { log(n as i32 * 2); }
    fn shut() { log(0); }
    on start { things.open(L); }";

#[test]
fn a_script_can_be_a_call_with_constants() {
    let things = "thing door 1 0 to=warp(Area::Village, GATE + 1, -1.5, true) # out
thing door 2 0 to=say(\"No (one) is  here.\")
thing door 3 0 to=rings(4)
thing door 4 0 to=shut()
thing door 5 0 to=shut
";
    let logs = logs(things, DOORS, 5);
    assert_eq!(logs, [1, 8, -3, 1, 18, -1, 4, 8, 0, 0]);
}

#[test]
fn the_same_call_is_there_once() {
    let map = |doors: &str| format!("map 1 1\n.\n{doors}");
    let scripts = |doors: &str| {
        let files = [("l.map", &*map(doors))];
        let source = format!("let L = map(\"l.map\");\n{DOORS}");
        let sources = [Source {
            name: "main.rv".into(),
            text: source,
        }];
        let compiled = crate::compile_debug(&sources, &Levels(&files), &options(Target::Pc));
        compiled.expect("it compiles").1.scripts
    };
    let same = "thing door 1 0 to=rings(4)\nthing door 2 0 to=rings( 2 + 2 )\n";
    assert_eq!(scripts(same), ["rings(4)"]);
    let others = format!("{same}thing door 3 0 to=rings(5)\nthing door 4 0 to=shut\n");
    assert_eq!(scripts(&others), ["rings(4)", "rings(5)", "shut"]);
}

#[test]
fn a_call_that_cannot_be_made_is_told_at_its_line() {
    let source = format!("{DOORS} fn twice(n: i16) -> i16 {{ n * 2 }} let mut now: i16 = 0;");
    for (value, message) in [
        ("wrap(1)", "there is no function `wrap`"),
        ("rings(1, 2)", "`rings` takes 1 values, not 2"),
        ("rings", "`rings` takes values, so it is not a `script`"),
        ("rings(Area::Lake)", "expected `i16`, found `Area`"),
        ("rings(Area::Sea)", "`Area` has no `Sea`"),
        ("rings(99999)", "99999 does not fit in `i16`"),
        (
            "rings(now)",
            "this must be known when the program is compiled",
        ),
        (
            "rings(twice(2))",
            "this must be known when the program is compiled",
        ),
        ("twice(2)", "`twice` gives a value, so it is not a `script`"),
        ("color(1, 2, 3)", "expected `script`, found `color`"),
        (
            "start()",
            "`start` happens once, when the program begins; a program cannot call it",
        ),
    ] {
        let things = format!("thing door 1 0 to=shut\nthing door 1 0 to={value}\n");
        assert_eq!(problems(&things, &source), [format!("l.map:4: {message}")]);
    }
}

#[test]
fn a_map_of_one_machine_has_its_things() {
    let source = format!(
        "let L = map(if target.pc {{ \"l.map\" }} else {{ \"none.map\" }});
        {FOE}
        on start {{ log(things.count(L, foe) as i32); }}"
    );
    let map = "map 1 1\n.\nthing foe 1 0\nthing foe 9 0\n";
    let done = try_run(&[("l.map", map)], &source, 1);
    let done = done.unwrap_or_else(|problems| panic!("{problems:#?}"));
    assert_eq!(done.logs, [2]);
}
