//! Every instrument of the language, as each machine plays it.

mod common;

use common::machine;
use rivet_machine::{Pad, SAMPLE_RATE};
use rivet_project::{Target, Unsaved};

const MELODIC: [&str; 14] = [
    "lead", "strings", "choir", "brass", "flute", "reed", "organ", "piano", "guitar", "harp",
    "bell", "bass", "growl", "tom",
];
const DRUMS: [&str; 5] = ["kick", "snare", "hat", "crash", "noise"];

/// The frames from one note to the next. The note is held for `HELD` of them.
const SLOT: usize = 90;
const HELD: usize = 40;

/// What the machine plays, mono, from the first sound on, and how many samples
/// a frame has.
struct Recording {
    samples: Vec<f32>,
    frame: f64,
}

impl Recording {
    /// Runs a program that makes a sound at once.
    fn of((sounds, source): &(String, String), target: Target, frames: usize) -> Recording {
        let files = Unsaved::from([("src/sound.snd".into(), sounds.clone().into_bytes())]);
        let mut machine = machine(source, &files, target);
        let mut audio = Vec::new();
        for _ in 0..frames {
            machine.step([Pad(0); 2]).expect("it runs");
            machine.take_audio(&mut audio);
        }
        let frame = audio.len() as f64 / frames as f64;
        let mono: Vec<f32> = audio.iter().map(|s| (s[0] + s[1]) / 2.0).collect();
        let start = mono.windows(2).position(|w| (w[1] - w[0]).abs() > 0.004);
        let start = start.expect("it is not silent");
        Recording {
            samples: mono[start..].to_vec(),
            frame,
        }
    }

    /// Frames `from..to`, without any constant part.
    fn part(&self, from: usize, to: usize) -> Vec<f32> {
        let at = |frame: usize| (frame as f64 * self.frame) as usize;
        let part = &self.samples[at(from)..at(to).min(self.samples.len())];
        let mean = part.iter().sum::<f32>() / part.len() as f32;
        part.iter().map(|s| s - mean).collect()
    }
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

fn decibels(ratio: f32) -> f32 {
    20.0 * ratio.max(1e-6).log10()
}

/// The frequency near `expected` at which the samples repeat best.
fn pitch(samples: &[f32], expected: f64) -> f64 {
    let rate = f64::from(SAMPLE_RATE);
    // Over several periods, for a finer answer.
    let periods = 8.0;
    let lag = rate / expected * periods;
    let likeness = |lag: &usize| -> f32 {
        let pairs = samples.iter().zip(&samples[*lag..]);
        pairs.map(|(a, b)| a * b).sum::<f32>() / (samples.len() - lag) as f32
    };
    let lags = (lag * 0.96) as usize..(lag * 1.04) as usize;
    let best = lags.max_by(|a, b| likeness(a).total_cmp(&likeness(b)));
    rate * periods / best.expect("there are lags") as f64
}

/// How much of the sound has the frequency `hertz`, as an amplitude.
fn part(samples: &[f32], hertz: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    let length = samples.len() as f64;
    for (i, sample) in samples.iter().enumerate() {
        let at = std::f64::consts::TAU * i as f64;
        // A Hann window keeps the parts out of each other.
        let value = f64::from(*sample) * (1.0 - (at / length).cos());
        let phase = at * hertz / f64::from(SAMPLE_RATE);
        re += value * phase.cos();
        im += value * phase.sin();
    }
    re.hypot(im) * 2.0 / length
}

/// A sound file, and a program that plays its sounds one after another.
fn demo(sounds: &[String]) -> (String, String) {
    let count = sounds.len();
    let names: Vec<String> = (0..count).map(|i| format!("S{i}")).collect();
    let declared: String = (sounds.iter().zip(&names))
        .map(|(sound, name)| format!("sound {name} {{ {sound} }}\n"))
        .collect();
    let code = format!(
        "let ALL: [sound; {count}] = [{}];
        let mut turns: u16 = 0;
        system demo {{
            if turns % {SLOT} == 0 && turns / {SLOT} < {count} {{ play(ALL[turns / {SLOT}]); }}
            turns += 1;
        }}",
        names.join(", ")
    );
    (declared, code)
}

fn play_all(target: Target) -> Vec<(&'static str, Recording)> {
    let melodic = MELODIC.map(|name| {
        // Straight tones can be measured; their decay and slide are the track's.
        format!(
            "instrument: {name}, volume: 15, speed: {HELD}, vibrato: 0, slide: 0, decay: 0, \
             notes: \"A3\""
        )
    });
    let drums = DRUMS.map(|name| match name {
        "noise" => format!("instrument: noise, volume: 15, speed: {HELD}, notes: \"C5\""),
        _ => format!("volume: 15, speed: {HELD}, notes: \"{name}\""),
    });
    let sounds: Vec<String> = melodic.into_iter().chain(drums).collect();
    let recording = Recording::of(&demo(&sounds), target, sounds.len() * SLOT + 240);
    let names = MELODIC.into_iter().chain(DRUMS);
    names
        .enumerate()
        .map(|(i, name)| {
            let samples = recording.part(i * SLOT, (i + 1) * SLOT);
            let frame = recording.frame;
            (name, Recording { samples, frame })
        })
        .collect()
}

/// The loudest twelfth of a second.
fn loudness(note: &Recording) -> f32 {
    let parts = (0..HELD / 5).map(|i| rms(&note.part(i * 5, i * 5 + 5)));
    parts.fold(0.0, f32::max)
}

fn check(target: Target) -> Vec<(&'static str, f32)> {
    let machine = target.title();
    let mut loud = Vec::new();
    for (name, note) in play_all(target) {
        let level = loudness(&note);
        let held = rms(&note.part(HELD - 5, HELD));
        let after = rms(&note.part(SLOT - 10, SLOT - 3));
        let hertz = pitch(&note.part(10, 25), 220.0);
        println!(
            "{machine:15} {name:8} {:6.1} dB, held {:6.1}, after {:6.1}, {hertz:.1} Hz",
            decibels(level),
            decibels(held),
            decibels(after)
        );
        assert!(level > 0.02, "{machine}: {name} is hardly heard");
        assert!(
            after < level / 10.0,
            "{machine}: {name} goes on when let go"
        );
        if MELODIC.contains(&name) {
            assert!(
                (217.0..=223.0).contains(&hertz),
                "{machine}: {name} is out of tune: {hertz} Hz"
            );
            // An octave higher repeats as often, and one lower has this part too.
            let sound = note.part(10, 30);
            let [below, own] = [110.0, 220.0].map(|hertz| part(&sound, hertz));
            let share = own / f64::from(rms(&sound));
            println!("{:24} share {share:.2}, below {:.2}", "", below / own);
            assert!(share > 0.3, "{machine}: {name} lacks its own pitch");
            assert!(below < own, "{machine}: {name} is an octave low");
        }
        loud.push((name, level));
    }
    loud
}

#[test]
fn every_instrument_sounds_in_tune_and_as_loud_on_every_machine() {
    let [pc, megadrive, snes] = [Target::Pc, Target::MegaDrive, Target::Snes].map(check);
    for (i, (name, on_pc)) in pc.iter().enumerate() {
        for (machine, other) in [("Mega Drive", &megadrive), ("Super Nintendo", &snes)] {
            let off = decibels(other[i].1 / on_pc);
            println!("{name:8} {off:+5.1} dB on the {machine}");
            assert!(
                off.abs() < 6.0,
                "{name} is {off:.1} dB off on the {machine}"
            );
        }
    }
}
