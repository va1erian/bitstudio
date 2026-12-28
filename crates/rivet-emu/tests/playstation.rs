//! What the PlayStation does with programs that are not Rivet's. Those that are run in the
//! tests of `rivet-project`.

use rivet_emu::load;
use rivet_machine::Pad;
use rivet_mir::Target;

const BASE: u32 = 0x8001_0000;

/// A file with some instructions, and a header that says where they go and how many bytes
/// they are.
fn program(code: &[u32], address: u32, size: u32) -> Vec<u8> {
    let mut file = vec![0; 0x800];
    file[..8].copy_from_slice(b"PS-X EXE");
    for (at, value) in [(0x10, address), (0x18, address), (0x1C, size)] {
        file[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    file.extend(code.iter().flat_map(|word| word.to_le_bytes()));
    file
}

fn problem(file: Vec<u8>) -> String {
    let refused = load(Target::Ps1, file).err();
    refused.expect("it is refused").to_string()
}

#[test]
fn files_that_are_no_programs_are_refused() {
    assert!(problem(Vec::new()).contains("PS-X EXE"));
    assert!(problem(vec![0; 0x1000]).contains("PS-X EXE"));
    assert!(problem(program(&[0; 4], BASE, 0x800)).contains("cut off"));
    assert!(problem(program(&[0; 4], BASE, u32::MAX)).contains("cut off"));
    assert!(problem(program(&[0; 4], 0x801F_FFF8, 16)).contains("does not fit"));
    assert!(problem(program(&[0; 4], BASE + 2, 16)).contains("does not fit"));
}

#[test]
fn a_program_that_does_nothing_shows_black_and_is_silent() {
    // j $80010000; nop
    let code = [0x0800_4000, 0];
    let mut machine = load(Target::Ps1, program(&code, BASE, 8)).expect("it loads");
    let mut sound = Vec::new();
    for _ in 0..3 {
        machine.step([Pad::default(); 2]).expect("it runs");
        machine.take_audio(&mut sound);
    }
    assert_eq!(machine.size(), (320, 240));
    assert_eq!(machine.picture().len(), 320 * 240 * 4);
    // A picture takes the console a little longer than a 60th of a second.
    assert!((2300..2440).contains(&sound.len()), "{}", sound.len());
    assert!(sound.iter().all(|sides| *sides == [0.0; 2]));
    assert!(machine.take_log().is_empty());
}

#[test]
fn garbage_does_not_bring_the_caller_down() {
    for word in [
        0xFFFF_FFFF,
        0x8C00_0001,
        0x4A28_0030,
        0xAC00_1F80,
        0x0000_000D,
    ] {
        let mut machine = load(Target::Ps1, program(&[word; 512], BASE, 2048)).expect("it loads");
        for _ in 0..3 {
            // Whether it stops or goes on is the core's to say.
            let _ = machine.step([Pad::default(); 2]);
        }
        machine.reset();
        assert_eq!(machine.picture().len(), 320 * 240 * 4);
    }
}
