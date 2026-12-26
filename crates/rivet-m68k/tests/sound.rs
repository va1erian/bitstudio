//! What the voices sound like, measured on the emulated chips.

mod console;

use console::*;
use rivet_mir::instruments::{FmInstrument, FmPatch, Operator};
use rivet_mir::{CmpOp, HalOp, LocalId, Stmt, Ty};

/// One operator alone, held: a sine.
const SINE: i32 = 0;
/// Four sines at different octaves, all of them heard.
const ORGAN: i32 = 1;
const NOISE: i32 = 2;
/// A sine that falls by itself.
const PLUCK: i32 = 3;
/// A sine whose phase another bends.
const BENT: i32 = 4;
/// A4, 440 Hz, in sixteenths of a MIDI note.
const A4: i32 = 69 * 16;

fn instruments() -> Vec<FmInstrument> {
    let held = Operator {
        attack: 31,
        decay: 0,
        sustain: 0,
        fade: 0,
        release: 12,
        level: 6,
        multiple: 1,
        detune: 0,
        scaling: 0,
    };
    let off = Operator { level: 127, ..held };
    let falling = Operator {
        decay: 12,
        sustain: 8,
        fade: 8,
        ..held
    };
    let bending = Operator { level: 24, ..held };
    let at = |multiple| Operator {
        multiple,
        level: 14,
        ..held
    };
    let patch = |algorithm, operators| {
        FmInstrument::Patch(FmPatch {
            algorithm,
            feedback: 0,
            operators,
        })
    };
    vec![
        patch(7, [held, off, off, off]),
        patch(7, [at(1), at(2), at(4), at(8)]),
        FmInstrument::Noise,
        patch(7, [off, off, off, falling]),
        patch(4, [bending, held, off, off]),
    ]
}

fn voice(voice: i32, instrument: i32, pitch: i32, volume: i32) -> Stmt {
    hal(
        HalOp::Voice,
        vec![u8c(voice), u8c(instrument), u16c(pitch), u8c(volume)],
    )
}

fn boot(body: Vec<Stmt>) -> Console {
    let mut program = program(vec![Ty::U16], Vec::new(), body);
    program.assets.instruments = instruments();
    Console::boot(&program)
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
    let mut console = boot(body);
    console.run(BOOT, 0);
    console
}

/// The loudness and the zero crossings per second of `samples`.
fn measure(samples: &[[f32; 2]]) -> (f32, u32) {
    let samples: Vec<f32> = samples.iter().map(|s| s[0] + s[1]).collect();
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

/// Measures the next half second.
fn listen(console: &mut Console, pad: u16) -> (f32, u32) {
    console.run(6, pad);
    console.audio.clear();
    console.run(30, pad);
    measure(&console.audio)
}

/// How much of the sound has the frequency `hertz`, as an amplitude.
fn part(samples: &[[f32; 2]], hertz: f64) -> f64 {
    let length = samples.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, sample) in samples.iter().enumerate() {
        let at = std::f64::consts::TAU * i as f64;
        // A Hann window keeps the parts out of each other.
        let window = 1.0 - (at / length).cos();
        let value = f64::from(sample[0] + sample[1]) * window;
        let phase = at * hertz / f64::from(rivet_machine::SAMPLE_RATE);
        re += value * phase.cos();
        im += value * phase.sin();
    }
    re.hypot(im) * 2.0 / length
}

#[test]
fn every_voice_plays_its_pitch_follows_it_and_stops() {
    for channel in 0..6 {
        let down = voice(channel, SINE, A4 - 12 * 16, 15);
        let mut console = player(vec![voice(channel, SINE, A4, 15)], vec![down]);
        let (loudness, crossings) = listen(&mut console, 0);
        assert!(loudness > 0.01, "voice {channel} is silent");
        assert!((870..=890).contains(&crossings), "{channel}: {crossings}");
        let (_, below) = listen(&mut console, 16);
        assert!((430..=450).contains(&below), "{channel}: {below}");

        let off = voice(channel, SINE, A4, 0);
        let mut console = player(vec![voice(channel, SINE, A4, 15)], vec![off]);
        listen(&mut console, 0);
        let (after, _) = listen(&mut console, 16);
        assert!(after < loudness / 50.0, "voice {channel} goes on: {after}");
    }
}

/// Each operator lands in its own register, whatever order the chip has them in.
#[test]
fn every_operator_is_heard_at_its_multiple() {
    let mut console = player(vec![voice(0, ORGAN, A4, 15)], Vec::new());
    listen(&mut console, 0);
    let parts = [1.0, 2.0, 4.0, 8.0].map(|n| part(&console.audio, 440.0 * n));
    assert!(parts.iter().all(|p| *p > parts[0] / 3.0), "{parts:?}");
    assert!(part(&console.audio, 440.0 * 3.0) < parts[0] / 50.0);
}

#[test]
fn one_operator_bends_another_into_harmonics() {
    let overtones = |instrument| {
        let mut console = player(vec![voice(0, instrument, A4, 15)], Vec::new());
        listen(&mut console, 0);
        let first = part(&console.audio, 440.0);
        part(&console.audio, 880.0) / first
    };
    let (sine, bent) = (overtones(SINE), overtones(BENT));
    assert!(sine < 0.02 && bent > 0.1, "{sine} and {bent}");
}

#[test]
fn volume_steps_are_about_two_decibels() {
    for instrument in [SINE, ORGAN, BENT, NOISE] {
        let play = |volume| voice(0, instrument, A4, volume);
        let mut console = player(vec![play(15)], vec![play(10)]);
        let (full, _) = listen(&mut console, 0);
        let (lower, _) = listen(&mut console, 16);
        let decibels = 20.0 * (full / lower).log10();
        assert!(
            (8.0..=12.0).contains(&decibels),
            "{instrument}: {decibels} dB for 5 steps"
        );
    }
}

#[test]
fn a_note_let_go_and_played_again_is_struck_again() {
    let again = vec![voice(0, PLUCK, A4, 0), voice(0, PLUCK, A4, 15)];
    let mut body = vec![voice(0, PLUCK, A4, 15)];
    body.extend((0..60).map(|_| end_frame()));
    body.extend(again);
    body.push(forever(vec![end_frame()]));
    let mut console = boot(body);
    let mut levels = Vec::new();
    for _ in 0..BOOT + 80 {
        console.audio.clear();
        console.run(1, 0);
        levels.push(measure(&console.audio).0);
    }
    let first = levels.iter().position(|l| *l > 0.02).expect("a note");
    let fallen = levels[first + 55];
    let struck = levels[first + 58..].iter().copied().fold(0.0, f32::max);
    assert!(struck > 3.0 * fallen, "{struck} after {fallen}");
}

#[test]
fn noise_plays_brighter_for_higher_notes_and_stops() {
    let low = voice(2, NOISE, 40 * 16, 15);
    let mut console = player(vec![voice(2, NOISE, 80 * 16, 15)], vec![low]);
    let (loudness, bright) = listen(&mut console, 0);
    let (_, dark) = listen(&mut console, 16);
    assert!(loudness > 0.01, "no noise: {loudness}");
    assert!(bright > 3000, "not noise: {bright}");
    assert!(dark < bright / 3, "{dark} is no darker than {bright}");
    for instrument in [NOISE, SINE] {
        let off = voice(2, instrument, A4, 0);
        let mut console = player(vec![voice(2, NOISE, 80 * 16, 15)], vec![off]);
        listen(&mut console, 0);
        let (after, _) = listen(&mut console, 16);
        assert!(after < loudness / 50.0, "still sounds: {after}");
    }
}

#[test]
fn leaving_noise_for_a_tone_leaves_only_the_tone() {
    let mut console = player(vec![voice(1, NOISE, A4, 15)], vec![voice(1, SINE, A4, 15)]);
    listen(&mut console, 0);
    let (loudness, _) = listen(&mut console, 16);
    let tone = part(&console.audio, 440.0) / f64::from(loudness) / 2.0f64.sqrt();
    assert!(loudness > 0.01 && tone > 0.9, "{loudness}, {tone}");
}

#[test]
fn high_notes_keep_their_pitch_up_to_the_last() {
    // B7 and G#8, the chip's last; what is above stays there.
    for (note, hertz) in [(107, 3951.0), (116, 6644.9), (119, 6644.9)] {
        // Start low, so that the note is reached while sounding too.
        let mut console = player(
            vec![voice(0, SINE, note * 16, 15)],
            vec![voice(0, SINE, A4, 15)],
        );
        let (_, crossings) = listen(&mut console, 0);
        let expected = 2.0 * hertz;
        let error = (crossings as f32 - expected).abs() / expected;
        assert!(error < 0.01, "note {note}: {crossings}");
        let (_, low) = listen(&mut console, 16);
        assert!((870..=890).contains(&low), "back down: {low}");
    }
}
