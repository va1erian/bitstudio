//! Recordings of the project, as each machine plays them.

mod common;

use common::machine;
use rivet_machine::{Button, Pad, SAMPLE_RATE};
use rivet_project::{Project, Target, Unsaved};
use rivet_sample::Wave;
use std::f64::consts::TAU;

const FRAME: usize = SAMPLE_RATE as usize / 60;

/// A sine of A4, half a second long.
fn sine(repeat: Option<usize>) -> Vec<u8> {
    let wave = |i: usize| ((i as f64 * 440.0 / 22_000.0 * TAU).sin() * 28_000.0) as i16;
    let samples = (0..11_000).map(wave).collect();
    let wave = Wave {
        rate: 22_000,
        samples,
        root: Some(69 * 16),
        repeat,
    };
    wave.to_bytes()
}

const INSTRUMENTS: &str = "
    instrument HELD { sample { file: \"held.wav\" } }
    instrument SHOT { note: \"A4\", sample { file: \"shot.wav\" } }
    sound LOW { instrument: HELD, volume: 15, speed: 60, notes: \"A4 -\" }
    sound HIGH { instrument: HELD, volume: 15, speed: 60, notes: \"A5 -\" }
    sound HIT { volume: 15, speed: 60, notes: \"SHOT -\" }
    sound FM { instrument: flute, volume: 15, speed: 60, notes: \"C6 -\" }
    music TUNE { speed: 60, track { instrument: flute, volume: 15, notes: \"C6 - - -\" } }";

/// Two seconds of a drum: noise, or a low tone that fades.
fn drum(noise: bool) -> Vec<u8> {
    let mut seed = 1_u32;
    let mut hiss = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as i16
    };
    let tone = |i: usize| {
        let time = i as f64 / 22_000.0;
        ((time * 60.0 * TAU).sin() * (-4.0 * time).exp() * 32_767.0) as i16
    };
    let sample = |i| if noise { hiss() } else { tone(i) };
    let wave = Wave {
        rate: 22_000,
        samples: (0..44_000).map(sample).collect(),
        root: Some(60 * 16),
        repeat: None,
    };
    wave.to_bytes()
}

/// A second of A4 held at `volumes.0` beside a drum at `volumes.1`, or alone.
fn beside(target: Target, volumes: (u8, u8), drum: Option<Vec<u8>>) -> Vec<f64> {
    let hit = if drum.is_some() { "DRUM -" } else { "." };
    let (held, struck) = volumes;
    let sounds = format!(
        "instrument HELD {{ sample {{ file: \"held.wav\" }} }}
        instrument DRUM {{ note: \"C4\", sample {{ file: \"drum.wav\" }} }}
        sound OTHER {{ instrument: HELD, notes: \"A5\" }}
        music BOTH {{
            speed: 60,
            track {{ instrument: HELD, volume: {held}, notes: \"A4 -\" }}
            track {{ volume: {struck}, notes: \"{hit}\" }}
        }}"
    );
    let files = Unsaved::from([
        ("src/sound.snd".into(), sounds.into_bytes()),
        ("held.wav".into(), sine(Some(1000))),
        ("drum.wav".into(), drum.unwrap_or_else(|| self::drum(false))),
    ]);
    played("on start { play_music(BOTH); }", &files, target, 80)
}

/// The left channel of a program that does `start`, from the first sound on.
fn heard(start: &str, target: Target, frames: usize) -> Vec<f64> {
    let files = Unsaved::from([
        ("src/sound.snd".into(), INSTRUMENTS.as_bytes().to_vec()),
        ("held.wav".into(), sine(Some(1000))),
        ("shot.wav".into(), sine(None)),
    ]);
    played(&format!("on start {{ {start} }}"), &files, target, frames)
}

/// The left channel of a program, from the first sound on.
fn played(source: &str, files: &Unsaved, target: Target, frames: usize) -> Vec<f64> {
    let mut machine = machine(source, files, target);
    let mut audio = Vec::new();
    while audio.len() < (frames + 240) * FRAME {
        machine.step([Pad(0); 2]).expect("it runs");
        machine.take_audio(&mut audio);
    }
    let mut mono: Vec<f64> = audio.iter().map(|s| f64::from(s[0])).collect();
    let mean = mono[mono.len() - 100..].iter().sum::<f64>() / 100.0;
    mono.iter_mut().for_each(|s| *s -= mean);
    let first = mono.windows(2).position(|w| (w[1] - w[0]).abs() > 0.004);
    let first = first.unwrap_or_else(|| panic!("{} is silent", target.title()));
    mono[first..first + frames * FRAME].to_vec()
}

fn power(samples: &[f64]) -> f64 {
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    samples.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / samples.len() as f64
}

/// The power of the part with this frequency, or one very near, and by how much of it
/// that is off.
fn part(samples: &[f64], hertz: f64) -> (f64, f64) {
    let length = samples.len() as f64;
    let at = |hertz: f64| {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, sample) in samples.iter().enumerate() {
            let turn = TAU * i as f64;
            // A Hann window keeps the parts out of each other.
            let value = sample * (1.0 - (turn / length).cos());
            let phase = turn * hertz / f64::from(SAMPLE_RATE);
            re += value * phase.cos();
            im += value * phase.sin();
        }
        2.0 * (re.hypot(im) / length).powi(2)
    };
    let best = |middle: f64, step: f64| {
        let offs = (-20..=20).map(|i| middle + f64::from(i) * step);
        let near = offs.map(|off| (at(hertz * (1.0 + off)), off));
        near.max_by(|a, b| a.0.total_cmp(&b.0))
            .expect("some are near")
    };
    // Between two steps of the first, some of the tone would count as something else.
    best(best(0.0, 0.0005).1, 0.000_025)
}

fn decibels(ratio: f64) -> f64 {
    10.0 * ratio.max(1e-12).log10()
}

/// It is held for longer than what was recorded, and then ends.
#[test]
fn a_sample_is_in_tune_and_held_and_ends() {
    let loud = power(&heard("play(LOW);", Target::Pc, 60)[4 * FRAME..]);
    for target in Target::FLAT {
        for (sound, hertz) in [("LOW", 440.0), ("HIGH", 880.0)] {
            let samples = heard(&format!("play({sound});"), target, 180);
            let note = &samples[40 * FRAME..100 * FRAME];
            let (own, off) = part(note, hertz);
            let rest = decibels((power(note) - own).abs() / own);
            let level = decibels(own / loud);
            println!(
                "{} {sound}: {level:.1} dB, {rest:.1} dB of it false, {off:.4} off",
                target.title()
            );
            // 0.3 % are 5 cents.
            assert!(off.abs() <= 0.003, "{} {sound}: {off} off", target.title());
            // The DAC gets steps at 10.5 kHz, and what they add to a sine is 18 dB
            // below one of 880 Hz. Nor has the Z80 any time to interpolate.
            let most = if target == Target::MegaDrive {
                -16.0
            } else {
                -34.0
            };
            assert!(rest < most, "{} {sound}: {rest} dB", target.title());
            assert!(level.abs() < 3.0, "{} {sound}: {level} dB", target.title());
            let end = decibels(power(&samples[150 * FRAME..]) / loud);
            assert!(
                end < -45.0,
                "{} {sound}: {end} dB in the end",
                target.title()
            );
        }
    }
}

#[test]
fn one_that_does_not_repeat_ends_by_itself() {
    for target in Target::FLAT {
        let samples = heard("play(HIT);", target, 60);
        let during = power(&samples[5 * FRAME..28 * FRAME]);
        let after = decibels(power(&samples[34 * FRAME..]) / during);
        assert!(part(&samples[5 * FRAME..28 * FRAME], 440.0).0 > during * 0.98);
        assert!(after < -45.0, "{}: {after} dB", target.title());
    }
}

/// Neither takes anything from the other.
#[test]
fn samples_sound_beside_songs_and_effects() {
    for target in Target::FLAT {
        let of = |start: &str| {
            let samples = heard(start, target, 80);
            let middle = &samples[30 * FRAME..70 * FRAME];
            [440.0, 1046.5].map(|hertz| part(middle, hertz).0)
        };
        let [alone, _] = of("play(LOW);");
        for other in ["play_music(TUNE);", "play(FM);"] {
            let [_, fm] = of(other);
            let both = of(&format!("{other} play(LOW);"));
            let changes = [both[0] / alone, both[1] / fm].map(decibels);
            println!("{} {other} {changes:.1?}", target.title());
            assert!(
                changes.iter().all(|c| c.abs() < 1.5),
                "{}: {changes:?}",
                target.title()
            );
        }
    }
}

/// Even if both are as loud as can be, when some of it is too loud together.
#[test]
fn a_drum_changes_neither_pitch_nor_level_of_a_held_sample() {
    for target in Target::FLAT {
        for volumes in [(15, 15), (12, 14)] {
            let of = |drum: Option<Vec<u8>>| {
                let samples = beside(target, volumes, drum);
                let note = &samples[10 * FRAME..70 * FRAME];
                (part(note, 440.0), power(note))
            };
            let ((alone, pitch), quiet) = of(None);
            for noise in [true, false] {
                let ((both, other), all) = of(Some(drum(noise)));
                let (change, off) = (decibels(both / alone), other - pitch);
                println!(
                    "{} {volumes:?}, noise {noise}: {change:.2} dB, {off:.5} off",
                    target.title()
                );
                assert!(change.abs() < 1.5, "{}: {change} dB", target.title());
                // 5 cents.
                assert!(off.abs() < 0.003, "{}: {off} off", target.title());
                assert!(all > quiet * 1.01, "{}: there is no drum", target.title());
            }
        }
    }
}

#[test]
fn every_button_of_the_example_plays_something() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/sampler");
    let project = Project::open(root).expect("a manifest");
    for target in Target::FLAT {
        let game = project.build(target).expect("it builds");
        for button in [Button::A, Button::B, Button::C, Button::Start] {
            let mut machine = game.machine().expect("it loads");
            let mut audio = Vec::new();
            for frame in 0..180 {
                let mut pad = Pad(0);
                pad.set(button, frame == 120);
                machine.step([pad, Pad(0)]).expect("it runs");
                machine.take_audio(&mut audio);
                if frame == 119 {
                    audio.clear();
                }
            }
            let left: Vec<f64> = audio.iter().map(|s| f64::from(s[0])).collect();
            let level = decibels(power(&left));
            assert!(level > -45.0, "{} {button:?}: {level} dB", target.title());
        }
    }
}

/// A frame that is late has its vertical interrupt in the middle of the program's work.
#[test]
fn a_blank_in_a_late_frame_changes_nothing_the_program_computes() {
    // Many frames of long sums, in a program that plays a recording meanwhile.
    let source = "let mut step: i32 = 0x1234_5678;
        on start {
            play_music(TUNE);
            // Only a blank after the first frame may interrupt.
            wait(1);
            let mut wrong: u16 = 0;
            for i in 0..30000 as u16 {
                if step + 0x1111_1111 != 0x2345_6789 { wrong += 1; }
            }
            front.number(1, 1, wrong as i32, 5);
            front.text(1, 3, \"DONE\");
        }";
    let files = Unsaved::from([
        ("src/sound.snd".into(), INSTRUMENTS.as_bytes().to_vec()),
        ("held.wav".into(), sine(Some(1000))),
        ("shot.wav".into(), sine(None)),
    ]);
    let pictures = [Target::Pc, Target::MegaDrive, Target::Snes].map(|target| {
        let mut machine = machine(source, &files, target);
        for _ in 0..600 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        let width = machine.size().0 as usize;
        let rows = machine.picture().chunks(width * 4).take(40);
        rows.flat_map(|row| row[..256 * 4].chunks(4).map(|p| p[0] > 200))
            .collect::<Vec<bool>>()
    });
    assert!(pictures[0].contains(&true), "it says what it found");
    for (target, picture) in [Target::MegaDrive, Target::Snes].iter().zip(&pictures[1..]) {
        assert!(picture == &pictures[0], "wrong on {}", target.title());
    }
}
