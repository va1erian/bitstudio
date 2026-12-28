//! The synthesiser, driven through the hardware operations.

mod common;

use common::*;
use rivet_machine::Machine;
use rivet_mir::assets::{Assets, Glyphs, LETTERS};
use rivet_mir::instruments::{FmPatch, Operator, Sample, Timbre};
use rivet_mir::space::Space;
use rivet_mir::{HalOp, Stmt, Target, Ty};

/// One operator alone, held: a sine.
const SINE: i32 = 0;
/// Operators that bend each other into very many harmonics, held.
const BRIGHT: i32 = 1;
const NOISE: i32 = 2;
/// Four sines at once, louder than a channel can be.
const LOUD: i32 = 3;
/// A sine that falls by itself.
const PLUCK: i32 = 4;
/// A recording of a sine of A4, held and one that ends after half a second.
const HELD: i32 = 5;
const SHOT: i32 = 6;
const A4: i32 = 69 * 16;

fn instruments() -> Vec<Timbre> {
    let held = Operator {
        attack: 31,
        decay: 0,
        sustain: 0,
        fade: 0,
        release: 9,
        level: 0,
        multiple: 1,
        detune: 0,
        scaling: 0,
    };
    let off = Operator { level: 127, ..held };
    let bending = Operator { level: 20, ..held };
    let falling = Operator {
        decay: 14,
        sustain: 8,
        fade: 10,
        ..held
    };
    let patch = |algorithm, feedback, operators| {
        Timbre::Patch(FmPatch {
            algorithm,
            feedback,
            operators,
        })
    };
    vec![
        patch(7, 0, [off, off, off, held]),
        patch(0, 5, [bending, bending, bending, held]),
        Timbre::Noise,
        patch(7, 0, [held; 4]),
        patch(7, 0, [off, off, off, falling]),
        recording(4400, Some(400)),
        recording(11_000, None),
    ]
}

/// A sine of 50 samples a period, `length` long.
fn recording(length: usize, repeat: Option<u32>) -> Timbre {
    let wave = |i: usize| (i as f64 / 50.0 * std::f64::consts::TAU).sin() * 30_000.0;
    Timbre::Sample(Sample {
        samples: (0..length).map(|i| wave(i) as i16).collect(),
        rate: 22_000,
        root: A4 as u16,
        repeat,
        release: 8,
    })
}

fn voice(number: i32, instrument: i32, pitch: i32, volume: i32) -> Stmt {
    hal(HalOp::Voice, &[number, instrument, pitch, volume])
}

/// The channel of `frames` frames, which is the same on both sides. Each element of `script` runs at the
/// start of one frame.
fn play(script: Vec<Vec<Stmt>>, frames: usize) -> Vec<f32> {
    let mut body = Vec::new();
    for statements in script {
        body.extend(statements);
        body.push(end_frame());
    }
    let mut program = once(&[Ty::U16], body);
    program.assets.instruments = instruments();
    let mut vm = machine(&program);
    let mut audio = Vec::new();
    for _ in 0..frames {
        step(&mut vm);
        vm.take_audio(&mut audio);
    }
    assert_eq!(audio.len(), frames * 800);
    assert!(audio.iter().all(|s| s[0] == s[1]));
    audio.iter().map(|s| s[0]).collect()
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |max, s| max.max(s.abs()))
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

fn largest_jump(samples: &[f32]) -> f32 {
    samples
        .windows(2)
        .fold(0.0, |max, w| max.max((w[1] - w[0]).abs()))
}

/// Upward zero crossings.
fn crossings(samples: &[f32]) -> usize {
    samples
        .windows(2)
        .filter(|w| w[0] <= 0.0 && w[1] > 0.0)
        .count()
}

/// The level of the part of `samples` that has the frequency `hertz`.
fn part(samples: &[f32], hertz: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    for (i, sample) in samples.iter().enumerate() {
        let phase = std::f64::consts::TAU * hertz * i as f64 / 48_000.0;
        re += f64::from(*sample) * phase.cos();
        im += f64::from(*sample) * phase.sin();
    }
    re.hypot(im) * 2.0 / samples.len() as f64
}

#[test]
fn nothing_playing_is_silent() {
    assert_eq!(peak(&play(vec![vec![]], 3)), 0.0);
    let off = vec![voice(0, SINE, A4, 0)];
    assert_eq!(peak(&play(vec![off], 3)), 0.0);
}

#[test]
fn notes_have_the_pitch_asked_for() {
    for (pitch, hertz) in [(A4, 440), (A4 + 12 * 16, 880), (A4 - 24 * 16, 110)] {
        let samples = play(vec![vec![voice(0, SINE, pitch, 15)]], 60);
        let found = crossings(&samples[100..]);
        assert!(found.abs_diff(hertz) <= 2, "{found} cycles for {hertz} Hz");
    }
}

/// Its harmonics cross zero many times a period, so its own part is measured.
#[test]
fn a_bright_note_has_the_pitch_asked_for() {
    for (pitch, hertz) in [(A4, 440.0), (A4 + 12 * 16, 880.0), (A4 - 24 * 16, 110.0)] {
        let samples = play(vec![vec![voice(0, BRIGHT, pitch, 15)]], 60);
        assert!(part(&samples, hertz) > 0.01, "nothing at {hertz} Hz");
        assert!(part(&samples, hertz / 2.0) < 0.001, "{hertz} Hz is not it");
    }
}

#[test]
fn a_bent_sine_reaches_up_to_what_can_be_heard() {
    let level = |instrument| {
        let samples = play(vec![vec![voice(0, instrument, A4, 15)]], 30);
        part(&samples[1600..], 440.0 * 9.0)
    };
    let (sine, bright) = (level(SINE), level(BRIGHT));
    assert!(
        bright > 0.001 && sine < bright / 50.0,
        "{sine} and {bright}"
    );
}

#[test]
fn noise_is_aperiodic_and_pitch_changes_its_brightness() {
    let low = play(vec![vec![voice(0, NOISE, 40 * 16, 15)]], 30);
    let high = play(vec![vec![voice(0, NOISE, 90 * 16, 15)]], 30);
    assert!(rms(&low) > 0.02 && rms(&high) > 0.005);
    assert!(crossings(&high) > 4 * crossings(&low));
    assert_ne!(low[800..1600], low[1600..2400]);
}

#[test]
fn each_volume_step_is_two_decibels() {
    let level = |v| rms(&play(vec![vec![voice(0, BRIGHT, A4, v)]], 30)[800..]);
    for volume in [15, 10, 2] {
        let ratio = level(volume - 1) / level(volume);
        let decibels = 20.0 * ratio.log10();
        assert!((decibels + 2.0).abs() < 0.05, "{volume}: {decibels} dB");
    }
}

#[test]
fn six_loud_voices_never_clip() {
    for instrument in [SINE, BRIGHT, NOISE, LOUD, HELD] {
        for pitch in [30 * 16, A4, 127 * 16, 65535] {
            let all = (0..6).map(|v| voice(v, instrument, pitch, 15)).collect();
            let samples = play(vec![all], 30);
            assert!(peak(&samples) <= 1.0, "{instrument} at {pitch}");
            assert!(peak(&samples) > 0.1, "{instrument} at {pitch}");
        }
    }
}

/// It lasts longer than what was recorded.
#[test]
fn a_recording_that_repeats_is_held_in_tune() {
    for (pitch, hertz) in [(A4, 440.0), (A4 + 12 * 16, 880.0), (A4 - 24 * 16, 110.0)] {
        let samples = play(vec![vec![voice(0, HELD, pitch, 15)]], 60);
        let own = part(&samples[800..], hertz).powi(2) / 2.0;
        let rest = 1.0 - own / f64::from(rms(&samples[800..])).powi(2);
        assert!(rest < 0.001, "{hertz} Hz: {rest:.5} is false");
        assert!((peak(&samples) - 30.0 / 32.8 / 6.0).abs() < 0.01);
    }
}

#[test]
fn a_recording_ends_by_itself_or_when_let_go() {
    let samples = play(vec![vec![voice(0, SHOT, A4, 15)]], 60);
    assert!(rms(&samples[28 * 800..29 * 800]) > 0.1);
    assert!(peak(&samples[31 * 800..]) < 0.001);
    let mut script = vec![vec![voice(0, HELD, A4, 15)]];
    script.resize_with(30, Vec::new);
    script.push(vec![voice(0, HELD, A4, 0)]);
    let samples = play(script, 60);
    // It falls by 256 dB a second.
    let fallen = rms(&samples[36 * 800..37 * 800]) / rms(&samples[33 * 800..34 * 800]);
    assert!((20.0 * fallen.log10() + 12.8).abs() < 0.5, "{fallen}");
    assert!(peak(&samples[50 * 800..]) < 0.0001);
    // Struck again, it begins anew.
    let again = vec![voice(0, SHOT, A4, 0), voice(0, SHOT, A4, 15)];
    let mut script = vec![vec![voice(0, SHOT, A4, 15)]];
    script.resize_with(40, Vec::new);
    script.push(again);
    assert!(rms(&play(script, 44)[42 * 800..]) > 0.1);
}

#[test]
fn a_note_falls_as_its_envelope_says_and_ends_when_let_go() {
    let samples = play(vec![vec![voice(0, PLUCK, A4, 15)]], 60);
    assert!(rms(&samples[50 * 800..]) < rms(&samples[..1600]) / 3.0);
    let script = vec![
        vec![voice(0, SINE, A4, 15)],
        vec![],
        vec![voice(0, SINE, A4, 0)],
    ];
    let samples = play(script, 30);
    assert!(peak(&samples[1600..1700]) > 0.05, "it does not stop dead");
    assert_eq!(peak(&samples[25 * 800..]), 0.0);
}

#[test]
fn a_note_let_go_and_played_again_is_struck_again() {
    let again = vec![voice(0, PLUCK, A4, 0), voice(0, PLUCK, A4, 15)];
    let mut script = vec![vec![voice(0, PLUCK, A4, 15)]];
    script.resize_with(40, Vec::new);
    script.push(again);
    let samples = play(script, 44);
    let (before, after) = (&samples[39 * 800..40 * 800], &samples[40 * 800..41 * 800]);
    assert!(rms(after) > 2.0 * rms(before));
}

#[test]
fn changes_do_not_click() {
    // A sine moves at most tau * level * frequency / rate per sample, so any
    // much larger jump comes from a change.
    let script = vec![
        vec![voice(0, SINE, A4, 15)],
        vec![voice(0, SINE, A4 + 7 * 16, 15)],
        vec![voice(0, SINE, A4, 3)],
        vec![voice(0, SINE, A4, 0)],
        vec![voice(0, SINE, A4, 15)],
        vec![voice(0, SINE, A4, 0), voice(0, LOUD, A4, 3)],
    ];
    let samples = play(script, 20);
    let steady = std::f32::consts::TAU * 660.0 / 6.0 / 48_000.0;
    let jump = largest_jump(&samples);
    assert!(jump < steady * 1.5, "{jump}, steady {steady}");
}

/// The steps between the chip's samples would come back as tones that belong to
/// no note, if they were not taken out on the way to our rate.
#[test]
fn high_notes_have_no_false_tones() {
    for note in [69, 88, 100, 112] {
        let samples = play(vec![vec![voice(0, SINE, note * 16, 15)]], 40);
        let samples = &samples[1600..];
        let hertz = 440.0 * ((f64::from(note) - 69.0) / 12.0).exp2();
        // The chip's own steps of frequency are up to a thousandth.
        let near = (-40..=40).map(|i| part(samples, hertz * (1.0 + f64::from(i) / 40_000.0)));
        let own = near.fold(0.0, f64::max).powi(2) / 2.0;
        let rest = 1.0 - own / f64::from(rms(samples)).powi(2);
        assert!(rest < 0.001, "note {note}: {rest:.5} is false");
    }
}

/// Both sides of what a 3D program plays with these calls, a second later.
fn sides(calls: Vec<Stmt>) -> [f64; 2] {
    let mut program = once(&[Ty::U16], [calls, vec![end_frame()]].concat());
    program.target = Target::Pc3d;
    program.assets = Assets {
        instruments: instruments(),
        space: Space {
            glyphs: Glyphs {
                pictures: vec![0; LETTERS * 32],
                palette: vec![0; 16],
            },
            blanks: 1,
            ..Space::default()
        },
        ..Assets::default()
    };
    let mut vm = machine(&program);
    let mut audio = Vec::new();
    for _ in 0..60 {
        step(&mut vm);
        vm.take_audio(&mut audio);
    }
    [0, 1].map(|side| {
        let samples: Vec<f32> = audio[8000..].iter().map(|s| s[side]).collect();
        part(&samples, 440.0)
    })
}

#[test]
fn a_3d_program_has_sixteen_voices_with_two_sides() {
    let place = |number: i32, left: i32, right: i32| hal(HalOp::Sides, &[number, left, right]);
    let sixth = 1.0 / 6.0;
    for number in [0, 15] {
        let note = || voice(number, SINE, A4, 15);
        for (calls, wanted) in [
            (vec![note()], [sixth; 2]),
            (vec![place(number, 128, 0), note()], [sixth / 2.0, 0.0]),
            // More than all is all.
            (vec![note(), place(number, 64, 999)], [sixth / 4.0, sixth]),
        ] {
            for (level, wanted) in sides(calls).into_iter().zip(wanted) {
                assert!((level - wanted).abs() < 0.006, "{level} for {wanted}");
            }
        }
    }
}

#[test]
fn many_loud_voices_are_cut_off_and_do_not_wrap() {
    let calls = (0..16).map(|number| voice(number, LOUD, A4, 15)).collect();
    // A sine that is cut off becomes a square.
    for level in sides(calls) {
        assert!((1.1..1.3).contains(&level), "{level}");
    }
}
