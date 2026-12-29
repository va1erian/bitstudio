//! The table a debug compile makes, and that the program does not change.

use rivet_mir::debug::{AssetKind, DebugInfo, FuncDebug, FuncKind, Kind, LocalInfo, LocalKind};
use rivet_mir::{Program, Stmt, Target};

use super::{Project, options, run, try_compile};
use crate::{Source, compile_debug};

fn debugged(source: &str) -> (Program, DebugInfo) {
    let sources = [Source {
        name: "main.rv".into(),
        text: source.into(),
    }];
    compile_debug(&sources, &Project, &options(Target::Pc))
        .unwrap_or_else(|problems| panic!("{problems:#?}"))
}

fn func<'a>(table: &'a DebugInfo, name: &str) -> &'a FuncDebug {
    let mut funcs = table.funcs.iter().flatten();
    funcs.find(|f| f.name == name).expect("the function")
}

/// The names of a function's locals with their ranges, in order.
fn ranges(table: &DebugInfo, name: &str) -> Vec<(String, u32, u32)> {
    let range = |l: &LocalInfo| (l.name.clone(), l.lines.0, l.lines.1);
    func(table, name).locals.iter().map(range).collect()
}

fn owned(expected: &[(&str, u32, u32)]) -> Vec<(String, u32, u32)> {
    expected
        .iter()
        .map(|(n, a, b)| ((*n).into(), *a, *b))
        .collect()
}

/// The lines a function stops at, in the order they are written in its code.
fn lines(program: &Program, table: &DebugInfo, name: &str) -> Vec<u32> {
    fn walk(body: &[Stmt], found: &mut Vec<u32>) {
        for stmt in body {
            match stmt {
                Stmt::Line(at) => found.push(at.line),
                Stmt::If(_, then, other) => {
                    walk(then, found);
                    walk(other, found);
                }
                Stmt::Loop { body, step, .. } => {
                    walk(body, found);
                    walk(step, found);
                }
                _ => {}
            }
        }
    }
    let named = |f: &Option<FuncDebug>| f.as_ref().is_some_and(|f| f.name == name);
    let at = table.funcs.iter().position(named).expect("the function");
    let mut found = Vec::new();
    walk(&program.funcs[at].body, &mut found);
    found
}

/// Every number in the table leads to what it names.
fn resolves(program: &Program, table: &DebugInfo) {
    assert_eq!(table.funcs.len(), program.funcs.len());
    for (func, debug) in program.funcs.iter().zip(&table.funcs) {
        let Some(debug) = debug else { continue };
        let expected = match debug.kind {
            FuncKind::Handler => format!("on {}", debug.name),
            _ => debug.name.clone(),
        };
        assert_eq!(func.name, expected);
        for local in &debug.locals {
            let id = match local.kind {
                LocalKind::Value(id, _) => id,
                LocalKind::Component { entity, .. } => entity,
            };
            assert!(id.index() < func.locals.len());
        }
    }
    for global in &table.globals {
        assert_eq!(program.globals[global.global.index()].name, global.name);
    }
    for component in &table.components {
        for field in &component.fields {
            if let Some(id) = field.global {
                let name = format!("{}.{}", component.name, field.name);
                assert_eq!(program.globals[id.index()].name, name);
            }
        }
    }
    if let Some(entities) = table.entities {
        assert_eq!(program.globals[entities.mask.index()].name, "__mask");
    }
    for system in &table.systems {
        let debug = table.funcs[system.func.index()].as_ref().expect("its own");
        assert_eq!(debug.kind, FuncKind::System);
    }
}

#[test]
fn globals_and_functions_are_numbered_after_pruning() {
    let (program, table) = debugged(
        "struct Unit { hp: u8, unused: u8 }
struct State { score: u16, never: u8 }
struct Ghost { unseen: u8 }
let mut dead: u8 = 0;
let mut state = State { score: 1 };
let mut list: [u8; 3] = [1, 2, 3];
fn gone() {}
fn used(a: u8) -> u8 { a }
system tick {
    for (u: mut Unit) { u.hp += used(1); }
    state.score += list[0] as u16;
    for (Ghost) {}
}
on start { spawn(Unit { hp: 2 }); }",
    );
    resolves(&program, &table);
    let names: Vec<_> = table.globals.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["state.score", "list"]);
    assert!(table.funcs.iter().flatten().all(|f| f.name != "gone"));
    let unit = table.components.iter().find(|c| c.name == "Unit");
    let unit = unit.expect("declared");
    assert!(unit.fields[0].global.is_some());
    assert!(table.components.iter().any(|c| c.name == "Sprite"));
    let ghost = table.components.iter().find(|c| c.name == "Ghost");
    assert_eq!(ghost.expect("declared").fields[0].global, None);
    let entities = table.entities.expect("there are some");
    let more = entities.more.expect("kept");
    assert_eq!(program.globals[more.index()].name, "__more");
    assert_eq!(table.funcs.iter().flatten().count(), 3);
}

#[test]
fn a_program_without_entities_has_names_still() {
    let (program, table) = debugged("let mut n: u8 = 0;\non start { n += 1; }");
    resolves(&program, &table);
    assert_eq!(table.globals.len(), 1);
    assert!(table.systems.is_empty());
    assert_eq!(table.components.len(), 4);
    // The library draws sprites, so the arrays are there all the same.
    assert!(table.entities.is_some());
}

#[test]
fn a_name_has_its_value_from_the_next_statement_to_the_end_of_its_scope() {
    let (program, table) = debugged(
        "fn f(p: u8) {
    let x: u8 = 1;
    let x = x + p;
    let long = x
        + 2
        + 3;
    {
        let inner = long;
        log(inner as i32);
    }
    for i in 0..3 { log(i as i32); }
    for j in 0..2 {
        let square = j * j;
        log(square as i32);
    }
    let last = 0;
}
on start { f(1); }",
    );
    resolves(&program, &table);
    let expected = owned(&[
        ("p", 1, 16),
        ("x", 3, 16),
        ("x", 4, 16),
        ("long", 7, 16),
        ("inner", 9, 9),
        ("i", 11, 11),
        ("j", 13, 14),
        ("square", 14, 14),
    ]);
    assert_eq!(ranges(&table, "f"), expected);
    let ids: Vec<_> = func(&table, "f")
        .locals
        .iter()
        .filter_map(|l| match l.kind {
            LocalKind::Value(id, _) => Some(id.0),
            LocalKind::Component { .. } => None,
        })
        .collect();
    assert_eq!(ids[0], 0, "the parameter");
    assert_ne!(ids[1], ids[2], "the two `x` are apart");
}

#[test]
fn what_shares_its_line_with_the_declaration_includes_it() {
    let (_, table) = debugged("on start {\n    let a = 1; log(a as i32);\n}");
    assert_eq!(ranges(&table, "start"), owned(&[("a", 2, 2)]));
}

#[test]
fn a_query_binds_its_names_and_a_system_lists_its_queries() {
    let (program, table) = debugged(
        "struct A { n: u8 }
struct B {}
let mut on_: bool = true;
system second if on_ {
    for (e: Entity, a: mut A, B) {
        a.n += 1;
        for (other: A, !B) {
            log(other.n as i32);
        }
    }
}
system first {
    let k = 1;
    log(k as i32);
}
on start { spawn(A { n: 1 }, B); }",
    );
    resolves(&program, &table);
    let second = func(&table, "second");
    let names: Vec<_> = second.locals.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["e", "a", "other"]);
    let component = |name: &str| {
        let at = table.components.iter().position(|c| c.name == name);
        at.expect("declared") as u16
    };
    assert!(matches!(
        second.locals[0].kind,
        LocalKind::Value(_, Kind::Entity)
    ));
    assert!(matches!(
        second.locals[1].kind,
        LocalKind::Component { component: c, .. } if c == component("A")
    ));
    assert_eq!(second.locals[1].lines, (6, 8));
    assert_eq!(second.locals[2].lines, (8, 8));
    let order: Vec<_> = table
        .systems
        .iter()
        .map(|s| program.funcs[s.func.index()].name.as_str())
        .collect();
    assert_eq!(order, ["second", "first"]);
    let system = &table.systems[0];
    assert!(system.conditional && !table.systems[1].conditional);
    let [outer, inner] = &system.queries[..] else {
        panic!("two queries: {:?}", system.queries);
    };
    assert_eq!((outer.at.line, inner.at.line), (5, 7));
    let with: Vec<_> = outer
        .with
        .iter()
        .map(|p| (p.component, p.mutable))
        .collect();
    assert_eq!(with, [(component("A"), true), (component("B"), false)]);
    assert!(outer.without.is_empty());
    assert_eq!(inner.without, [component("B")]);
}

#[test]
fn values_without_a_statement_of_their_own_get_a_line() {
    let source = "fn pick(a: u8) -> u8 {
    match a {
        0 => 1,
        1 => {
            2
        }
        _ => if a > 5 {
            3
        } else if a > 3 {
            4
        } else {
            5
        },
    }
}
on start { log(pick(2) as i32); }";
    let (program, table) = debugged(source);
    let found = lines(&program, &table, "pick");
    for line in [2, 3, 5, 7, 8, 9, 10, 12] {
        assert!(found.contains(&line), "no line {line} in {found:?}");
    }
    let normal = try_compile(source, Target::Pc).expect("compiles");
    let normal = format!("{:?}", normal.funcs);
    assert!(!normal.contains("line: 9 }"), "only when debugging");
}

#[test]
fn handlers_of_one_event_are_told_apart() {
    let (program, table) = debugged(
        "fn hit(n: u8);
on hit(first) { log(first as i32); }
on hit(second) { log(second as i32); }
on start { hit(1); }",
    );
    resolves(&program, &table);
    let handlers: Vec<_> = table
        .funcs
        .iter()
        .flatten()
        .filter(|f| f.name == "hit")
        .map(|f| (f.at.line, f.locals[0].name.as_str()))
        .collect();
    assert_eq!(handlers, [(2, "first"), (3, "second")]);
}

#[test]
fn enums_scripts_and_assets_have_their_kinds() {
    let (program, table) = debugged(
        "enum Mode { Menu, Play }
fn later() {}
let mut mode: Mode = Mode::Menu;
let mut next: script = none;
let mut when: fix = 1.5;
let PICTURE = image(\"a.png\", 8, 8);
let mut shown: image = PICTURE;
on start {
    mode = Mode::Play;
    next = later;
    log(mode as i32);
    log(when as i32);
    run(next);
    shown = PICTURE;
}",
    );
    resolves(&program, &table);
    assert_eq!(table.enums[0].name, "Mode");
    assert_eq!(table.enums[0].members, ["Menu", "Play"]);
    assert_eq!(table.scripts, ["later"]);
    let kinds: Vec<_> = table.globals.iter().map(|g| g.kind).collect();
    assert_eq!(
        kinds,
        [
            Kind::Enum(0),
            Kind::Script,
            Kind::Fix,
            Kind::Asset(AssetKind::Image)
        ]
    );
}

/// Takes the lines out, which a debug compile has more of.
fn without_lines(body: &mut Vec<Stmt>) {
    body.retain_mut(|stmt| {
        match stmt {
            Stmt::If(_, then, other) => {
                without_lines(then);
                without_lines(other);
            }
            Stmt::Loop { body, step, .. } => {
                without_lines(body);
                without_lines(step);
            }
            _ => {}
        }
        !matches!(stmt, Stmt::Line(_))
    });
}

#[test]
fn the_debug_program_does_what_the_normal_one_does() {
    let source = "struct P { n: u8 }
fn say(n: u8) -> u8 { log(n as i32); n }
fn pick(a: u8) -> u8 {
    match say(a) {
        0 => say(1) + say(2),
        1 => if a > 0 { say(3) } else { 0 },
        _ => if say(a) > 5 { 6 } else if say(a) > 2 { say(7) } else { 8 },
    }
}
system step {
    for (p: mut P) {
        p.n = say(1) + pick(p.n) + match p.n { 0 => 1, _ => 0 };
        let mut k: u8 = 0;
        while k < 3 && match k { 0 => true, _ => say(k) > 0 } { k += 1; }
        log(k as i32);
        let both = say(k) > 0 && match say(k) { 1 => true, _ => false };
        let chain = say(1) + if both { 1 } else if k > 2 { say(2) } else { 3 };
        log((chain + say(k)) as i32);
    }
}
on start { spawn(P { n: 0 }); spawn(P { n: 4 }); }";
    let normal = try_compile(source, Target::Pc).expect("compiles");
    let (debug, table) = debugged(source);
    resolves(&debug, &table);
    let (a, b) = (run(&normal, 4, &[]), run(&debug, 4, &[]));
    assert!(!a.logs.is_empty());
    assert_eq!(a.logs, b.logs);
    assert_eq!(a.calls, b.calls);
    // Apart from lines and shared places, they are one program.
    let (mut normal, mut debug) = (normal, debug);
    debug.funcs.iter_mut().for_each(crate::copies::merge);
    for program in [&mut normal, &mut debug] {
        program
            .funcs
            .iter_mut()
            .for_each(|f| without_lines(&mut f.body));
    }
    assert_eq!(format!("{normal:?}"), format!("{debug:?}"));
}
