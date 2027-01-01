//! What is seen of a stopped program.

use crate::support::*;
use rivet_pc::debug::{Debugger, Path, Reason, Variable, Watch};

fn pairs(variables: &[Variable]) -> Vec<(&str, &str)> {
    variables
        .iter()
        .map(|v| (v.name.as_str(), v.value.as_str()))
        .collect()
}

#[test]
fn a_later_declaration_hides_the_earlier_one() {
    let mut vm = debugger();
    run_to(&mut vm, "shadow");
    assert_eq!(pairs(&vm.locals(0)), [("a", "2")]);
    run_to(&mut vm, "hit");
    assert_eq!(pairs(&vm.locals(0)), [("a", "3")]);
    run_to(&mut vm, "handler");
    assert_eq!(pairs(&vm.locals(0)), [("n", "3")]);
    // The caller's, from where it waits.
    assert_eq!(pairs(&vm.locals(1)), [("a", "3")]);
}

#[test]
fn a_query_shows_its_entity_and_components() {
    let mut vm = debugger();
    run_to(&mut vm, "query-next");
    let locals = vm.locals(0);
    let names: Vec<&str> = locals.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(names, ["me", "at", "ball"]);
    assert_eq!(locals[0].value, show(&vm, "hero"));
    assert_eq!(pairs(&locals[1].children), [("x", "10.0"), ("y", "20.0")]);
    assert_eq!(pairs(&locals[2].children), [("speed", "3"), ("hits", "1")]);
    assert_eq!(show(&vm, "hero[Ball].speed"), "3");
}

#[test]
fn globals_of_every_sort() {
    let mut vm = debugger();
    run_to(&mut vm, "count-first");
    let globals = vm.globals();
    let found = |name: &str| {
        let global = globals.iter().find(|v| v.name == name);
        global.unwrap_or_else(|| panic!("no {name}: {globals:?}"))
    };
    assert_eq!(found("mode").value, "Mode::Idle");
    assert_eq!(found("ratio").value, "1.75");
    assert_eq!(found("frames").value, "0");
    let cells = found("cells");
    assert_eq!(cells.elements, Some(4));
    assert_eq!(cells.children[3].value, "4");
    assert_eq!(
        pairs(&found("score").children),
        [("points", "0"), ("bonus", "5")]
    );
    let hero = found("hero");
    assert!(hero.value.starts_with('#'), "{}", hero.value);
    let components: Vec<&str> = hero.children.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(components, ["Pos", "Ball"]);
}

/// The numbers of components of each entity.
fn entities(vm: &Debugger) -> Vec<Vec<String>> {
    let names =
        |e: rivet_pc::debug::Entity| e.components.into_iter().map(|c| c.name).collect::<Vec<_>>();
    vm.entities().into_iter().map(names).collect()
}

#[test]
fn entities_come_and_go_and_systems_count() {
    let mut vm = debugger();
    run_to(&mut vm, "second-spawn");
    assert_eq!(entities(&vm), [["Pos", "Ball"]]);
    run_to(&mut vm, "count-first");
    assert_eq!(entities(&vm).len(), 2);
    let names: Vec<_> = vm.systems().into_iter().map(|s| s.name).collect();
    assert_eq!(names, ["count", "drift", "pick", "ask", "reap"]);
    let drift = vm.systems().swap_remove(1);
    assert!(!drift.conditional && vm.systems()[3].conditional);
    let [query] = &drift.queries[..] else {
        panic!("one query: {:?}", drift.queries);
    };
    assert_eq!(query.text, "(mut Pos, mut Ball, !Mark)");
    assert_eq!((query.line, query.matches), (line("query"), 1));
    assert_eq!(drift.instructions, 0, "no frame has ended");
    run_to(&mut vm, "despawn");
    let systems = vm.systems();
    assert!(systems[0].instructions > 0 && systems[1].instructions > 0);
    // Only the condition of one that does not run is worked out.
    assert!(systems[4].instructions < systems[0].instructions);
    run_to(&mut vm, "after-wait");
    assert_eq!(entities(&vm), [["Pos", "Ball"]]);
}

#[test]
fn a_vec_is_one_value_with_three_inside() {
    let source = "struct Body { mass: u8 = 7, speed: vec = vec(1.0, 2.0, 3.0) }
let mut home: vec = vec(4.0, 5.0, 6.0);
let mut way: [vec; 2] = [vec(0.0, 1.0, 0.0); 2];
fn step(by: vec) {
    let v = by * 2.0;
    let v = v.x;                        //@hidden
    home.y = v;                         //@seen
}
on start { spawn(Body {}); step(vec(0.5, 0.0, 1.5)); log(home.dot(way[1]) as i32); }
system s { for (b: mut Body) { b.speed.z = 9.0; } }";
    let mut vm = debugger_in("title = \"Debugged\"\nkind = \"3d\"\n", source);
    let to = |vm: &mut Debugger, name: &str| {
        vm.set_breakpoints(&[breakpoint(line_in(source, name))]);
        stop(vm);
    };
    to(&mut vm, "hidden");
    let locals = vm.locals(0);
    assert_eq!(pairs(&locals), [("by", ""), ("v", "")]);
    let inside = [("x", "1.0"), ("y", "0.0"), ("z", "3.0")];
    assert_eq!(pairs(&locals[1].children), inside);
    assert_eq!(locals[1].children[2].path, "v.z");
    to(&mut vm, "seen");
    assert_eq!(pairs(&vm.locals(0)), [("by", ""), ("v", "1.0")]);
    for (path, value) in [
        ("home.z", "6.0"),
        ("way[1].y", "1.0"),
        ("#0[Body].speed.y", "2.0"),
        ("by.w", "`by` has no field `w`"),
    ] {
        assert_eq!(show(&vm, path), value, "{path}");
    }
    let entity = vm
        .evaluate(&Path::parse("#0").expect("a path"), 0)
        .expect("it is there");
    let body = &entity.children[0].children;
    assert_eq!(pairs(body), [("mass", "7"), ("speed", "")]);
    assert_eq!(body[1].children[0].path, "#0[Body].speed.x");
    // A watch tells which of the three changed.
    let watch = |path: &str| Watch {
        path: Path::parse(path).expect("a path"),
        stop: true,
    };
    vm.set_breakpoints(&[]);
    vm.set_watches(&[watch("#0[Body].speed")]);
    assert!(matches!(stop(&mut vm), Reason::Changed { .. }));
    assert_eq!(show(&vm, "#0[Body].speed.z"), "9.0");
}

#[test]
fn structs_open_wherever_they_are() {
    let source = "struct Place { x: i16 = 1, y: i16 = 2 }
struct Block { at: Place, n: u8 = 7 }
let mut blocks: [Block; 3] = [Block {}; 3];
struct Player { home: Place }
on start {
    spawn(Player {});
    blocks[1].at.x = 40;
    let mut b = blocks[1];
    b.at.y = 5;
    log((b.at.x + b.at.y) as i32 + b.n as i32);     //@here
    for i in 0..3 { log((blocks[i].at.x + blocks[i].at.y) as i32 + blocks[i].n as i32); }
    for (p: Player) { log((p.home.x + p.home.y) as i32); }
}";
    let mut vm = debugger_in("title = \"Debugged\"\n", source);
    vm.set_breakpoints(&[breakpoint(line_in(source, "here"))]);
    stop(&mut vm);
    for (path, value) in [
        ("blocks[1].at.x", "40"),
        ("blocks[2].n", "7"),
        ("blocks[1].at.z", "`blocks.at` has no field `z`"),
        ("b.at.y", "5"),
        ("#0[Player].home.y", "2"),
    ] {
        assert_eq!(show(&vm, path), value, "{path}");
    }
    let locals = vm.locals(0);
    assert_eq!(pairs(&locals), [("b", "")]);
    assert_eq!(pairs(&locals[0].children), [("at", ""), ("n", "7")]);
    let place = &locals[0].children[0].children;
    assert_eq!(pairs(place), [("x", "40"), ("y", "5")]);
    assert_eq!(place[1].path, "b.at.y");
}

#[test]
fn a_struct_is_hidden_with_all_its_fields() {
    let source = "struct Place { x: i16 = 1, y: i16 = 2 }
struct Block { at: Place, n: u8 = 7 }
let mut blocks: [Block; 3] = [Block {}; 3];
on start {
    let b = blocks[0]; let b = b.at; log(b.x as i32);     //@line
    let b = blocks[1];
    if b.n > 0 {
        let b = b.at;
        log(b.x as i32);                                  //@inside
    }
    log(b.n as i32);                                      //@after
    let b: i32 = 3;
    log(b);                                               //@number
}";
    let mut vm = debugger_in("title = \"Debugged\"\n", source);
    let place: &[&str] = &["x", "y"];
    for (name, wanted) in [
        ("line", place),
        ("inside", place),
        ("after", &["at", "n"]),
        ("number", &[]),
    ] {
        vm.set_breakpoints(&[breakpoint(line_in(source, name))]);
        stop(&mut vm);
        let locals = vm.locals(0);
        let names: Vec<&str> = locals.iter().map(|local| local.name.as_str()).collect();
        assert_eq!(names, ["b"], "{name}");
        let fields = locals[0].children.iter().map(|field| field.name.as_str());
        assert_eq!(fields.collect::<Vec<_>>(), wanted, "{name}");
    }
}
