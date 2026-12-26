//! Entities, queries, and what the systems cost.

use rivet_mir::debug::{ComponentInfo, EntityStore, QueryInfo, QueryPart, SystemInfo};
use rivet_mir::{FuncId, Ty};
use rivet_pc::debug::Outcome;

use crate::inspect::everything;
use crate::support::*;

#[test]
fn entities_that_exist_are_listed_with_their_fields() {
    let vm = debugger(everything());
    let entities = vm.entities();
    let slots: Vec<u16> = entities.iter().map(|e| e.slot).collect();
    assert_eq!(slots, [0, 1, 3]);
    let names: Vec<&str> = entities[2].components.iter().map(|c| &*c.name).collect();
    assert_eq!(names, ["Pos", "Dead"]);
    let pos = &entities[0].components[0];
    let wanted = [("x", "1.5"), ("near", "#1"), ("spare", "unused")];
    let wanted: Vec<_> = wanted
        .iter()
        .map(|(n, v)| (n.to_string(), v.to_string()))
        .collect();
    assert_eq!((pos.component, &pos.fields), (0, &wanted));
}

#[test]
fn components_above_bit_15_are_in_the_second_mask() {
    let (mut program, mut info) = everything();
    let more = rivet_mir::GlobalId(program.globals.len() as u16);
    program.globals.push(array("more", Ty::U16, 4, &[0, 2]));
    info.components.push(ComponentInfo {
        name: "High".into(),
        bit: 17,
        fields: Vec::new(),
    });
    info.entities = info.entities.map(|store| EntityStore {
        more: Some(more),
        ..store
    });
    let vm = debugger((program, info));
    let has: Vec<bool> = vm
        .entities()
        .iter()
        .map(|e| e.components.iter().any(|c| c.name == "High"))
        .collect();
    assert_eq!(has, [false, true, false]);
}

#[test]
fn queries_count_what_they_would_visit() {
    let (program, mut info) = everything();
    let part = |component, mutable| QueryPart { component, mutable };
    let query = |with, without| QueryInfo {
        at: at(11),
        with,
        without,
    };
    info.systems = vec![SystemInfo {
        func: FuncId(1),
        conditional: true,
        queries: vec![
            query(vec![part(0, true), part(1, false)], vec![2]),
            query(vec![part(0, false)], Vec::new()),
            query(vec![part(0, false)], vec![1]),
        ],
    }];
    let vm = debugger((program, info));
    let systems = vm.systems();
    let system = &systems[0];
    assert_eq!(
        (
            &*system.name,
            &*system.file,
            system.line,
            system.conditional
        ),
        ("look", "file.rv", 10, true)
    );
    let queries: Vec<(&str, u32)> = system
        .queries
        .iter()
        .map(|q| (&*q.text, q.matches))
        .collect();
    let wanted = [
        ("(mut Pos, Ball, !Dead)", 1),
        ("(Pos)", 3),
        ("(Pos, !Ball)", 2),
    ];
    assert_eq!(queries, wanted);
}

#[test]
fn systems_count_their_instructions_of_the_last_frame() {
    let mut vm = debugger(game());
    assert_eq!(vm.systems()[0].instructions, 0);
    assert_eq!(run(&mut vm), Outcome::Frame);
    let counted: Vec<u64> = vm.systems().iter().map(|s| s.instructions).collect();
    // `count` includes the call of `double`.
    assert!(counted[0] > counted[1] && counted[1] > 2, "{counted:?}");
    assert!(counted[0] + counted[1] < u64::from(vm.instructions()));
    // A frame that stops on the way counts the same.
    vm.set_breakpoints(&[breakpoint(11), breakpoint(31), breakpoint(22)]);
    while run(&mut vm) != Outcome::Frame {}
    let again: Vec<u64> = vm.systems().iter().map(|s| s.instructions).collect();
    assert_eq!(again, counted);
    vm.reset();
    assert_eq!(vm.systems()[0].instructions, 0);
}
