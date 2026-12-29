//! What a 3D game is heard to play: as loud on each side, as high and at the same time on
//! a PC and on both consoles.

mod common;

use common::machine;
use rivet_machine::{Machine, Pad, SAMPLE_RATE};
use rivet_project::{MANIFEST, Target, Unsaved};
use rivet_sample::Wave;
use std::f64::consts::TAU;

const FRAME: usize = SAMPLE_RATE as usize / 60;

/// Held notes of one frequency each, a falling one, noise and a recording.
const INSTRUMENTS: &str = "instrument SINE { fm { algorithm: 7, operator { }
    operator { level: 127 } operator { level: 127 } operator { level: 127 } } }
    instrument HISS { note: \"C5\", fm { noise: true } }
    instrument HELD { sample { file: \"tone.wav\" } }\n";

/// A machine with a program that has these sounds.
fn playing(sounds: &str, code: &str, target: Target) -> Box<dyn Machine> {
    let tone = |i: usize| ((i as f64 * 880.0 / 22_000.0 * TAU).sin() * 28_000.0) as i16;
    let wave = Wave {
        rate: 22_000,
        samples: (0..11_000).map(tone).collect(),
        root: Some(81 * 16),
        repeat: Some(1000),
    };
    let sounds = format!("{INSTRUMENTS}{sounds}");
    let files = Unsaved::from([
        (MANIFEST.into(), "title = \"Test\"\nkind = \"3d\"\n".into()),
        ("src/sound.snd".into(), sounds.into_bytes()),
        ("tone.wav".into(), wave.to_bytes()),
    ]);
    machine(code, &files, target)
}

/// What is heard on the left and on the right in so many frames of a program.
fn heard(sounds: &str, code: &str, target: Target, frames: usize) -> [Vec<f64>; 2] {
    let mut machine = playing(sounds, code, target);
    let mut audio = Vec::new();
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
        machine.take_audio(&mut audio);
    }
    [0, 1].map(|side| audio.iter().map(|sample| f64::from(sample[side])).collect())
}

/// How much of `samples` has the frequency `hertz`, as an amplitude.
fn part(samples: &[f64], hertz: f64) -> f64 {
    let length = samples.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, sample) in samples.iter().enumerate() {
        let turn = TAU * i as f64;
        // A Hann window keeps the parts out of each other.
        let value = sample * (1.0 - (turn / length).cos());
        let phase = turn * hertz / f64::from(SAMPLE_RATE);
        re += value * phase.cos();
        im += value * phase.sin();
    }
    re.hypot(im) * 2.0 / length
}

fn swing(samples: &[f64]) -> f64 {
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    let power: f64 = samples.iter().map(|s| (s - mean).powi(2)).sum();
    (power / samples.len() as f64).sqrt()
}

/// The frequency of a note of MIDI.
fn hertz(note: u8) -> f64 {
    440.0 * ((f64::from(note) - 69.0) / 12.0).exp2()
}

/// Whether two levels are within a decibel and a half of each other.
fn alike(a: f64, b: f64) -> bool {
    (a / b).log10().abs() * 20.0 < 1.5
}

#[test]
fn an_effect_is_as_loud_on_each_side_on_all_machines() {
    let sound = "sound HUM { instrument: SINE, volume: 15, speed: 60, notes: \"A4 -\" }";
    for (at, wanted) in [
        ("0.0, 0.0, 0.0", [1.0, 1.0]),
        ("5.0, 0.0, 0.0", [1.0 / 32.0, 0.25]),
        ("-5.0, 0.0, 0.0", [0.25, 1.0 / 32.0]),
        ("0.0, 0.0, 9.0", [0.01, 0.01]),
    ] {
        let code = format!("on start {{ space.play(HUM, vec({at}), 10.0); }}");
        for target in Target::SPACE {
            for (samples, wanted) in heard(sound, &code, target, 60).iter().zip(wanted) {
                let level = part(&samples[30 * FRAME..], 440.0) * 6.0;
                let near = (level - wanted).abs() < 0.05 * wanted + 0.003;
                assert!(near, "{at} on {}: {level} for {wanted}", target.title());
            }
        }
    }
}

#[test]
fn sixteen_notes_sound_at_once() {
    // A fifth apart from each other, and quiet enough to fit together.
    let notes = [
        "C2", "G2", "D3", "A3", "E4", "B4", "F#5", "C#6", "D2", "A2", "E3", "B3", "F#4", "C#5",
        "G#5", "D#6",
    ];
    let numbers = [
        36, 43, 50, 57, 64, 71, 78, 85, 38, 45, 52, 59, 66, 73, 80, 87,
    ];
    let track =
        |note: &&str| format!("track {{ instrument: SINE, volume: 9, notes: \"{note} -\" }}");
    let mut sounds = format!(
        "music SONG {{ speed: 60, {} }}\n",
        notes[..8].iter().map(track).collect::<String>()
    );
    let mut code = String::from("on start { play_music(SONG);");
    for (n, note) in notes[8..].iter().enumerate() {
        sounds += &format!(
            "sound S{n} {{ instrument: SINE, volume: 9, speed: 60, notes: \"{note} -\" }}\n"
        );
        code += &format!(" play(S{n});");
    }
    code += " }";
    for target in Target::SPACE {
        let [left, _] = heard(&sounds, &code, target, 90);
        // The chips have no exact place for every note.
        let level = |note: u8| {
            let near = (-3..4).map(|n| hertz(note) * (1.0 + f64::from(n) * 0.0004));
            let levels = near.map(|hertz| part(&left[30 * FRAME..], hertz) * 6.0);
            levels.fold(0.0, f64::max)
        };
        let levels = numbers.map(level);
        // Twelve decibels below the loudest.
        for (level, note) in levels.into_iter().zip(notes) {
            assert!(alike(level, 0.25), "{note} on {}: {level}", target.title());
        }
    }
}

#[test]
fn noise_and_recordings_are_as_loud_on_all_machines() {
    let sound = |instrument: &str, note: &str| {
        format!("sound HUM {{ instrument: {instrument}, speed: 60, notes: \"{note} -\" }}")
    };
    let kinds = [
        "HISS C4", "HISS C5", "HISS C6", "HISS C7", "HELD A5", "HELD A4",
    ];
    for kind in kinds {
        let (instrument, note) = kind.split_once(' ').expect("two words");
        let code = "on start { play(HUM); }";
        let [pc, consoles @ ..] = Target::SPACE.map(|target| {
            let [left, _] = heard(&sound(instrument, note), code, target, 60);
            swing(&left[30 * FRAME..])
        });
        let are_alike = consoles.iter().all(|console| alike(pc, *console));
        assert!(pc > 0.01 && are_alike, "{kind}: {pc}, {consoles:?}");
    }
}

#[test]
fn a_silent_layer_goes_on_and_comes_back() {
    let song = "music SONG { speed: 60,
        track { instrument: SINE, volume: 15, notes: \"A3 - - -\" }
        track { instrument: SINE, volume: 15, layer: 2, notes: \"A5 - - -\" } }";
    let code = "let mut now: u16 = 0;
        on start { play_music(SONG); }
        system turn {
            now += 1;
            if now == 60 { set_layer_volume(2, 0); }
            if now == 120 { set_layer_volume(2, 15); }
        }";
    for target in Target::SPACE {
        let [left, _] = heard(song, code, target, 180);
        let levels = |from: usize| {
            let samples = &left[from * FRAME..(from + 30) * FRAME];
            [220.0, 880.0].map(|hertz| part(samples, hertz) * 6.0)
        };
        for (from, upper) in [(20, 1.0), (80, 0.0), (140, 1.0)] {
            let [low, high] = levels(from);
            assert!((low - 1.0).abs() < 0.05, "{}: {low}", target.title());
            assert!((high - upper).abs() < 0.05, "{}: {high}", target.title());
        }
    }
}

/// A frame that takes a console many blanks does not hold up a song, and the song does not
/// disturb what the program works out.
#[test]
fn a_song_keeps_its_time_in_a_slow_game() {
    let song =
        "music SONG { speed: 6, track { instrument: SINE, notes: \"A4 . . . . . . . . .\" } }";
    let code = "on start { play_music(SONG); }
        fn mixed(a: i32, b: i32) -> i32 { (a / b) * 31 + a % b }
        system slow {
            let mut sum: i32 = 1;
            for n in 1..9000 {
                sum = mixed(sum, n as i32) + (((sum & 255) as fix) * 1.37) as i32 * sum;
            }
            log(sum);
        }";
    let log = |target, frames| {
        let mut machine = playing(song, code, target);
        let mut log = Vec::new();
        for _ in 0..frames {
            machine.step([Pad(0); 2]).expect("it runs");
            log.extend(machine.take_log());
        }
        log
    };
    let wanted = &log(Target::Pc3d, 3)[0];
    for target in [Target::Ps1, Target::Nintendo64] {
        let log = log(target, 330);
        assert!(
            log.len() > 10 && log.iter().all(|line| line == wanted),
            "{log:?}"
        );
        let [left, _] = heard(song, code, target, 330);
        keeps_its_time(&left);
    }
}

/// Whether a note begins once a second.
fn keeps_its_time(left: &[f64]) {
    // The frames in which it begins to sound.
    let loud: Vec<bool> = left
        .chunks(FRAME)
        .map(|frame| swing(frame) > 0.02)
        .collect();
    let starts = (1..loud.len()).filter(|at| loud[*at] && !loud[at - 1]);
    let starts: Vec<usize> = starts.collect();
    assert_eq!(starts.len(), 6, "{starts:?}");
    for two in starts.windows(2) {
        assert!((two[1] - two[0]).abs_diff(60) <= 1, "{starts:?}");
    }
}
