//! Stopping when a value changed.

use rivet_pc::debug::{Debugger, Outcome, Path, Reason, Watch};

use crate::inspect::everything;
use crate::support::*;

fn watch(path: &str) -> Watch {
    Watch {
        path: Path::parse(path).expect("a path"),
        stop: true,
    }
}

fn changed(watch: usize, from: &str, to: &str) -> Reason {
    Reason::Changed {
        watch,
        from: from.into(),
        to: to.into(),
    }
}

#[test]
fn a_changed_global_stops_at_the_next_statement() {
    let mut vm = debugger(game());
    let ignored = Watch {
        stop: false,
        ..watch("g")
    };
    vm.set_watches(&[ignored, watch("total")]);
    // `total` grows on line 21, which the next statement sees.
    assert_eq!(stop(&mut vm), changed(1, "0", "1"));
    assert_eq!(lines(&vm), [22]);
    assert_eq!(run(&mut vm), Outcome::Frame);
}

#[test]
fn a_local_counts_only_where_it_has_a_value() {
    let mut vm = debugger(game());
    vm.set_watches(&[watch("y")]);
    // `double` of 1 gives 2, seen on line 32; in the next frame 4.
    assert_eq!(stop(&mut vm), changed(0, "2", "4"));
    assert_eq!(lines(&vm), [32, 12]);
    assert_eq!(stop(&mut vm), changed(0, "4", "6"));
}

#[test]
fn arrays_and_entities_say_what_changed_in_them() {
    let (mut program, info) = everything();
    let store = |global, index, value| {
        rivet_mir::Stmt::SetElem(
            rivet_mir::GlobalId(global),
            c(index, rivet_mir::Ty::U16),
            c(value, rivet_mir::Ty::I32),
        )
    };
    program.funcs[1].body.extend([
        line(17),
        store(12, 2, 9),
        store(17, 1, 5 << 16),
        line(18),
        store(16, 1, 0),
        line(19),
        log(int(3)),
    ]);
    let mut vm = debugger((program, info));
    vm.set_watches(&[watch("foes.hp"), watch("who[Pos].x"), watch("nobody")]);
    assert_eq!(stop(&mut vm), changed(0, "[2] = 3", "[2] = 9"));
    assert_eq!(lines(&vm), [18]);
    // The entity dies: it has no value, which is no change.
    assert_eq!(run(&mut vm), Outcome::Frame);
}

#[test]
fn watches_survive_a_reset() {
    let mut vm: Debugger = debugger(game());
    vm.set_watches(&[watch("g")]);
    assert_eq!(stop(&mut vm), changed(0, "0", "1"));
    vm.reset();
    assert_eq!(stop(&mut vm), changed(0, "0", "1"));
    assert_eq!(lines(&vm), [12]);
}

#[test]
fn a_watch_stays_with_the_function_whose_local_it_means() {
    let (mut program, mut info) = game();
    // `count` gets a `y` of its own, which holds something else than
    // `double`'s where it has a value.
    let count = info.funcs[1].as_mut().expect("`count` is named");
    count.locals[0].name = "y".into();
    let ninety_nine = set(0, int(99));
    let end = program.funcs[1].body.len() - 2;
    program.funcs[1].body.insert(end, ninety_nine);
    let mut vm = debugger((program, info));
    vm.set_watches(&[watch("y")]);
    // Seen first in `double`, whose value goes from 2 to 4 a frame later.
    assert_eq!(stop(&mut vm), changed(0, "2", "4"));
    assert_eq!(lines(&vm), [32, 12]);
}

#[test]
fn a_change_is_told_where_a_breakpoint_is_too() {
    let mut vm = debugger(game());
    vm.set_watches(&[watch("total")]);
    vm.set_breakpoints(&[breakpoint(22)]);
    // `total` grows on line 21; line 22 both sees it and has the breakpoint.
    assert_eq!(stop(&mut vm), changed(0, "0", "1"));
    assert_eq!(lines(&vm), [22]);
    assert_eq!(run(&mut vm), Outcome::Frame);
}
