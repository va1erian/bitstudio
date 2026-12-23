//! Programs compiled from Rivet source, run on the emulated console and
//! compared with the PC machine.

mod common;

#[path = "common/console.rs"]
mod console;

#[path = "common/rivet.rs"]
mod rivet;

use rivet_machine::{Machine, Pad};
use rivet_mir::Target;

/// Which pixels of the number in the top-left corner are lit.
fn text(machine: &dyn Machine) -> Vec<bool> {
    let width = machine.size().0 as usize;
    let lit = |x: usize, y: usize| machine.picture()[(y * width + x) * 4] > 0x80;
    (0..8 * 40).map(|i| lit(i % 40, i / 40)).collect()
}

fn run(machine: &mut dyn Machine, frames: u32) {
    for _ in 0..frames {
        machine.step([Pad::default(); 2]).expect("the game runs");
    }
}

#[test]
fn screen_ticks_count_the_frames_as_on_pc() {
    // The number shown is frozen after 40 turns of the game loop, with music
    // playing so that the sound routine runs in every `EndFrame`.
    let source = "
        music TUNE { speed: 3, track { wave: square, volume: 12, notes: \"C4 E4 G4\" } }
        resource turns: u16 = 0;
        start { play_music(TUNE); }
        system show {
            turns += 1;
            if turns <= 40 { front.number(0, 0, screen.ticks as i32, 5); }
        }";
    let mut snes = console::boot(&rivet::program(source));
    let image = rivet_pc::build(&rivet::program_for(source, Target::Pc)).unwrap();
    let mut pc = rivet_pc::PcMachine::new(image);
    run(&mut snes.0, 100);
    run(&mut pc, 100);
    snes.shot("ticks");
    let shown = text(&snes.0);
    assert!(shown.contains(&true), "no number on screen");
    assert_eq!(shown, text(&pc));
}

#[test]
fn a_game_with_music_is_heard() {
    let source = "
        music TUNE { speed: 16, track { wave: square, volume: 12, notes: \"A4 C5 E5 A5\" } }
        start { play_music(TUNE); }";
    let mut snes = console::boot(&rivet::program(source));
    run(&mut snes.0, 30);
    // The pitch of one video frame in every eight, long after the start.
    let mut heard = Vec::new();
    let mut audio = Vec::new();
    for _ in 0..24 {
        run(&mut snes.0, 7);
        snes.0.take_audio(&mut audio);
        audio.clear();
        run(&mut snes.0, 1);
        snes.0.take_audio(&mut audio);
        let loudest = audio.iter().fold(0f32, |m, s| m.max(s[0].abs()));
        assert!(loudest > 0.05, "silent: {loudest}");
        let rises = audio
            .windows(2)
            .filter(|w| w[0][0] < 0.0 && w[1][0] >= 0.0)
            .count();
        heard.push(rises);
    }
    // The tune goes on: 440 Hz to 880 Hz is 7 to 15 periods a frame.
    let (low, high) = (heard.iter().min().unwrap(), heard.iter().max().unwrap());
    assert!(
        *low <= 9 && *high >= 13,
        "the notes do not change: {heard:?}"
    );
}

#[test]
fn every_row_written_before_the_first_frame_arrives_as_on_pc() {
    // Both maps filled whole before the first `EndFrame`, as a game's `start` does.
    let source = r#"
        start {
            for y in 0..32 {
                back.text(0, y, "88888888888888888888");
                front.text(20, y, "11111111111");
            }
        }"#;
    let mut snes = console::boot(&rivet::program(source));
    let image = rivet_pc::build(&rivet::program_for(source, Target::Pc)).unwrap();
    let mut pc = rivet_pc::PcMachine::new(image);
    run(&mut snes.0, 20);
    run(&mut pc, 20);
    snes.shot("rows");
    let lit = |m: &dyn Machine| -> Vec<bool> {
        let width = m.size().0 as usize;
        (0..224 * 248)
            .map(|i| m.picture()[(i / 248 * width + i % 248) * 4] > 0x80)
            .collect()
    };
    let (snes, pc) = (lit(&snes.0), lit(&pc));
    let wrong: Vec<usize> = (0..224)
        .filter(|y| snes[y * 248..][..248] != pc[y * 248..][..248])
        .collect();
    assert!(wrong.is_empty(), "lines that differ: {wrong:?}");
    assert!(snes.chunks(248 * 8).all(|row| row.contains(&true)));
}

#[test]
fn every_wave_has_the_asked_pitch_and_volume_zero_is_silent() {
    for wave in ["square", "pulse", "triangle", "saw", "noise"] {
        // 220 Hz for a second, then volume 0.
        let source = format!(
            "music TUNE {{ speed: 60, track {{ wave: {wave}, volume: 12, decay: 0, notes: \"A3 A3 A3 A3\" }} }}
             resource turns: u16 = 0;
             start {{ play_music(TUNE); }}
             system hush {{ turns += 1; if turns == 90 {{ stop_music(); }} }}"
        );
        let mut snes = console::boot(&rivet::program(&source));
        run(&mut snes.0, 30);
        let mut audio = Vec::new();
        snes.0.take_audio(&mut audio);
        audio.clear();
        run(&mut snes.0, 30);
        snes.0.take_audio(&mut audio);
        let mean = audio.iter().map(|s| s[0]).sum::<f32>() / audio.len() as f32;
        let loudest = audio.iter().fold(0f32, |m, s| m.max(s[0].abs()));
        let rises = audio
            .windows(2)
            .filter(|w| w[0][0] < mean && w[1][0] >= mean)
            .count();
        let seconds = audio.len() as f32 / 48_000.0;
        let pitch = rises as f32 / seconds;
        println!("{wave}: peak {loudest}, {pitch} Hz");
        assert!(loudest > 0.05, "{wave} is silent");
        if wave == "noise" {
            assert!(pitch > 500.0, "not noise: {pitch}");
        } else {
            assert!((200.0..240.0).contains(&pitch), "{wave}: {pitch} Hz");
        }
        run(&mut snes.0, 90);
        audio.clear();
        snes.0.take_audio(&mut audio);
        audio.clear();
        run(&mut snes.0, 30);
        snes.0.take_audio(&mut audio);
        let spread = audio
            .iter()
            .fold(0f32, |m, s| m.max((s[0] - audio[0][0]).abs()));
        assert!(spread < 0.01, "{wave} still sounds: {spread}");
    }
}

#[test]
fn random_numbers_are_the_same_as_on_pc() {
    let source = "start { for y in 0..20 { front.number(0, y, random(1000) as i32, 5); } }";
    let mut snes = console::boot(&rivet::program(source));
    let image = rivet_pc::build(&rivet::program_for(source, Target::Pc)).unwrap();
    let mut pc = rivet_pc::PcMachine::new(image);
    run(&mut snes.0, 30);
    run(&mut pc, 30);
    let lit = |m: &dyn Machine| -> Vec<bool> {
        let width = m.size().0 as usize;
        (0..160 * 48)
            .map(|i| m.picture()[(i / 48 * width + i % 48) * 4] > 0x80)
            .collect()
    };
    assert!(lit(&snes.0).contains(&true));
    assert_eq!(lit(&snes.0), lit(&pc));
}
