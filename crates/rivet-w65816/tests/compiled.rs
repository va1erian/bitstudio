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
    let tune =
        "music TUNE { speed: 3, track { instrument: lead, volume: 12, notes: \"C4 E4 G4\" } }";
    let source = "
        let mut turns: u16 = 0;
        on start { play_music(TUNE); }
        system show {
            turns += 1;
            if turns <= 40 { front.number(0, 0, screen.ticks as i32, 5); }
        }";
    let mut snes = console::boot(&rivet::with_sounds(tune, source, Target::Snes));
    let image = rivet_pc::build(&rivet::with_sounds(tune, source, Target::Pc)).unwrap();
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
    let tune =
        "music TUNE { speed: 16, track { instrument: lead, volume: 12, notes: \"A4 C5 E5 A5\" } }";
    let source = "on start { play_music(TUNE); }";
    let mut snes = console::boot(&rivet::with_sounds(tune, source, Target::Snes));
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
        assert!(loudest > 0.03, "silent: {loudest}");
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
        on start {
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

/// The left channel of the next `frames` frames, without its constant part.
fn listen(snes: &mut console::Console, frames: u32) -> Vec<f32> {
    let mut audio = Vec::new();
    snes.0.take_audio(&mut audio);
    audio.clear();
    for _ in 0..frames {
        // It keeps only the last second.
        run(&mut snes.0, 1);
        snes.0.take_audio(&mut audio);
    }
    let mean = audio.iter().map(|s| s[0]).sum::<f32>() / audio.len() as f32;
    audio.iter().map(|s| s[0] - mean).collect()
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

/// How much of the sound has the frequency `hertz`, beside its loudness.
fn share(samples: &[f32], hertz: f32) -> f32 {
    let (mut re, mut im) = (0.0, 0.0);
    for (i, sample) in samples.iter().enumerate() {
        let phase = std::f64::consts::TAU * f64::from(hertz) * i as f64 / 48_000.0;
        re += f64::from(*sample) * phase.cos();
        im += f64::from(*sample) * phase.sin();
    }
    (re.hypot(im) * 2.0 / samples.len() as f64) as f32 / rms(samples)
}

#[test]
fn instruments_have_the_asked_pitch_and_end_with_the_music() {
    for instrument in ["lead", "strings", "brass", "piano", "noise"] {
        // 220 Hz for a second, then nothing.
        let tune = format!(
            "music TUNE {{ speed: 60, track {{ instrument: {instrument}, volume: 12, vibrato: 0, notes: \"A3 A3 A3 A3\" }} }}"
        );
        let source = "let mut turns: u16 = 0;
            on start { play_music(TUNE); }
            system hush { turns += 1; if turns == 90 { stop_music(); } }";
        let mut snes = console::boot(&rivet::with_sounds(&tune, source, Target::Snes));
        run(&mut snes.0, 30);
        let heard = listen(&mut snes, 30);
        let [below, own] = [110.0, 220.0].map(|hertz| share(&heard, hertz));
        println!(
            "{instrument}: {}, {own} at 220 Hz, {below} at 110",
            rms(&heard)
        );
        assert!(rms(&heard) > 0.01, "{instrument} is silent");
        if instrument == "noise" {
            assert!(own < 0.1, "not noise: {own}");
        } else {
            assert!(own > 0.3 && below < 0.1, "{instrument}: {own}, {below}");
        }
        run(&mut snes.0, 90);
        let after = rms(&listen(&mut snes, 30));
        assert!(after < 0.002, "{instrument} still sounds: {after}");
    }
}

/// The runtime leaves out what the sound processor still has of an instrument.
#[test]
fn a_note_after_a_rest_or_another_instrument_is_as_loud_as_the_first() {
    for notes in ["A3 . A3 .", "A3 A3 A3 A3", "A3 kick A3 kick"] {
        let tune = format!(
            "music TUNE {{ speed: 30, track {{ instrument: harp, volume: 15, notes: \"{notes}\" }} }}"
        );
        let source = "on start { play_music(TUNE); }";
        let mut snes = console::boot(&rivet::with_sounds(&tune, source, Target::Snes));
        let heard = listen(&mut snes, 180);
        // The notes start 60 frames apart, the first after the start.
        let start = heard.iter().position(|s| s.abs() > 0.02).expect("a note");
        let level = |step: usize| rms(&heard[start + step * 24_000..][..4_800]);
        let (first, third) = (level(0), level(2));
        println!("{notes}: {first}, {}, {third}", level(1));
        assert!(
            (third / first - 1.0).abs() < 0.2,
            "{notes}: {first}, {third}"
        );
        if notes.contains('.') {
            let rest = rms(&heard[start + 43_200..][..2_400]);
            assert!(rest < first / 10.0, "{notes}: {rest} in the rest");
        }
    }
}

#[test]
fn random_numbers_are_the_same_as_on_pc() {
    let source = "on start { for y in 0..20 { front.number(0, y, random(1000) as i32, 5); } }";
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

/// The variables of the voices and of the lines are neighbours.
#[test]
fn music_leaves_the_lines_of_the_picture_alone() {
    let picture = |start: &str| {
        let tune = "music TUNE { speed: 5, track { instrument: strings, notes: \"A3 C4\" }
            track { instrument: brass, notes: \"A2\" } }";
        let source = format!(
            "let G: gradient = gradient(0, color(0, 0, 0), 223, color(255, 128, 64));
             on start {{ {start} }}
             system sky {{ screen.gradient(G, 0); back.wave(0, 224, wave(3, 32), 1); }}"
        );
        let mut snes = console::boot(&rivet::with_sounds(tune, &source, Target::Snes));
        run(&mut snes.0, 90);
        snes.0.picture().to_vec()
    };
    let quiet = picture("");
    let colours: std::collections::HashSet<_> = quiet.chunks(4).collect();
    assert!(colours.len() > 20, "no gradient");
    assert!(quiet == picture("play_music(TUNE);"));
}
