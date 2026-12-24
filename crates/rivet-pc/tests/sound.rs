//! The synthesiser, driven through the hardware operations.

mod common;

use common::*;
use rivet_machine::Machine;
use rivet_mir::instruments::{Envelope, WaveInstrument, WaveSource, Wavetable};
use rivet_mir::{HalOp, Stmt, Ty};

/// One harmonic, held.
const SINE: i32 = 0;
/// All the harmonics there can be, held.
const SAW: i32 = 1;
const NOISE: i32 = 2;
/// Two periods to a wave.
const DOUBLE: i32 = 3;
/// A sine for 10 frames, then its second harmonic.
const SWEEP: i32 = 4;
/// Falls by itself.
const PLUCK: i32 = 5;
const A4: i32 = 69 * 16;

fn table(waves: &[&[u8]], cycles: u8) -> WaveSource {
    WaveSource::Table(Wavetable {
        waves: waves.iter().map(|w| w.to_vec()).collect(),
        cycles,
        sweep: 10,
        repeat_from: waves.len() as u8 - 1,
    })
}

fn instruments() -> Vec<WaveInstrument> {
    let held = Envelope {
        attack: 15,
        decay: 7,
        sustain: 7,
        fade: 0,
        release: 28,
    };
    let falling = Envelope {
        sustain: 3,
        fade: 20,
        ..held
    };
    let saw: Vec<u8> = (1..=63).map(|n| 99 / n).collect();
    [
        (held, table(&[&[99]], 1)),
        (held, table(&[&saw], 1)),
        (held, WaveSource::Noise),
        (held, table(&[&[0, 99, 20]], 2)),
        (held, table(&[&[99], &[0, 99]], 1)),
        (falling, table(&[&[99]], 1)),
    ]
    .map(|(envelope, source)| WaveInstrument { envelope, source })
    .to_vec()
}

fn voice(number: i32, instrument: i32, pitch: i32, volume: i32) -> Stmt {
    hal(HalOp::Voice, &[number, instrument, pitch, volume])
}

/// The left channel of `frames` frames. Each element of `script` runs at the
/// start of one frame.
fn play(script: Vec<Vec<Stmt>>, frames: usize) -> Vec<f32> {
    let mut body = Vec::new();
    for statements in script {
        body.extend(statements);
        body.push(end_frame());
    }
    let mut program = once(&[Ty::U16], body);
    program.assets.waves = instruments();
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
fn waves_have_the_pitch_asked_for() {
    for instrument in [SINE, DOUBLE] {
        for (pitch, hertz) in [(A4, 440), (A4 + 12 * 16, 880), (A4 - 24 * 16, 110)] {
            let samples = play(vec![vec![voice(0, instrument, pitch, 15)]], 60);
            let found = crossings(&samples);
            assert!(
                found.abs_diff(hertz) <= 2,
                "instrument {instrument}: {found} cycles for {hertz} Hz"
            );
        }
    }
}

/// Its harmonics cross zero many times a period, so its own part is measured.
#[test]
fn a_wave_of_many_harmonics_has_the_pitch_asked_for() {
    for (pitch, hertz) in [(A4, 440.0), (A4 + 12 * 16, 880.0), (A4 - 24 * 16, 110.0)] {
        let samples = play(vec![vec![voice(0, SAW, pitch, 15)]], 60);
        let own = part(&samples, hertz) / f64::from(rms(&samples));
        assert!(own > 0.9, "{own} of it is at {hertz} Hz");
        assert!(part(&samples, hertz / 2.0) < 0.01);
    }
}

#[test]
fn notes_reach_up_to_what_can_be_heard() {
    // The first note is limited by its wave, the others by the sample rate.
    for (note, highest) in [
        (45, 6_900.0),
        (57, 13_800.0),
        (71, 14_000.0),
        (86, 14_000.0),
    ] {
        let hertz = 440.0 * ((f64::from(note) - 69.0) / 12.0).exp2();
        let samples = play(vec![vec![voice(0, SAW, note * 16, 15)]], 30);
        let nearest = (highest / hertz).floor();
        let level = |n: f64| part(&samples[1600..], hertz * n);
        // A saw's harmonics fall as their number.
        let wanted = level(1.0) / nearest;
        assert!(level(nearest) > wanted / 2.0, "note {note} is dull");
    }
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
    let level = |v| rms(&play(vec![vec![voice(0, SAW, A4, v)]], 30)[800..]);
    for volume in [15, 10, 2] {
        let ratio = level(volume - 1) / level(volume);
        let decibels = 20.0 * ratio.log10();
        assert!((decibels + 2.0).abs() < 0.05, "{volume}: {decibels} dB");
    }
}

#[test]
fn six_loud_voices_never_clip() {
    for instrument in [SINE, SAW, NOISE, DOUBLE, SWEEP] {
        for pitch in [30 * 16, A4, 127 * 16, 65535] {
            let all = (0..6).map(|v| voice(v, instrument, pitch, 15)).collect();
            let samples = play(vec![all], 30);
            assert!(peak(&samples) <= 1.0, "{instrument} at {pitch}");
            assert!(peak(&samples) > 0.1, "{instrument} at {pitch}");
        }
    }
}

#[test]
fn a_note_goes_from_wave_to_wave() {
    let samples = play(vec![vec![voice(0, SWEEP, A4, 15)]], 40);
    let (first, last) = (&samples[..800], &samples[30 * 800..]);
    assert!(part(first, 440.0) > 4.0 * part(first, 880.0));
    assert!(part(last, 880.0) > 20.0 * part(last, 440.0));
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
        vec![voice(0, SINE, A4, 0), voice(0, SWEEP, A4, 15)],
    ];
    let samples = play(script, 20);
    let steady = std::f32::consts::TAU * 0.15 * 660.0 / 48_000.0;
    let jump = largest_jump(&samples);
    assert!(jump < steady * 1.5, "{jump}, steady {steady}");
}

/// Harmonics too high for the samples would come back as tones between the
/// others, which belong to no note.
#[test]
fn high_notes_have_no_false_tones() {
    for note in [69, 81, 88, 95, 100, 112] {
        let hertz = 440.0 * ((f64::from(note) - 69.0) / 12.0).exp2();
        let samples = play(vec![vec![voice(0, SAW, note * 16, 15)]], 40);
        // A whole number of periods, so that the harmonics do not leak.
        let periods = (0.5 * hertz).floor();
        let length = (periods / hertz * 48_000.0).round() as usize;
        let samples = &samples[1600..1600 + length];
        let count = (24_000.0 / hertz) as u32;
        let own = (1..=count).map(|n| part(samples, hertz * f64::from(n)).powi(2) / 2.0);
        let rest = 1.0 - own.sum::<f64>() / f64::from(rms(samples)).powi(2);
        assert!(rest < 0.001, "note {note}: {rest:.4} is false");
    }
}
