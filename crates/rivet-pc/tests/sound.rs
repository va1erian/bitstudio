//! The synthesiser, driven through the hardware operations.

mod common;

use common::*;
use rivet_machine::Machine;
use rivet_mir::{HalOp, Stmt, Ty};

const SQUARE: i32 = 0;
const PULSE: i32 = 1;
const TRIANGLE: i32 = 2;
const SAW: i32 = 3;
const NOISE: i32 = 4;
const A4: i32 = 69 * 16;

fn voice(number: i32, wave: i32, pitch: i32, volume: i32) -> Stmt {
    hal(HalOp::Voice, &[number, wave, pitch, volume])
}

/// The left channel of `frames` frames. Each element of `script` runs at the
/// start of one frame.
fn play(script: Vec<Vec<Stmt>>, frames: usize) -> Vec<f32> {
    let mut body = Vec::new();
    for statements in script {
        body.extend(statements);
        body.push(end_frame());
    }
    let mut vm = machine(&once(&[Ty::U16], body));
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

#[test]
fn nothing_playing_is_silent() {
    assert_eq!(peak(&play(vec![vec![]], 3)), 0.0);
    let off = vec![voice(0, SQUARE, A4, 0)];
    assert_eq!(peak(&play(vec![off], 3)), 0.0);
}

#[test]
fn tones_have_the_pitch_asked_for() {
    for wave in [SQUARE, PULSE, TRIANGLE, SAW] {
        for (pitch, hertz) in [(A4, 440), (A4 + 12 * 16, 880), (A4 - 24 * 16, 110)] {
            let samples = play(vec![vec![voice(0, wave, pitch, 15)]], 60);
            let found = crossings(&samples);
            assert!(
                found.abs_diff(hertz) <= 2,
                "wave {wave}: {found} cycles for {hertz} Hz"
            );
        }
    }
}

#[test]
fn noise_is_aperiodic_and_pitch_changes_its_brightness() {
    let low = play(vec![vec![voice(0, NOISE, 40 * 16, 15)]], 30);
    let high = play(vec![vec![voice(0, NOISE, 90 * 16, 15)]], 30);
    assert!(rms(&low) > 0.05 && rms(&high) > 0.01);
    assert!(crossings(&high) > 4 * crossings(&low));
    assert_ne!(low[800..1600], low[1600..2400]);
}

#[test]
fn each_volume_step_is_two_decibels() {
    let level = |v| rms(&play(vec![vec![voice(0, SQUARE, A4, v)]], 30)[800..]);
    for volume in [15, 10, 2] {
        let ratio = level(volume - 1) / level(volume);
        let decibels = 20.0 * ratio.log10();
        assert!((decibels + 2.0).abs() < 0.05, "{volume}: {decibels} dB");
    }
}

#[test]
fn six_loud_voices_never_clip() {
    for wave in [SQUARE, PULSE, TRIANGLE, SAW, NOISE] {
        for pitch in [30 * 16, A4, 127 * 16, 65535] {
            let all = (0..6).map(|v| voice(v, wave, pitch, 15)).collect();
            let samples = play(vec![all], 30);
            assert!(peak(&samples) <= 1.0, "wave {wave} pitch {pitch}");
            assert!(peak(&samples) > 0.3, "wave {wave} pitch {pitch}");
        }
    }
}

#[test]
fn level_and_pitch_changes_do_not_click() {
    // A triangle moves at most 4 * level * frequency / rate per sample, so any
    // larger jump comes from a change.
    let script = vec![
        vec![voice(0, TRIANGLE, A4, 15)],
        vec![voice(0, TRIANGLE, A4 + 7 * 16, 15)],
        vec![voice(0, TRIANGLE, A4, 3)],
        vec![voice(0, TRIANGLE, A4, 0)],
        vec![voice(0, TRIANGLE, A4, 15)],
        vec![voice(0, SAW, A4, 15)],
    ];
    let samples = play(script, 5);
    let steady = 4.0 * 0.15 * 660.0 / 48_000.0;
    assert!(
        largest_jump(&samples) < steady * 1.5,
        "{}",
        largest_jump(&samples)
    );
    // The release reaches silence within 2 ms of the change.
    assert_eq!(peak(&samples[2400 + 96..3200]), 0.0);
    assert!(peak(&samples[3200..]) > 0.1);
}

#[test]
fn changing_the_wave_ramps_through_silence() {
    let script = vec![
        vec![voice(0, SQUARE, A4, 15)],
        vec![voice(0, SAW, A4, 15)],
        vec![],
    ];
    let samples = play(script, 3);
    let change = &samples[800..960];
    assert!(peak(change) <= 0.151 && change.iter().any(|s| s.abs() < 0.005));
    assert!(peak(&samples[1600..]) > 0.1);
}

#[test]
fn saw_and_square_edges_are_smoothed() {
    // At a high pitch a naive wave jumps by twice its level; polyBLEP spreads
    // each edge over two samples.
    for wave in [SQUARE, SAW] {
        let samples = play(vec![vec![voice(0, wave, 110 * 16, 15)]], 10);
        assert!(largest_jump(&samples[800..]) < 0.27, "wave {wave}");
    }
}
