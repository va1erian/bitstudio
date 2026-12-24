//! The software FM voices beside the emulated chip, whose arithmetic they share.

mod console;

use console::*;
use rivet_fm::{LowPass, RATE, Voice};
use rivet_machine::SAMPLE_RATE;
use rivet_mir::instruments::{FmInstrument, FmPatch, Operator};
use rivet_mir::{HalOp, Stmt, Ty};

/// The frames a note is held, and those it is listened to.
const HELD: u32 = 30;
const HEARD: u32 = 45;

fn operator(level: u8, multiple: u8, detune: i8) -> Operator {
    Operator {
        attack: 20,
        decay: 12,
        sustain: 3,
        fade: 8,
        release: 6,
        level,
        multiple,
        detune,
        scaling: 1,
    }
}

fn patch(algorithm: u8) -> FmPatch {
    FmPatch {
        algorithm,
        feedback: 1 + algorithm % 5,
        operators: [
            operator(26, 1, 0),
            operator(24, 2, 3),
            operator(28, 1, -2),
            operator(16, 1, 1),
        ],
    }
}

fn on_the_chip(patch: FmPatch, pitch: u16) -> Vec<f64> {
    let voice = |volume| {
        let args = vec![u8c(0), u8c(0), u16c(pitch.into()), u8c(volume)];
        hal(HalOp::Voice, args)
    };
    let wait = |frames| (0..frames).map(|_| end_frame());
    // The start of the program takes longer than a frame.
    let mut body: Vec<Stmt> = wait(5).collect();
    body.push(voice(15));
    body.extend(wait(HELD));
    body.push(voice(0));
    body.push(forever(vec![end_frame()]));
    let mut program = program(vec![Ty::U16], Vec::new(), body);
    program.assets.instruments = vec![FmInstrument::Patch(patch)];
    let mut console = Console::boot(&program);
    console.run(BOOT + HEARD, 0);
    let samples = console.audio.iter().map(|s| f64::from(s[0]));
    samples.collect()
}

fn in_software(patch: &FmPatch, pitch: u16) -> Vec<f64> {
    let mut voice = Voice::new(patch);
    voice.tune(pitch);
    voice.strike();
    let mut filter = LowPass::default();
    let frame = RATE / 59.92;
    let mut sample = |at: usize| {
        if at == (f64::from(HELD) * frame) as usize {
            voice.release();
        }
        filter.next(voice.sample().into())
    };
    let own: Vec<f64> = (0..(f64::from(HEARD) * frame) as usize)
        .map(&mut sample)
        .collect();
    let step = RATE / f64::from(SAMPLE_RATE);
    let at = |i: usize| {
        let place = i as f64 * step;
        let (whole, part) = (place as usize, place.fract());
        Some(own[whole] * (1.0 - part) + own.get(whole + 1)? * part)
    };
    (0..).map_while(at).collect()
}

/// How alike the two are, 1 for the same but for the volume.
fn likeness(a: &[f64], b: &[f64]) -> f64 {
    let sum = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(x, y)| x * y).sum::<f64>();
    let length = a.len().min(b.len());
    let (a, b) = (&a[..length], &b[..length]);
    sum(a, b) / (sum(a, a) * sum(b, b)).sqrt().max(1e-9)
}

#[test]
fn every_algorithm_sounds_as_on_the_chip() {
    for algorithm in 0..8 {
        for pitch in [40 * 16 + 5, 64 * 16] {
            let patch = patch(algorithm);
            let ours = in_software(&patch, pitch);
            let chip = on_the_chip(patch, pitch);
            // The console's output starts with a constant that dies away.
            let moves = chip.windows(2).map(|w| (w[1] - w[0]).abs());
            let most = moves.clone().skip(5 * 800).fold(0.0, f64::max);
            let start = moves.skip(5 * 800).position(|m| m > most / 20.0);
            let start = (start.expect("a note") + 5 * 800).saturating_sub(300);
            let best = (start..start + 400).map(|at| likeness(&ours, &chip[at..]));
            let best = best.fold(0.0, f64::max);
            println!("algorithm {algorithm}, pitch {pitch}: {best:.4}");
            // The rest is that the chip's converter cannot make small steps.
            assert!(best > 0.95, "algorithm {algorithm} at {pitch}: {best}");
        }
    }
}
