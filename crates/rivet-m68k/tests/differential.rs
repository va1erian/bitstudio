//! Random programs, run compiled on the 68000 core and by the reference
//! interpreter: every global must end up the same.

mod common;
#[path = "common/generate.rs"]
mod generate;

use common::Machine;
use rivet_mir::Program;
use rivet_mir::interp::{Interp, NoHal};

fn check(program: &Program, what: &str) {
    let rom = rivet_m68k::build(program).unwrap_or_else(|e| panic!("{what}: {e}\n{program}"));
    let mut interp = Interp::new(program, NoHal);
    interp.call(program.entry, &[]);
    let mut machine = Machine::new(&rom);
    machine.call("game_init");
    machine.call("game_entry");
    for (i, expected) in interp.globals.iter().enumerate() {
        let actual = machine.global(program, i);
        assert_eq!(
            &actual, expected,
            "{what}: global {i} ({:?})\n{program}",
            program.globals[i].ty
        );
    }
}

/// `RIVET_SEEDS=from..to` runs other or more programs.
#[test]
fn random_programs_match_the_interpreter() {
    let range = std::env::var("RIVET_SEEDS").ok().and_then(|s| {
        let (from, to) = s.split_once("..")?;
        Some(from.parse().ok()?..to.parse().ok()?)
    });
    for seed in range.unwrap_or(0..1500u64) {
        check(&generate::program(seed), &format!("seed {seed}"));
    }
}
