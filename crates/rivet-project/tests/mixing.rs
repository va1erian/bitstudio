//! What is heard of effects that want each other's voices, and of music and effects
//! that a game turns down, on all machines.

mod common;

use common::machine;
use rivet_machine::{Pad, SAMPLE_RATE};
use rivet_project::{Target, Unsaved};
use rivet_sample::Wave;
use std::f64::consts::TAU;

const FRAME: usize = SAMPLE_RATE as usize / 60;

const SINE: &str = "instrument SINE { fm { algorithm: 7, operator { }
    operator { level: 127 } operator { level: 127 } operator { level: 127 } } }
    instrument HISS { note: \"C5\", fm { noise: true } }
    instrument HELD { sample { file: \"tone.wav\" } }
    instrument DRUM { note: \"C4\", sample { file: \"drum.wav\" } }\n";

/// The left channel of so many frames of a program with these sounds.
fn heard(sounds: &str, code: &str, target: Target, frames: usize) -> Vec<f64> {
    let tone = |i: usize| ((i as f64 * 880.0 / 22_000.0 * TAU).sin() * 28_000.0) as i16;
    let wave = |length: usize, repeat| {
        let samples = (0..length).map(tone).collect();
        let wave = Wave {
            rate: 22_000,
            samples,
            root: Some(69 * 16),
            repeat,
        };
        wave.to_bytes()
    };
    let files = Unsaved::from([
        (
            "src/sound.snd".into(),
            format!("{SINE}{sounds}").into_bytes(),
        ),
        ("tone.wav".into(), wave(11_000, Some(1000))),
        ("drum.wav".into(), wave(11_000, None)),
    ]);
    let mut machine = machine(code, &files, target);
    let mut audio = Vec::new();
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
        machine.take_audio(&mut audio);
    }
    audio.iter().map(|s| f64::from(s[0])).collect()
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

/// How far what is heard moves: an idle chip may rest away from 0.
fn swing(samples: &[f64]) -> f64 {
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    let power: f64 = samples.iter().map(|s| (s - mean).powi(2)).sum();
    (power / samples.len() as f64).sqrt()
}

/// The notes of a jingle of 55 frames, by name and frequency.
const JINGLE: [(&str, f64); 11] = [
    ("C5", 523.25),
    ("D5", 587.33),
    ("E5", 659.26),
    ("F5", 698.46),
    ("G5", 783.99),
    ("A5", 880.0),
    ("B5", 987.77),
    ("C6", 1046.5),
    ("D6", 1174.66),
    ("E6", 1318.51),
    ("F6", 1396.91),
];

/// Where a tone of `hertz` begins: a console takes some frames to start.
fn onset(audio: &[f64], hertz: f64) -> usize {
    let first = |at: usize| part(&audio[at..at + FRAME], hertz);
    let mut places = (0..audio.len() - FRAME).step_by(FRAME / 8);
    let most = places.clone().map(first).fold(0.0, f64::max);
    places
        .find(|at| first(*at) > most / 2.0)
        .expect("it begins")
}

/// How loud each note of the jingle is, from where the first one begins.
fn notes_of(audio: &[f64]) -> Vec<f64> {
    let onset = onset(audio, JINGLE[0].1);
    let note = |(number, (_, hertz)): (usize, &(&str, f64))| {
        let from = onset + (number * 5 + 1) * FRAME;
        part(&audio[from..from + 3 * FRAME], *hertz)
    };
    JINGLE.iter().enumerate().map(note).collect()
}

/// A tick of priority 0 in every frame, as a message box has it, takes a voice from
/// itself and never from the jingle.
#[test]
fn a_tick_in_every_frame_leaves_a_jingle_to_its_end() {
    let notes = JINGLE.map(|(name, _)| name).join(" ");
    for priority in [1, 2] {
        let sounds = format!(
            "sound JINGLE {{ instrument: SINE, volume: 15, speed: 5, priority: {priority},
                notes: \"{notes}\" }}
            sound TICK {{ instrument: SINE, volume: 12, speed: 2, priority: 0, notes: \"C2\" }}
            sound KEEP {{ instrument: HELD, notes: \"C4\" }}"
        );
        // With a recording a Mega Drive has one FM voice for effects instead of two.
        for keep in ["", "if now == 30000 { play(KEEP); }"] {
            let code = |tick: &str| {
                format!(
                    "let mut now: u16 = 0;
                    system go {{
                        if now == 10 {{ play(JINGLE); }}
                        {tick}
                        {keep}
                        now += 1;
                    }}"
                )
            };
            for target in Target::FLAT {
                let alone = notes_of(&heard(&sounds, &code(""), target, 130));
                let code = code("if now != 10 && now < 71 { play(TICK); }");
                let ticked = notes_of(&heard(&sounds, &code, target, 130));
                for (number, (alone, ticked)) in alone.iter().zip(&ticked).enumerate() {
                    let what = format!("{}, {priority}, `{keep}`, {number}", target.title());
                    assert!(*alone > 0.02, "{what}: not heard alone: {alone}");
                    assert!(*ticked > alone * 0.7, "{what}: {ticked} of {alone}");
                }
            }
        }
    }
}

/// A4 of the song and E6 of an effect, each held, with these before them.
fn mix(start: &str, target: Target) -> (f64, f64, f64) {
    let sounds = "music SONG { speed: 60, track { instrument: SINE, volume: 15,
            notes: \"A4 - - - - - - -\" } }
        sound BEEP { instrument: SINE, volume: 15, speed: 60, notes: \"E6 - - -\" }";
    let code = format!("on start {{ {start} play_music(SONG); play(BEEP); }}");
    let audio = heard(sounds, &code, target, 70);
    let held = &audio[20 * FRAME..60 * FRAME];
    (part(held, 440.0), part(held, 1318.51), swing(held))
}

fn decibels(full: f64, lower: f64) -> f64 {
    20.0 * (full / lower.max(1e-12)).log10()
}

#[test]
fn each_volume_holds_for_its_own_at_two_decibels_a_step() {
    for target in Target::FLAT {
        let what = target.title();
        let (song, effect, _) = mix("", target);
        assert!(song > 0.02 && effect > 0.02, "{what}: {song} {effect}");
        for (start, down) in [
            ("set_music_volume(10);", (10.0, 0.0)),
            ("set_effect_volume(10);", (0.0, 10.0)),
            ("set_music_volume(13); set_effect_volume(7);", (4.0, 16.0)),
            ("set_music_volume(15); set_effect_volume(99);", (0.0, 0.0)),
        ] {
            let (lower_song, lower_effect, _) = mix(start, target);
            for (full, lower, wanted) in
                [(song, lower_song, down.0), (effect, lower_effect, down.1)]
            {
                let found = decibels(full, lower);
                println!("{what}: {start} {found:.2} dB for {wanted}");
                // A Mega Drive's level steps are of 0.75 dB, and its DAC is coarse.
                assert!((found - wanted).abs() < 1.2, "{what}: {start} {found} dB");
            }
        }
        let (song_off, effect_on, _) = mix("set_music_volume(0);", target);
        assert!(song_off < song / 100.0, "{what}: {song_off} of {song}");
        assert!(decibels(effect, effect_on).abs() < 1.0, "{what}");
        let (song_on, effect_off, _) = mix("set_effect_volume(0);", target);
        assert!(effect_off < effect / 100.0, "{what}: {effect_off}");
        assert!(decibels(song, song_on).abs() < 1.0, "{what}");
    }
}

/// Every kind of note there is: FM, noise, a recording with pitches and a drum.
#[test]
fn volume_0_is_silence_and_15_changes_nothing() {
    let sounds = "music SONG { speed: 8,
            track { instrument: SINE, notes: \"A4 - C5 -\" }
            track { notes: \"HISS . HISS .\" }
            track { instrument: HELD, notes: \"C4 - - -\" }
            track { notes: \"DRUM . DRUM .\" } }
        sound RING { instrument: HELD, speed: 40, notes: \"E5\" }
        sound THUD { speed: 40, notes: \"DRUM -\" }
        sound CRASH { instrument: HISS, speed: 40, notes: \"C5\" }";
    let code = |start: &str| {
        format!(
            "let mut now: u16 = 0;
            on start {{ {start} play_music(SONG); }}
            system go {{
                if now == 20 {{ play(RING); play(THUD); }}
                if now == 70 {{ play(CRASH); }}
                now += 1;
            }}"
        )
    };
    for target in Target::FLAT {
        let what = target.title();
        let written = heard(sounds, &code(""), target, 120);
        let loud = swing(&written[10 * FRAME..]);
        let off = "set_music_volume(0); set_effect_volume(0);";
        let silent = heard(sounds, &code(off), target, 120);
        let rest = swing(&silent[10 * FRAME..]);
        assert!(rest < loud / 200.0, "{what}: {rest} of {loud}");
        let full = "set_music_volume(15); set_effect_volume(15);";
        let full = heard(sounds, &code(full), target, 120);
        // Sample for sample on the PC. A console takes a little while for the calls,
        // so its chips are not where they were; `rivet-w65816/src/spc/tests.rs` and
        // `rivet-compiler/src/tests/mixing.rs` compare what they are told.
        if target == Target::Pc {
            assert!(full == written, "{what}: not as without");
        } else {
            let found = decibels(loud, swing(&full[10 * FRAME..]));
            assert!(found.abs() < 0.2, "{what}: {found} dB");
        }
    }
}

/// A note that fades is silenced and raised again: it goes on where it would be, and
/// is not struck anew.
#[test]
fn a_silent_note_comes_back_where_it_would_be() {
    let sounds = "music SONG { speed: 60, track { instrument: SINE, volume: 15, decay: 1,
        notes: \"A4 - - - - -\" } }";
    let code = |start: &str| {
        format!(
            "let mut now: u16 = 0;
            on start {{ play_music(SONG); }}
            system go {{
                if now == 1 {{ {start} }}
                if now == 25 {{ set_music_volume(15); }}
                now += 1;
            }}"
        )
    };
    for target in Target::FLAT {
        let what = target.title();
        let written = heard(sounds, &code(""), target, 90);
        let muted = heard(sounds, &code("set_music_volume(0);"), target, 90);
        let start = onset(&written, 440.0);
        let level =
            |audio: &[f64], from: usize| part(&audio[start + from * FRAME..][..6 * FRAME], 440.0);
        let full = level(&written, 8);
        assert!(level(&muted, 8) < full / 100.0, "{what}: not silent");
        let found = decibels(level(&written, 35), level(&muted, 35));
        assert!(found.abs() < 1.0, "{what}: {found} dB after");
        assert!(decibels(full, level(&muted, 35)) > 5.0, "{what}: anew");
    }
}
