//! The vertical interrupt after every single instruction of a program that plays
//! sounds: the program must not notice, nor may the interrupt touch the voices while
//! the program does.

mod common;

use std::ops::Range;

use common::Machine;
use rivet_compiler::{Files, Font, Options, Source, compile};
use rivet_m68k::Rom;
use rivet_mir::{Program, Target};

const SOUNDS: &str = "
    music TUNE { speed: 1,
        track { instrument: lead, volume: 12, vibrato: 9, notes: \"A4 - C5 .\" }
        track { instrument: bass, volume: 12, slide: 3, decay: 1, notes: \"A2 - A3\" } }
    sound HIT { instrument: noise, volume: 12, speed: 2, notes: \"C5 C4\" }";

/// The same with a recording as the lead and one as a drum.
const SAMPLED: &str = "
    instrument high { sample { file: \"samples/lead.wav\", release: 8 } }
    instrument drum { sample { file: \"samples/kick.wav\", release: 3 } }
    music TUNE { speed: 1,
        track { instrument: high, volume: 12, vibrato: 9, notes: \"A4 - C5 .\" }
        track { instrument: bass, volume: 12, slide: 3, decay: 1, notes: \"A2 - A3\" } }
    sound HIT { instrument: drum, volume: 12, speed: 2, notes: \"C4 C4\" }";

const SOURCE: &str = "
    let mut sum: i32 = 1;
    let mut many: [i32; 16] = [0; 16];
    fn mixed(a: i32, b: i32, c: u16) -> i32 {
        many[c & 15] = a / (c as i32 + 3) - b % 1009;
        a * 31 ^ many[(c + 3) & 15]
    }
    system work {
        for i in 0..9 as u16 {
            sum = mixed(sum, i as i32, i);
            back.put(i as i16, 3, letter(97 + (sum & 15) as u8));
            play(HIT);
        }
        play_music(TUNE);
        front.number(0, 0, sum, 9);
        stop_music();
        play_music(TUNE);
    }";

/// Variables of the library that belong to the sounds.
const SOUND: [&str; 14] = [
    "__track",
    "__sound",
    "__repeats",
    "__step",
    "__wait",
    "__age",
    "__moves",
    "__level",
    "__pitch",
    "__told_volume",
    "__told_pitch",
    "__next_effect",
    "__sound_busy",
    "__sound_ticks",
];

/// Offsets in work RAM: `rt_vcount`, then `rt_noise_att`, `rt_voices` and from
/// `rt_sample_owner` to `rt_drum_owner` of `runtime/defs.s`.
const BLANKS: Range<usize> = 0x8010..0x8014;
const VOICES: [Range<usize>; 3] = [0x8032..0x8033, 0x8040..0x8070, 0x8430..0x8436];

/// The copy of a playfield, where no sound has anything to write.
const SHADOW: u32 = 0x00FF_0800;

/// The recordings of an example.
struct Recordings;

impl Files for Recordings {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/bricks");
        std::fs::read(format!("{folder}/{path}")).map_err(|error| error.to_string())
    }
}

fn program(sounds: &str) -> Program {
    let source = |name: &str, text: &str| Source {
        name: name.into(),
        text: text.into(),
    };
    let sources = [source("main.rv", SOURCE), source("sound.snd", sounds)];
    let options = Options {
        target: Target::MegaDrive,
        title: "TEST".into(),
        entities: 1,
        font: Font::default(),
        canvas: None,
        rate: Default::default(),
        pack_pictures: false,
    };
    compile(&sources, &Recordings, &options).unwrap_or_else(|problems| panic!("{problems:#?}"))
}

fn offset(rom: &Rom, symbol: &str) -> usize {
    (rom.symbols[symbol] & 0xFFFF) as usize
}

/// The variables of the sounds, and those of the functions that play them.
fn of_sounds(program: &Program, rom: &Rom) -> Vec<Range<usize>> {
    let mut places = VOICES.to_vec();
    for (i, global) in program.globals.iter().enumerate() {
        if SOUND.contains(&global.name.as_str()) {
            let from = offset(rom, &format!("g{i}"));
            let bytes = global.ty.bytes() * u32::from(global.len.unwrap_or(1));
            places.push(from..from + bytes.max(2) as usize);
        }
    }
    let functions = [
        "__sound_until",
        "__sound_tick",
        "__next_note",
        "__move",
        "__tell",
        "__swing",
        "__silence",
    ];
    for (f, func) in program.funcs.iter().enumerate() {
        if functions.contains(&func.name.as_str()) {
            for i in 0..func.locals.len() {
                let from = offset(rom, &format!("l{f}_{i}"));
                places.push(from..from + 4);
            }
        }
    }
    places
}

/// Interrupts the program where it is, as the console does, and returns once that is
/// over.
fn interrupt(machine: &mut Machine<'_>, vblank: u32) {
    let (pc, stack) = (machine.cpu.pc(), machine.cpu.stack_pointer());
    let status = machine.cpu.status_register();
    let frame = (stack & 0xFFFF) as usize;
    machine.bus.ram[frame - 6..frame - 4].copy_from_slice(&status.to_be_bytes());
    machine.bus.ram[frame - 4..frame].copy_from_slice(&pc.to_be_bytes());
    // The runtime uses the registers that keep the addresses of arrays for itself.
    let registers = machine.cpu.address_registers();
    let mut borrowed = registers;
    borrowed[2..].fill(SHADOW);
    let user = machine.cpu.user_stack_pointer();
    machine.cpu.set_address_registers(borrowed, user, stack - 6);
    machine.cpu.set_status_register(0x2600);
    machine.cpu.set_pc(vblank, &mut machine.bus);
    while machine.cpu.stack_pointer() != stack {
        machine.cpu.execute_instruction(&mut machine.bus);
    }
    assert_eq!(machine.cpu.pc(), pc);
    assert_eq!(machine.cpu.address_registers(), borrowed);
    machine.cpu.set_address_registers(registers, user, stack);
}

#[test]
fn a_program_can_be_interrupted_after_every_instruction() {
    let rom = interrupt_everywhere(&program(SOUNDS));
    assert!(!rom.symbols.contains_key("z80_looks_away"));
}

#[test]
fn a_program_with_samples_can_be_interrupted_after_every_instruction() {
    let rom = interrupt_everywhere(&program(SAMPLED));
    assert!(rom.symbols.contains_key("z80_looks_away"));
}

fn interrupt_everywhere(program: &Program) -> Rom {
    let rom = rivet_m68k::build(program).unwrap_or_else(|error| panic!("{error}"));
    let mut machine = Machine::new(&rom);
    machine.bus.io = true;
    machine.call("sound_init");
    machine.call("game_init");
    let sounds = of_sounds(program, &rom);
    let busy = program
        .globals
        .iter()
        .position(|g| g.name == "__sound_busy");
    let busy = offset(&rom, &format!("g{}", busy.expect("it is used"))) + 1;
    let counted = offset(&rom, "blank_count");
    let queued = offset(&rom, "rt_ym_head");
    // The first frame waits for a blank of its own.
    machine.call_until("game_entry", Some("hal_end_frame.spin"));
    let (mut free, mut held) = (0, 0);
    for step in 0..40_000 {
        // It is `hal_end_frame` that waits, and then the blank is for uploads.
        if machine.cpu.pc() == rom.symbols["hal_end_frame.spin"] {
            machine.bus.ram[BLANKS.end - 1] = machine.bus.ram[BLANKS.end - 1].wrapping_add(1);
        }
        machine.cpu.execute_instruction(&mut machine.bus);
        // There is no Z80 here to empty its queue, and `ym_write` waits for a full one.
        machine.bus.ram[queued] = 0;
        let before = machine.bus.ram.clone();
        let state = |machine: &Machine<'_>| {
            let cpu = &machine.cpu;
            let status = cpu.status_register();
            (cpu.data_registers(), cpu.address_registers(), status)
        };
        let registers = state(&machine);
        interrupt(&mut machine, rom.symbols["vblank"]);
        assert_eq!(state(&machine), registers, "step {step}");
        let is_busy = before[busy] != 0;
        *(if is_busy { &mut held } else { &mut free }) += 1;
        // What is below the stack pointer is nobody's.
        let end = (machine.cpu.stack_pointer() & 0xFFFF) as usize;
        let stack = end - 0x100..end;
        let changed = (0..before.len()).filter(|&at| before[at] != machine.bus.ram[at]);
        for at in changed {
            let allowed = BLANKS.contains(&at)
                || stack.contains(&at)
                || (counted..counted + 2).contains(&at)
                || !is_busy && sounds.iter().any(|place| place.contains(&at));
            assert!(allowed, "step {step}, busy {is_busy}: ${at:04X} changed");
        }
        // There is a blank about every 10000 instructions. Here some more count, so that
        // the song goes on, and the program goes on as if the others had not been.
        if step % 997 != 0 {
            machine.bus.ram = before;
        }
    }
    println!("{free} interrupts beside the sounds, {held} amid them");
    assert!(free > 5000 && held > 5000);
    rom
}
