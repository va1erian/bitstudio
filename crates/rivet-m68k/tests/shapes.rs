//! What a frame of `examples/shapes` costs, and where:
//! `cargo test -p rivet-m68k --test shapes -- --nocapture`.
//!
//! `EndFrame` is left out: it mostly waits for the blank and copies in it.

mod common;

#[path = "common/game.rs"]
mod game;

#[path = "common/profile.rs"]
mod profile;

use common::Machine;
use profile::Profile;
use rivet_mir::{Program, Target};

const FRAMES: u64 = 3000;
/// 262 lines of 488 cycles.
const FRAME_CYCLES: u64 = 127_856;

/// The function a label starts: a compiled one by its name in the source.
fn function(program: &Program, label: &str) -> Option<String> {
    let digits = |prefix| label.strip_prefix(prefix)?.parse::<usize>().ok();
    if digits("x").is_some() || label.starts_with('.') {
        return None;
    }
    let compiled = digits("fn").and_then(|index| program.funcs.get(index));
    Some(compiled.map_or(label.to_owned(), |f| f.name.clone()))
}

#[test]
fn a_frame_of_shapes_is_in_time() {
    let program = game::example("shapes", Target::MegaDrive, 64);
    let rom = rivet_m68k::build(&program).unwrap_or_else(|e| panic!("{e}"));
    let mut profile = Profile::new(&rom.listing, |label| function(&program, label));
    let mut machine = Machine::new(&rom);
    machine.bus.io = true;
    machine.call("sound_init");
    machine.call("game_init");
    machine.call_until("game_entry", Some("hal_end_frame"));
    let end_frame = rom.symbols["hal_end_frame"];
    let drawn = (rom.symbols["rt_sprite_n"] & 0xFFFF) as usize;
    let (mut frame, mut cost, mut most, mut total, mut late) = (0, 0, 0, 0, 0);
    while frame < FRAMES {
        let pc = machine.cpu.pc();
        if pc == end_frame {
            // As if one blank had passed: back to the caller with 1 in d0.
            let stack = machine.cpu.supervisor_stack_pointer();
            let back = machine.bus.read(stack, 4);
            let mut registers = machine.cpu.data_registers();
            registers[0] = 1;
            machine.cpu.set_data_registers(registers);
            machine.cpu.set_supervisor_stack_pointer(stack + 4);
            machine.cpu.set_pc(back, &mut machine.bus);
            machine.bus.ram[drawn..drawn + 2].fill(0);
            most = most.max(cost);
            total += cost;
            late += u64::from(cost > FRAME_CYCLES);
            cost = 0;
            frame += 1;
            continue;
        }
        let cycles = u64::from(machine.cpu.execute_instruction(&mut machine.bus));
        profile.charge(pc, cycles);
        cost += cycles;
    }
    let average = total / FRAMES;
    println!("a frame of {FRAME_CYCLES}: {average} on average, {most} at most, {late} late");
    profile.print(FRAMES);
    assert_eq!(late, 0, "frames that take too long");
}
