//! What is seen of a stopped program.

use crate::support::*;
use rivet_pc::debug::{Debugger, Variable};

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
