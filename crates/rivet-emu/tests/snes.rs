//! The Super Nintendo runs a hand-assembled ROM.

mod common;

use common::{centre, is_green, is_red, is_uniform, run};
use rivet_emu::{Snes, load};
use rivet_machine::{Button, Machine, Pad};
use rivet_mir::Target;

/// Sets the backdrop to red, or to green while portable A (the B button) is
/// held on pad one. LoROM, so the code at offset 0 runs at `$00:8000`.
fn rom() -> Vec<u8> {
    const CODE: &[u8] = &[
        0x78, //             sei
        0x18, 0xFB, //       clc : xce          ; native mode
        0xE2, 0x30, //       sep #$30           ; 8-bit registers
        0xA9, 0x8F, //       lda #$8F
        0x8D, 0x00, 0x21, // sta $2100          ; forced blank
        0x9C, 0x05, 0x21, // stz $2105          ; mode 0
        0x9C, 0x2C, 0x21, // stz $212C          ; no layers: backdrop only
        0x9C, 0x30, 0x21, // stz $2130
        0x9C, 0x31, 0x21, // stz $2131          ; no colour math
        0x9C, 0x33, 0x21, // stz $2133          ; 224 lines
        0x9C, 0x21, 0x21, // stz $2121          ; colour 0
        0xA9, 0x1F, //       lda #$1F
        0x8D, 0x22, 0x21, // sta $2122          ; red, low byte
        0x9C, 0x22, 0x21, // stz $2122
        0xA9, 0x0F, //       lda #$0F
        0x8D, 0x00, 0x21, // sta $2100          ; full brightness
        0xA9, 0x01, //       lda #$01
        0x8D, 0x00, 0x42, // sta $4200          ; read the pads each frame
        0xAD, 0x12, 0x42, // loop: lda $4212
        0x30, 0xFB, //             bmi loop     ; leave this blank
        0xAD, 0x12, 0x42, // wait: lda $4212
        0x10, 0xFB, //             bpl wait     ; next blank
        0xAD, 0x12, 0x42, // busy: lda $4212
        0x29, 0x01, //             and #$01
        0xD0, 0xF9, //             bne busy     ; pads being read
        0x9C, 0x21, 0x21, //       stz $2121
        0xAD, 0x19, 0x42, //       lda $4219    ; bit 7 is the B button
        0x30, 0x0C, //             bmi green
        0xA9, 0x1F, 0x8D, 0x22, 0x21, // $001F: red
        0xA9, 0x00, 0x8D, 0x22, 0x21, //
        0x80, 0xDA, //             bra loop
        0xA9, 0xE0, 0x8D, 0x22, 0x21, // green: $03E0
        0xA9, 0x03, 0x8D, 0x22, 0x21, //
        0x80, 0xCE, //             bra loop
    ];
    let mut rom = vec![0; 0x8000];
    rom[..CODE.len()].copy_from_slice(CODE);
    rom[0x7F00] = 0x40; // rti, for every interrupt
    rom[0x7FC0..0x7FD5].copy_from_slice(b"RIVET TEST           ");
    rom[0x7FD5] = 0x20; // LoROM
    rom[0x7FD7] = 0x05; // 32 KiB
    rom[0x7FD9] = 0x01; // North America
    for vector in (0x7FE4..0x8000).step_by(2) {
        rom[vector..vector + 2].copy_from_slice(&0xFF00u16.to_le_bytes());
    }
    rom[0x7FFC..0x7FFE].copy_from_slice(&0x8000u16.to_le_bytes());
    rom
}

#[test]
fn shows_the_backdrop_and_follows_the_pad() {
    let mut machine = Snes::new(rom()).expect("a valid ROM");
    assert_eq!(machine.size(), (256, 224));
    run(&mut machine, Pad::default(), 10);
    assert!(is_red(centre(&machine)), "{:?}", centre(&machine));
    assert!(is_uniform(&machine));

    let mut held = Pad::default();
    held.set(Button::A, true);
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
fn reset_powers_on_again_and_copier_headers_are_dropped() {
    let mut with_header = vec![0; 0x200];
    with_header.extend(rom());
    let mut machine = load(Target::Snes, with_header).expect("a valid ROM");
    run(machine.as_mut(), Pad::default(), 5);
    machine.reset();
    assert_eq!(centre(machine.as_ref()), [0, 0, 0]);
    run(machine.as_mut(), Pad::default(), 5);
    assert!(is_red(centre(machine.as_ref())));
}

#[test]
fn bad_roms_are_errors() {
    for bytes in [vec![], vec![0; 16], vec![0xA5; 0x7FFF], vec![0; 0x20000]] {
        assert!(Snes::new(bytes).is_err());
    }
}

/// The core would make as much save memory as the header asks for.
#[test]
fn save_memory_that_cannot_be_is_an_error() {
    for (size, fine) in [
        (3, true),
        (10, true),
        (11, false),
        (21, false),
        (255, false),
    ] {
        let mut bytes = rom();
        bytes[0x7FD8] = size;
        assert_eq!(Snes::new(bytes).is_ok(), fine, "{size}");
    }
}

/// A HiROM cartridge that begins with `sei`, and has a part of its game at `$7FC0`
/// that looks like a header with far too much save memory.
fn hirom(map_mode: u8) -> Vec<u8> {
    let mut bytes = vec![0; 0x10000];
    bytes[0x7FD5] = map_mode;
    bytes[0x7FD8] = 255;
    bytes[0x7FFC..0x7FFE].copy_from_slice(&0x9000u16.to_le_bytes());
    bytes[0x8000] = 0x78; // sei
    bytes[0xFFD5] = 0x31; // HiROM
    bytes[0xFFFC..0xFFFE].copy_from_slice(&0x8000u16.to_le_bytes());
    bytes
}

/// The core reads the header at `$FFC0` of such a cartridge, so only that one counts.
#[test]
fn what_looks_like_a_second_header_does_not_count() {
    for map_mode in 0x20..0x40 {
        assert!(Snes::new(hirom(map_mode)).is_ok(), "{map_mode:#x}");
    }
    // Both headers are as good now, and the core might take either.
    let mut both = hirom(0x20);
    both[0x1000] = 0x78;
    assert!(Snes::new(both).is_err());
    let mut too_much = hirom(0);
    too_much[0xFFD8] = 11;
    assert!(Snes::new(too_much).is_err());
}

#[test]
fn a_header_followed_by_garbage_does_not_panic() {
    let mut bytes = vec![0xFF; 0x10000];
    bytes[0xFFD5] = 0x31;
    if let Ok(mut machine) = Snes::new(bytes) {
        for _ in 0..3 {
            let _ = machine.step([Pad::default(); 2]);
        }
    }
}

/// Writes to the work memory and moves the stack before all else.
#[test]
fn a_test_sees_the_work_memory_and_the_stack() {
    const FIRST: &[u8] = &[
        0x78, 0x18, 0xFB, //       sei : clc : xce ; native mode
        0xE2, 0x30, //             sep #$30
        0xA2, 0xF0, 0x9A, //       ldx #$F0 : txs
        0xA9, 0x5A, //             lda #$5A
        0x8F, 0x34, 0x12, 0x7F, // sta.l $7F1234
    ];
    let mut rom = rom();
    rom.copy_within(..0x200, FIRST.len());
    rom[..FIRST.len()].copy_from_slice(FIRST);
    let mut machine = Snes::new(rom).expect("a valid ROM");
    run(&mut machine, Pad(0), 4);
    let inside = machine.look_inside().expect("a console");
    assert_eq!(inside.work_ram.len(), 128 * 1024);
    assert_eq!(inside.work_ram[0x1_1234], 0x5A);
    assert_eq!(inside.stack, 0xF0);
    // Looking changes nothing.
    assert_eq!(machine.look_inside(), Some(inside));
}
