//! What the voices sound like, measured on the emulated chips.

mod console;

use console::*;
use rivet_mir::{CmpOp, Expr, HalOp, LocalId, Stmt, Ty};

const SQUARE: i32 = 0;
const NOISE: i32 = 4;
/// A4, 440 Hz, in sixteenths of a MIDI note.
const A4: i32 = 69 * 16;

fn voice(voice: i32, wave: i32, pitch: i32, volume: Expr) -> Stmt {
    hal(
        HalOp::Voice,
        vec![u8c(voice), u8c(wave), u16c(pitch), volume],
    )
}

/// Plays `loud` until A is held, then runs `quiet`.
fn player(loud: Vec<Stmt>, quiet: Vec<Stmt>) -> Console {
    let pad = Stmt::Hal(Some(LocalId(0)), HalOp::Pad, vec![u8c(0)]);
    let held = compare(CmpOp::Eq, Ty::U16, local(0), u16c(16));
    let mut body = loud;
    body.push(forever(vec![
        pad,
        Stmt::If(held, quiet, Vec::new()),
        end_frame(),
    ]));
    let mut console = Console::boot(&program(vec![Ty::U16], Vec::new(), body));
    console.run(BOOT, 0);
    console
}

/// The loudness and the zero crossings per second of the next half second.
fn listen(console: &mut Console, pad: u16) -> (f32, u32) {
    console.run(6, pad);
    console.audio.clear();
    console.run(30, pad);
    let samples: Vec<f32> = console.audio.iter().map(|s| s[0] + s[1]).collect();
    let mean = samples.iter().sum::<f32>() / samples.len() as f32;
    let power = samples.iter().map(|s| (s - mean).powi(2)).sum::<f32>() / samples.len() as f32;
    let loudness = power.sqrt();
    // Hysteresis, so that ripples near zero do not count.
    let threshold = loudness / 4.0;
    let (mut high, mut crossings) = (false, 0);
    for sample in &samples {
        let value = sample - mean;
        if (high && value < -threshold) || (!high && value > threshold) {
            high = !high;
            crossings += 1;
        }
    }
    let seconds = samples.len() as f32 / rivet_machine::SAMPLE_RATE as f32;
    (loudness, (crossings as f32 / seconds) as u32)
}

#[test]
fn every_tone_wave_plays_its_pitch_and_stops() {
    for wave in 0..4 {
        let mut console = player(
            vec![voice(0, wave, A4, u8c(15))],
            vec![voice(0, wave, A4, u8c(0))],
        );
        let (loudness, crossings) = listen(&mut console, 0);
        println!("wave {wave}: loudness {loudness}, {crossings} crossings/s");
        assert!(loudness > 0.01, "wave {wave} is silent: {loudness}");
        assert!((850..=910).contains(&crossings), "wave {wave}: {crossings}");
        let (after, _) = listen(&mut console, 16);
        assert!(after < loudness / 50.0, "wave {wave} still sounds: {after}");
    }
}

#[test]
fn all_six_voices_sound_and_pitch_follows() {
    for channel in 0..6 {
        let mut console = player(
            vec![voice(channel, SQUARE, A4, u8c(15))],
            vec![voice(channel, SQUARE, A4 - 12 * 16, u8c(15))],
        );
        let (loudness, crossings) = listen(&mut console, 0);
        assert!(loudness > 0.01, "voice {channel} is silent");
        assert!(
            (850..=910).contains(&crossings),
            "voice {channel}: {crossings}"
        );
        let (_, octave_down) = listen(&mut console, 16);
        assert!(
            (425..=455).contains(&octave_down),
            "voice {channel}: {octave_down}"
        );
    }
}

#[test]
fn volume_steps_are_about_two_decibels() {
    let mut console = player(
        vec![voice(0, SQUARE, A4, u8c(15))],
        vec![voice(0, SQUARE, A4, u8c(10))],
    );
    let (full, _) = listen(&mut console, 0);
    let (lower, _) = listen(&mut console, 16);
    let decibels = 20.0 * (full / lower).log10();
    assert!(
        (8.0..=12.0).contains(&decibels),
        "{decibels} dB for 5 steps"
    );
}

#[test]
fn noise_plays_and_stops_on_volume_and_wave_changes() {
    for quiet in [voice(2, NOISE, A4, u8c(0)), voice(2, SQUARE, A4, u8c(0))] {
        let mut console = player(vec![voice(2, NOISE, 100 * 16, u8c(15))], vec![quiet]);
        let (loudness, crossings) = listen(&mut console, 0);
        assert!(loudness > 0.01, "no noise: {loudness}");
        assert!(crossings > 3000, "not noise: {crossings}");
        let (after, _) = listen(&mut console, 16);
        assert!(after < loudness / 50.0, "still sounds: {after}");
    }
}

#[test]
fn leaving_noise_for_a_tone_leaves_only_the_tone() {
    let mut console = player(
        vec![voice(1, NOISE, A4, u8c(15))],
        vec![voice(1, SQUARE, A4, u8c(15))],
    );
    listen(&mut console, 0);
    let (loudness, crossings) = listen(&mut console, 16);
    assert!(loudness > 0.01);
    assert!((850..=910).contains(&crossings), "{crossings}");
}

#[test]
fn the_top_octaves_keep_their_pitch() {
    // B7, then A8 and B8, which lie above the chip's last block.
    for (note, hertz) in [(107, 3951.0), (117, 7040.0), (119, 7902.0)] {
        for wave in 0..4 {
            // Start low, so that the note is reached while sounding too.
            let mut console = player(
                vec![voice(0, wave, note * 16, u8c(15))],
                vec![voice(0, wave, A4, u8c(15))],
            );
            let (_, crossings) = listen(&mut console, 0);
            let expected = 2.0 * hertz;
            let error = (crossings as f32 - expected).abs() / expected;
            assert!(error < 0.03, "note {note} wave {wave}: {crossings}");
            let (_, low) = listen(&mut console, 16);
            assert!((850..=910).contains(&low), "back down: {low}");
        }
    }
}

/// The amplitude of each harmonic of `hertz` in `samples`, from the first.
fn harmonics(samples: &[[f32; 2]], hertz: f64, count: usize) -> Vec<f64> {
    let length = samples.len() as f64;
    let part = |frequency: f64| {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, sample) in samples.iter().enumerate() {
            let at = std::f64::consts::TAU * i as f64;
            // A Hann window keeps the harmonics out of each other.
            let window = 1.0 - (at / length).cos();
            let value = f64::from(sample[0] + sample[1]) * window;
            let phase = at * frequency / f64::from(rivet_machine::SAMPLE_RATE);
            re += value * phase.cos();
            im += value * phase.sin();
        }
        re.hypot(im) * 2.0 / length
    };
    (1..=count).map(|n| part(hertz * n as f64)).collect()
}

/// Harmonic `n` of the waves that `rivet-pc` plays: their Fourier series.
fn ideal(wave: i32, n: f64) -> f64 {
    use std::f64::consts::PI;
    let pulse = |duty: f64, height: f64| 2.0 * height / (PI * n) * (PI * n * duty).sin().abs();
    match wave {
        0 => pulse(0.5, 2.0),
        1 => pulse(0.25, 4.0 / 3.0),
        2 => pulse(0.5, 2.0) * 2.0 / (PI * n),
        _ => 2.0 / (PI * n),
    }
}

/// As it leaves the console, whose filter the voices make up for.
#[test]
fn waves_are_as_bright_and_as_loud_as_on_the_pc() {
    const COUNT: usize = 16;
    let decibels = |a: f64, b: f64| 20.0 * (a / b).log10();
    let mut scale = None;
    for wave in 0..4 {
        let mut console = player(vec![voice(0, wave, A4, u8c(15))], Vec::new());
        listen(&mut console, 0);
        let heard = harmonics(&console.audio, 440.0, COUNT);
        let wanted: Vec<f64> = (1..=COUNT).map(|n| ideal(wave, n as f64)).collect();
        // All waves are measured against the fundamental of the square.
        let scale = *scale.get_or_insert(heard[0] / wanted[0]);
        let first = decibels(heard[0], wanted[0] * scale);
        assert!(first.abs() < 1.5, "wave {wave} is {first:.1} dB off");
        // Four plain sines, without modulation, miss the last by 30 dB.
        for (from, limit) in [(3, 2.5), (9, 10.0)] {
            let energy = |all: &[f64]| all[from - 1..].iter().map(|a| a * a).sum::<f64>();
            let off = decibels(energy(&heard).sqrt(), energy(&wanted).sqrt() * scale);
            println!("wave {wave}: {off:.1} dB off from harmonic {from}");
            assert!(off.abs() < limit, "wave {wave}: {off:.1} dB from {from}");
        }
    }
}

/// Harmonics too high for the chip would come back as tones between the
/// others, which belong to no note.
#[test]
fn high_notes_have_no_false_tones() {
    // F6 is the last note with the full patches, F#6 the first without.
    for (note, hertz) in [
        (84, 1046.5),
        (89, 1396.91),
        (90, 1479.98),
        (95, 1975.53),
        (107, 3951.07),
        (117, 7040.0),
    ] {
        for wave in 0..4 {
            let play = vec![voice(0, wave, note * 16, u8c(15))];
            let mut console = player(play, Vec::new());
            let (loudness, _) = listen(&mut console, 0);
            // Short, as the chip's pitch is some Hz off up there.
            let count = f64::from(rivet_machine::SAMPLE_RATE) / 2.0 / hertz;
            let own = harmonics(&console.audio[..1024], hertz, count as usize);
            let own = own.iter().map(|a| a * a / 2.0).sum::<f64>();
            let rest = 1.0 - own / f64::from(loudness).powi(2);
            assert!(rest < 0.01, "note {note} wave {wave}: {rest:.3} is false");
        }
    }
}
