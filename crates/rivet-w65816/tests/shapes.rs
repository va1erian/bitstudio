//! What a frame of `examples/shapes` costs, and where:
//! `cargo test -p rivet-w65816 --test shapes -- --nocapture`.
//!
//! `EndFrame` is left out: it mostly waits for the blank and copies in it.

mod common;

#[path = "../../rivet-m68k/tests/common/game.rs"]
mod game;

#[path = "../../rivet-m68k/tests/common/profile.rs"]
mod profile;

use common::{Bus, init_globals};
use profile::Profile;
use rivet_mir::{Program, Target};
use wdc65816_emu::core::Wdc65816;

const FRAMES: u64 = 3000;
/// 262 lines of 1364 master cycles, less the 40 of each that refresh the RAM
/// (fullsnes, "SNES Timing H/V Counters").
const FRAME_CYCLES: u64 = 262 * (1364 - 40);
/// Bytes of the sprite list in use, and its high table (`vars.s`).
const OAM_NEXT: usize = 0x38;
const OAM_HIGH: usize = 0x2200;

/// The function a label starts: a compiled one by its name in the source.
fn function(program: &Program, label: &str) -> Option<String> {
    if label.starts_with('@') {
        return None;
    }
    let index = label
        .strip_prefix('f')
        .and_then(|n| n.parse::<usize>().ok());
    let compiled = index.and_then(|index| program.funcs.get(index));
    Some(compiled.map_or(label.to_owned(), |f| f.name.clone()))
}

/// Where the listing puts `label`.
fn address(listing: &str, label: &str) -> u32 {
    let line = listing
        .lines()
        .find(|line| line.split_whitespace().nth(1) == Some(label));
    let line = line.unwrap_or_else(|| panic!("no {label}"));
    u32::from_str_radix(&line[..6], 16).expect("an address")
}

#[test]
fn a_frame_of_shapes_is_in_time() {
    let program = game::example("shapes", Target::Snes, 64);
    let rom = rivet_w65816::build(&program).unwrap_or_else(|e| panic!("{e}"));
    let mut profile = Profile::new(&rom.listing, |label| function(&program, label));
    let mut bus = Bus::new(&rom.bytes);
    init_globals(&program, &rom, &mut bus);
    let end_frame = address(&rom.listing, "rt_end_frame:");
    let start = rom.functions[program.entry.index()];
    let mut cpu = Wdc65816::new();
    let mut registers = cpu.registers().clone();
    registers.emulation_mode = false;
    registers.p = 0x04.into();
    registers.s = 0x1FFF;
    registers.d = 0;
    registers.dbr = 0x7E;
    registers.pbr = (start >> 16) as u8;
    registers.pc = start as u16;
    cpu.set_registers(registers);
    let (mut frame, mut from, mut most, mut total, mut late) = (0, 0, 0, 0, 0);
    while frame <= FRAMES {
        let mut registers = cpu.registers().clone();
        let pc = u32::from(registers.pbr) << 16 | u32::from(registers.pc);
        if pc == end_frame {
            // As if one blank had passed: back to the caller with 1 in A.
            let at = usize::from(registers.s);
            registers.pc = u16::from_le_bytes([bus.ram[at + 1], bus.ram[at + 2]]).wrapping_add(1);
            registers.pbr = bus.ram[at + 3];
            registers.s += 3;
            registers.a = 1;
            cpu.set_registers(registers);
            bus.ram[OAM_NEXT..OAM_NEXT + 2].fill(0);
            bus.ram[OAM_HIGH..OAM_HIGH + 32].fill(0);
            // The first frame is the setting up.
            if frame > 0 {
                let cost = bus.master - from;
                most = most.max(cost);
                total += cost;
                late += u64::from(cost > FRAME_CYCLES);
            }
            from = bus.master;
            frame += 1;
            continue;
        }
        let before = bus.master;
        cpu.tick(&mut bus);
        while cpu.is_mid_instruction() {
            cpu.tick(&mut bus);
        }
        if frame > 0 {
            profile.charge(pc, bus.master - before);
        }
    }
    let average = total / FRAMES;
    println!("a frame of {FRAME_CYCLES}: {average} on average, {most} at most, {late} late");
    profile.print(FRAMES);
    assert_eq!(late, 0, "frames that take too long");
}
