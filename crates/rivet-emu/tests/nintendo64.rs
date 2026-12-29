//! What the Nintendo 64 does with a small program of its own. The boot code of a cartridge
//! is that program: the console runs it from `$A4000040`.

use rivet_emu::Nintendo64;
use rivet_machine::{Button, Machine, Pad, Stick};

/// Sets up a picture of 320 pixels with 16 bits each at `$100000`. Prints `hi`, an end of
/// line and `o`. Plays 1024 samples of a half to the left and minus a half to the right.
/// Then it writes what the first pad says into the first two pixels, for ever.
///
/// Assembled with `clang -target mips-none-elf -march=mips2`. The registers are those of
/// libdragon: `src/vi.h`, `src/audio.c`, `src/joybus/joybus.c`, and `src/debug.c` for the text.
const PROGRAM: [u32; 64] = [
    // The picture: 16 bits, where it is, its width, and its half lines.
    0x3C08_A440, // lui  t0, $A440
    0x2409_3202, // li   t1, $3202
    0xAD09_0000, // sw   t1, 0(t0)
    0x3C0A_0010, // lui  t2, $0010
    0xAD0A_0004, // sw   t2, 4(t0)
    0x2409_0140, // li   t1, 320
    0xAD09_0008, // sw   t1, 8(t0)
    0x2409_020D, // li   t1, $20D
    0xAD09_0018, // sw   t1, $18(t0)
    // The text, sent below.
    0x3C08_B3FF, // lui  t0, $B3FF
    0x3C09_6869, // lui  t1, $6869
    0x3529_0A6F, // ori  t1, t1, $0A6F
    0xAD09_0020, // sw   t1, $20(t0)
    0x0000_0000, // nop
    0x2409_0004, // li   t1, 4
    // The samples, at $200000.
    0x3C0B_A020, // lui  t3, $A020
    0x240C_0400, // li   t4, 1024
    0x3C0D_4000, // lui  t5, $4000
    0x35AD_C000, // ori  t5, t5, $C000
    0xAD6D_0000, // sw   t5, 0(t3)
    0x258C_FFFF, // addiu t4, t4, -1
    0x1580_FFFD, // bnez t4, two back
    0x256B_0004, // addiu t3, t3, 4
    0xAD09_0014, // sw   t1, $14(t0)       the text goes out
    0x3C08_A450, // lui  t0, $A450
    0x2409_044F, // li   t1, 1103          one sample for so many ticks of 48.68 MHz
    0xAD09_0010, // sw   t1, $10(t0)
    0x2409_000F, // li   t1, 15
    0xAD09_0014, // sw   t1, $14(t0)
    0x2409_0001, // li   t1, 1
    0xAD09_0008, // sw   t1, 8(t0)
    0x3C09_0020, // lui  t1, $0020
    0xAD09_0000, // sw   t1, 0(t0)
    0x2409_1000, // li   t1, $1000
    0xAD09_0004, // sw   t1, 4(t0)
    // The pad: a block of 64 bytes at $300000 goes to its chip and back.
    0x3C08_A480, // lui  t0, $A480
    0x3C0B_A030, // lui  t3, $A030
    0x3C0C_1FC0, // lui  t4, $1FC0
    0x358C_07C0, // ori  t4, t4, $07C0
    0x3C0E_A010, // lui  t6, $A010
    0x3C09_FF01, // lui  t1, $FF01         from here on for ever
    0x3529_0401, // ori  t1, t1, $0401
    0xAD69_0000, // sw   t1, 0(t3)
    0x2409_FFFF, // li   t1, -1
    0xAD69_0004, // sw   t1, 4(t3)
    0x3C09_FE00, // lui  t1, $FE00
    0xAD69_0008, // sw   t1, 8(t3)
    0x2409_0001, // li   t1, 1
    0xAD69_003C, // sw   t1, $3C(t3)
    0x3C09_0030, // lui  t1, $0030
    0xAD09_0000, // sw   t1, 0(t0)
    0xAD0C_0010, // sw   t4, $10(t0)
    0x8D09_0018, // lw   t1, $18(t0)
    0x3129_0003, // andi t1, t1, 3
    0x1520_FFFD, // bnez t1, two back
    0x0000_0000, // nop
    0xAD0C_0004, // sw   t4, 4(t0)
    0x8D09_0018, // lw   t1, $18(t0)
    0x3129_0003, // andi t1, t1, 3
    0x1520_FFFD, // bnez t1, two back
    0x0000_0000, // nop
    0x8D69_0004, // lw   t1, 4(t3)
    0x1000_FFE9, // b    to where the block is written
    0xADC9_0000, // sw   t1, 0(t6)
];

/// A cartridge of one MiB with nothing but its boot code.
fn cartridge(code: &[u32]) -> Vec<u8> {
    let mut file = vec![0; 0x10_0000];
    file[..4].copy_from_slice(&0x8037_1240_u32.to_be_bytes());
    let code: Vec<u8> = code.iter().flat_map(|word| word.to_be_bytes()).collect();
    file[0x40..0x40 + code.len()].copy_from_slice(&code);
    file
}

fn console(code: &[u32]) -> Nintendo64 {
    Nintendo64::new(cartridge(code)).expect("it loads")
}

fn run(machine: &mut Nintendo64, pad: Pad, pictures: usize) {
    for _ in 0..pictures {
        machine.step([pad, Pad::default()]).expect("it runs");
    }
}

fn holding(button: Button) -> Pad {
    let mut pad = Pad::default();
    pad.set(button, true);
    pad
}

/// The colour that 16 bits of the console have on the screen.
fn colour(pixel: u16) -> [u8; 4] {
    let part = |shift: u16| {
        let part = u32::from(pixel >> shift & 31);
        ((part << 3) | (part >> 2)) as u8
    };
    [part(11), part(6), part(1), 255]
}

#[test]
fn files_that_are_no_cartridges_are_refused() {
    let problem = |file: Vec<u8>| {
        let refused = Nintendo64::new(file).err();
        refused.expect("it is refused").to_string()
    };
    assert!(problem(Vec::new()).contains("$80371240"));
    assert!(problem(vec![0; 0x2000]).contains("$80371240"));
    assert!(problem(cartridge(&[])[..0xFFF].to_vec()).contains("too short"));
    let mut large = cartridge(&[]);
    large.resize(64 * 1024 * 1024 + 1, 0);
    assert!(problem(large).contains("too large"));
}

#[test]
fn the_program_sees_the_buttons_and_the_stick() {
    let mut machine = console(&PROGRAM);
    run(&mut machine, Pad::default(), 2);
    assert_eq!(machine.picture()[..8], [colour(0), colour(0)].concat());
    let buttons = [
        (Button::A, 0x8000),
        (Button::B, 0x4000),
        (Button::C, 0x2000),
        (Button::Start, 0x1000),
        (Button::Up, 0x0800),
        (Button::Down, 0x0400),
        (Button::Left, 0x0200),
        (Button::Right, 0x0100),
        (Button::L, 0x0020),
        (Button::R, 0x0010),
        (Button::Y, 0x0008),
        (Button::Select, 0x0004),
    ];
    for (button, bit) in buttons {
        run(&mut machine, holding(button), 2);
        assert_eq!(machine.picture()[..4], colour(bit), "{button:?}");
    }
    let pushed = Pad::default().with_stick(Stick { x: 127, up: -127 });
    run(&mut machine, pushed, 2);
    // 90 to the right and 90 down.
    assert_eq!(machine.picture()[4..8], colour(0x5AA6));
}

#[test]
fn a_picture_that_is_switched_off_is_black() {
    let mut code = PROGRAM;
    // The picture is where the samples are, and the pad's bits say how it is shown: 2 in the
    // lowest two, from the stick, is on.
    code[3] = 0x3C0A_0020; // lui  t2, $0020
    code[39] = 0x3C0E_A440; // lui  t6, $A440
    let mut machine = console(&code);
    let pushed = Pad::default().with_stick(Stick { x: 0, up: 3 });
    run(&mut machine, pushed, 2);
    assert_eq!(machine.picture()[..4], colour(0x4000));
    run(&mut machine, Pad::default(), 2);
    assert_eq!(machine.picture(), [0, 0, 0, 255].repeat(320 * 240));
}

#[test]
fn the_sound_and_the_text_come_out() {
    let mut machine = console(&PROGRAM);
    run(&mut machine, Pad::default(), 4);
    assert_eq!(machine.take_log(), ["hi"], "the line after it is not over");
    let mut sound = Vec::new();
    machine.take_audio(&mut sound);
    let near = |sample: f32, level: f32| (sample - level).abs() < 0.01;
    let played = sound
        .iter()
        .filter(|[l, r]| near(*l, 0.5) && near(*r, -0.5));
    // 1024 samples at 44.1 kHz are some 1115 at 48 kHz, less the ends.
    let played = played.count();
    assert!((1050..1130).contains(&played), "{played}");
    // Four pictures take 3200, and the first one with sound may be a part of one.
    assert!((2700..3300).contains(&sound.len()), "{}", sound.len());
}

#[test]
fn a_reset_starts_the_program_again() {
    let mut machine = console(&PROGRAM);
    run(&mut machine, holding(Button::A), 3);
    machine.reset();
    assert_eq!(machine.picture(), [0, 0, 0, 255].repeat(320 * 240));
    assert!(machine.take_log().is_empty());
    run(&mut machine, Pad::default(), 3);
    assert_eq!(machine.take_log(), ["hi"]);
    assert_eq!(machine.picture()[..4], colour(0));
}

#[test]
fn garbage_does_not_bring_the_caller_down() {
    for word in [
        0xFFFF_FFFF,
        0x8C00_0001,
        0x4A28_0030,
        0xAC00_A440,
        0x0000_000D,
        0x1000_FFFF,
    ] {
        let mut machine = console(&[word; 1000]);
        for _ in 0..3 {
            // Whether it stops or goes on is the core's to say.
            let _ = machine.step([Pad::default(); 2]);
        }
        machine.reset();
        assert_eq!(machine.picture().len(), 320 * 240 * 4);
    }
}
