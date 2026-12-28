//! The sounds of a 3D project in the editor: on its machines, with its eight tracks.

mod measure;

use bitstudio_sound::{Book, KEYS, LOWEST_KEY, Machines, Recordings, Roll, Voice, builtin, limits};
use measure::{first_sound, frequency};
use rivet_compiler::Source;
use rivet_project::{Kind, Target};

fn book(text: &str) -> Book {
    let source = Source {
        name: "a.snd".into(),
        text: text.into(),
    };
    Book::read(Kind::Space, &[source], &Recordings::default())
}

/// What each machine plays in `count` frames from here on.
fn record(machines: &mut Machines, count: u32, key: Option<u8>) -> Vec<(Target, Vec<[f32; 2]>)> {
    let silence = |target: &Target| (*target, Vec::new());
    let mut heard: Vec<_> = machines.targets().iter().map(silence).collect();
    for _ in 0..count {
        machines.step(key);
        for (target, samples) in &mut heard {
            samples.extend_from_slice(machines.sound(*target));
        }
    }
    heard
}

/// The first pad says every key, as the emulated PlayStation has no other.
#[test]
fn every_key_plays_its_note() {
    let script = book("").keyboard(&Voice::plain("organ"));
    let mut machines = Machines::ready(&script);
    assert_eq!(machines.problems(), []);
    assert_eq!(machines.targets(), Target::SPACE);
    record(&mut machines, 10, None);
    for key in [0, 7, 23, 24, 36, 47, 48, 60, 71, KEYS - 24] {
        let heard = record(&mut machines, 24, Some(key));
        let note = f64::from(LOWEST_KEY + key);
        let expected = 440.0 * ((note - 69.0) / 12.0).exp2();
        for (target, samples) in heard {
            let found = frequency(&samples[samples.len() / 2..], expected);
            let off = (found / expected).log2() * 12.0;
            assert!(off.abs() < 0.6, "{target:?} key {key}: {off} semitones");
        }
        record(&mut machines, 20, None);
    }
}

#[test]
fn every_instrument_is_heard_and_measured_alike() {
    let level = |samples: &[[f32; 2]]| {
        let mean = samples.iter().map(|s| s[0]).sum::<f32>() / samples.len() as f32;
        let sum: f32 = samples.iter().map(|s| (s[0] - mean).powi(2)).sum();
        (sum / samples.len() as f32).sqrt()
    };
    for instrument in builtin() {
        let script = book("").keyboard(&Voice::plain(&instrument.name));
        let mut machines = Machines::ready(&script);
        assert_eq!(machines.problems(), [], "{}", instrument.name);
        let heard = record(&mut machines, 20, Some(36));
        for (target, samples) in &heard {
            let found = first_sound(samples).is_some();
            assert!(found, "{} on {target:?}", instrument.name);
        }
        let apart = 20.0 * (level(&heard[1].1) / level(&heard[0].1)).log10();
        println!("{}: {apart:+.1} dB", instrument.name);
        assert!(apart.abs() < 6.0, "{}: {apart} dB", instrument.name);
    }
}

/// Eight tracks, of which two are in a layer of their own.
#[test]
fn a_song_has_eight_tracks_with_layers() {
    let track = |note: &str, layer: &str| {
        format!("track {{ instrument: organ, volume: 15, {layer} notes: \"{note} - - -\" }}")
    };
    let notes = ["C3", "E3", "G3", "C4", "E4", "G4"].map(|note| track(note, ""));
    let layered = [track("C6", "layer: 1,"), track("E6", "layer: 2,")];
    let text = format!("music M {{ {} {} }}", notes.join(" "), layered.join(" "));
    let book = book(&text);
    let piece = &book.pieces("a.snd")[0];
    assert_eq!(piece.problems.everywhere(), None);
    assert_eq!(piece.tracks.len(), Kind::Space.song_voices());
    let numbers: Vec<i16> = piece.tracks.iter().map(|t| t.settings[5].number).collect();
    assert_eq!(numbers, [0, 0, 0, 0, 0, 0, 1, 2]);
    let one = |heard: usize| {
        let silent: Vec<bool> = (0..8).map(|at| at != heard).collect();
        let mut machines = Machines::ready(&book.script(piece, 0, &silent));
        assert_eq!(machines.problems(), []);
        record(&mut machines, 24, None)
    };
    for (track, expected) in [(0, 130.81), (6, 1046.5), (7, 1318.5)] {
        for (target, samples) in one(track) {
            let found = frequency(&samples[samples.len() / 2..], expected);
            let off = (found / expected).log2() * 12.0;
            assert!(off.abs() < 0.6, "{target:?} track {track}: {found} Hz");
        }
    }
}

/// Above G#8 a machine plays that, and nothing else is a limit: each voice of a PlayStation
/// has noise and recordings of its own.
#[test]
fn only_the_highest_note_is_a_limit() {
    let text = "music M { track { instrument: noise, notes: \"C7\" }
        track { instrument: noise, notes: \"C3\" } }";
    let noises = book(text);
    let piece = &noises.pieces("a.snd")[0];
    let met = limits(&Roll::new(piece, 0, &[]), piece, &noises.band());
    for target in Target::SPACE {
        assert!(met.iter().all(|(_, limit)| !limit.is_on(target)), "{met:?}");
    }
    let play = |note: &str| {
        let text = format!("music M {{ track {{ instrument: organ, notes: \"{note}\" }} }}");
        let book = book(&text);
        let mut machines = Machines::ready(&book.script(&book.pieces("a.snd")[0], 0, &[]));
        record(&mut machines, 6, None)
    };
    let (top, above) = (play("G#8"), play("B8"));
    for ((target, top), (_, above)) in top.iter().zip(&above) {
        assert!(top == above, "{target:?}");
    }
}
