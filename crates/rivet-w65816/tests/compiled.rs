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
