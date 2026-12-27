//! The Mega Drive runs a hand-assembled ROM.

mod common;

use common::{centre, is_green, is_red, is_uniform, run};
use rivet_emu::{MegaDrive, load};
use rivet_machine::{Button, Machine, Pad};
use rivet_mir::Target;

/// Sets the backdrop to red, or to green while B is held on pad one.
fn rom() -> Vec<u8> {
    const CODE: &[u16] = &[
        0x46FC, 0x2700, //                 move.w #$2700,sr
        0x41F9, 0x00C0, 0x0004, //         lea $C00004,a0      ; VDP control
        0x3010, //                         move.w (a0),d0      ; drop a half command
        0x30BC, 0x8004, //                 move.w #$8004,(a0)  ; mode 1
        0x30BC, 0x8144, //                 move.w #$8144,(a0)  ; display on, mode 5
        0x30BC, 0x8700, //                 move.w #$8700,(a0)  ; backdrop: colour 0
        0x30BC, 0x8C81, //                 move.w #$8C81,(a0)  ; 320 pixels wide
        0x30BC, 0x8F02, //                 move.w #$8F02,(a0)  ; step 2
        0x13FC, 0x0040, 0x00A1, 0x0009, // move.b #$40,$A10009 ; TH is an output
        0x13FC, 0x0040, 0x00A1, 0x0003, // move.b #$40,$A10003 ; TH high
        0x74FF, //                         moveq #-1,d2        ; colour shown
        0x323C, 0x000E, //           loop: move.w #$000E,d1    ; red
        0x0839, 0x0004, 0x00A1, 0x0003, // btst #4,$A10003     ; B, low when held
        0x6604, //                         bne.s set
        0x323C, 0x00E0, //                 move.w #$00E0,d1    ; green
        0xB242, //                    set: cmp.w d2,d1
        0x67EA, //                         beq.s loop
        0x3401, //                         move.w d1,d2
        0x20BC, 0xC000, 0x0000, //         move.l #$C0000000,(a0) ; CRAM address 0
        0x33C1, 0x00C0, 0x0000, //         move.w d1,$C00000
        0x60DA, //                         bra.s loop
    ];
    let mut rom = vec![0; 0x8000];
    rom[0..4].copy_from_slice(&0x00FF_FE00u32.to_be_bytes()); // stack
    for vector in 1..64 {
        let handler: u32 = if vector == 1 { 0x200 } else { 0x1F8 };
        rom[vector * 4..vector * 4 + 4].copy_from_slice(&handler.to_be_bytes());
    }
    rom[0x100..0x110].copy_from_slice(b"SEGA MEGA DRIVE ");
    rom[0x1F0..0x1F3].copy_from_slice(b"JUE");
    rom[0x1F8..0x1FA].copy_from_slice(&0x4E73u16.to_be_bytes()); // rte
    for (index, word) in CODE.iter().enumerate() {
        rom[0x200 + index * 2..][..2].copy_from_slice(&word.to_be_bytes());
    }
    rom
}

#[test]
fn shows_the_backdrop_and_follows_the_pad() {
    let mut machine = MegaDrive::new(rom()).expect("a valid ROM");
    assert_eq!(machine.size(), (320, 224));
    run(&mut machine, Pad::default(), 10);
    assert!(is_red(centre(&machine)), "{:?}", centre(&machine));
    assert!(is_uniform(&machine));

    let mut held = Pad::default();
    held.set(Button::B, true);
    run(&mut machine, held, 4);
    assert!(is_green(centre(&machine)), "{:?}", centre(&machine));
    run(&mut machine, Pad::default(), 4);
    assert!(is_red(centre(&machine)), "{:?}", centre(&machine));

    let mut audio = Vec::new();
    machine.take_audio(&mut audio);
    // 18 frames at 48 kHz.
    assert!((13_000..16_000).contains(&audio.len()), "{}", audio.len());
}

#[test]
fn reset_powers_on_again() {
    let mut machine = load(Target::MegaDrive, rom()).expect("a valid ROM");
    run(machine.as_mut(), Pad::default(), 5);
    machine.reset();
    assert_eq!(centre(machine.as_ref()), [0, 0, 0]);
    run(machine.as_mut(), Pad::default(), 5);
    assert!(is_red(centre(machine.as_ref())));
}

#[test]
fn bad_roms_are_errors() {
    for bytes in [vec![], vec![0; 16], vec![0xA5; 0x600], vec![0; 0x20000]] {
        assert!(MegaDrive::new(bytes).is_err());
    }
    assert!(load(Target::Pc, rom()).is_err());
}

/// The core would make as much save memory as the header asks for.
#[test]
fn save_memory_that_cannot_be_is_an_error() {
    let with = |first: u32, last: u32| {
        let mut bytes = rom();
        bytes[0x1B0..0x1B4].copy_from_slice(b"RA\xF8\x20");
        bytes[0x1B4..0x1B8].copy_from_slice(&first.to_be_bytes());
        bytes[0x1B8..0x1BC].copy_from_slice(&last.to_be_bytes());
        MegaDrive::new(bytes)
    };
    assert!(with(0x20_0001, 0x20_3FFF).is_ok());
    assert!(with(0x20_0001, 0xFFFF_FFFF).is_err());
    assert!(with(0x20_3FFF, 0x20_0001).is_err());
}

#[test]
fn a_header_followed_by_garbage_does_not_panic() {
    let mut bytes = vec![0xFF; 0x600];
    bytes[0x100..0x104].copy_from_slice(b"SEGA");
    if let Ok(mut machine) = MegaDrive::new(bytes) {
        for _ in 0..3 {
            let _ = machine.step([Pad::default(); 2]);
        }
    }
}

/// Writes to the work memory before all else.
#[test]
fn a_test_sees_the_work_memory_and_the_stack() {
    let first: Vec<u8> = [0x33FCu16, 0x5AA5, 0x00FF, 0x1234] // move.w #$5AA5,$FF1234
        .iter()
        .flat_map(|word| word.to_be_bytes())
        .collect();
    let mut rom = rom();
    rom.copy_within(0x200..0x400, 0x200 + first.len());
    rom[0x200..][..first.len()].copy_from_slice(&first);
    let mut machine = MegaDrive::new(rom).expect("a valid ROM");
    run(&mut machine, Pad(0), 4);
    let inside = machine.look_inside().expect("a console");
    assert_eq!(inside.work_ram.len(), 64 * 1024);
    assert_eq!(inside.work_ram[0x1234..0x1236], [0x5A, 0xA5]);
    assert_eq!(inside.stack, 0x00FF_FE00);
    // Looking changes nothing.
    assert_eq!(machine.look_inside(), Some(inside));
}
