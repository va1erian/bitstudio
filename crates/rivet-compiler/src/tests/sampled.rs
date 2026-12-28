//! Instruments that are recordings.

use super::*;
use rivet_mir::instruments::{NoteRange, Sample, Timbre};
use rivet_sample::Wave;

pub(super) fn tone() -> Wave {
    Wave {
        rate: 8000,
        samples: (0..200).collect(),
        root: Some(69 * 16),
        repeat: Some(50),
    }
}

const SOUNDS: &str = "
    instrument TONE { note: \"C2\", sample { file: \"tone.wav\" } }
    sound FIRST { notes: \"C4\" }
    sound HITS { notes: \"TONE . TONE\" }
    sound HIGH { instrument: TONE, notes: \"C5\" }";

fn built(sounds: &str, code: &str, target: Target) -> Program {
    try_sounds(sounds, code, target).unwrap_or_else(|problems| panic!("{problems:#?}"))
}

fn sample(settings: &str) -> Sample {
    let sounds = format!(
        "instrument T {{ sample {{ file: \"tone.wav\", {settings} }} }}
        sound S {{ instrument: T, notes: \"C4\" }}"
    );
    let program = built(&sounds, "on start { play(S); }", Target::Pc);
    match &program.assets.instruments[..] {
        [Timbre::Sample(sample)] => sample.clone(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_recording_is_carried_with_what_its_file_says() {
    let plain = sample("");
    assert_eq!(plain.samples[..], tone().samples);
    assert_eq!((plain.rate, plain.repeat), (8000, Some(50)));
    assert_eq!((plain.root, plain.release), (69 * 16, 8));
    let told = sample("root: \"C3\", release: 15");
    assert_eq!((told.root, told.release), (48 * 16, 15));
}

#[test]
fn it_is_one_recording_at_all_its_notes() {
    let code = "on start { play(FIRST); play(HITS); play(HIGH); }";
    for target in [Target::MegaDrive, Target::Snes] {
        let assets = built(SOUNDS, code, target).assets;
        let range = NoteRange::of(36 * 16).with(72 * 16);
        assert_eq!(assets.ranges[1], Some(range));
    }
    let usage = crate::sounds(rivet_mir::Kind::Flat, &with_sounds(SOUNDS, ""), &Project).usage;
    assert_eq!((usage.instruments, usage.recordings), (2, 2));
}

#[test]
fn with_both_parts_only_the_mega_drive_plays_fm() {
    let sample = "sample { file: \"tone.wav\" }";
    for parts in [
        format!("fm {{ noise: true }} {sample}"),
        format!("{sample} fm {{ noise: true }}"),
    ] {
        let sounds =
            format!("instrument I {{ {parts} }} sound S {{ instrument: I, notes: \"C4\" }}");
        for target in Target::FLAT {
            let assets = built(&sounds, "on start { play(S); }", target).assets;
            let recorded = matches!(assets.instruments[..], [Timbre::Sample(_)]);
            assert_eq!(recorded, target != Target::MegaDrive, "{target:?}");
        }
    }
}

/// The room for recordings is small, and how they are played is up to the notes.
#[test]
fn instruments_with_the_same_recording_share_it() {
    let sounds = "instrument A { sample { file: \"tone.wav\" } }
        instrument B { decay: 3, fm { noise: true } sample { file: \"tone.wav\" } }
        instrument C { sample { file: \"tone.wav\", release: 3 } }
        sound S { instrument: A, notes: \"C4\" }
        sound T { instrument: B, notes: \"C5\" }
        sound U { instrument: C, notes: \"C5\" }";
    let code = "on start { play(S); play(T); play(U); }";
    for (target, count) in [(Target::Snes, 2), (Target::Pc, 2), (Target::MegaDrive, 3)] {
        let assets = built(sounds, code, target).assets;
        assert_eq!(assets.instruments.len(), count, "{target:?}");
    }
    let range = built(sounds, code, Target::Snes).assets.ranges[0];
    assert_eq!(range, Some(NoteRange::of(60 * 16).with(72 * 16)));
}

/// Only then can a Mega Drive play it as a drum.
#[test]
fn it_is_told_whether_notes_leave_their_pitch() {
    let bends = |manner: &str| {
        let sounds = format!(
            "instrument TONE {{ note: \"C4\", {manner} sample {{ file: \"tone.wav\" }} }}
            sound A {{ notes: \"TONE\" }} sound B {{ notes: \"C4 TONE\" }}"
        );
        let assets = built(&sounds, "on start { play(A); play(B); }", Target::MegaDrive).assets;
        assets.ranges[0].expect("it is struck").bends
    };
    assert!(!bends("") && !bends("decay: 2,"));
    assert!(bends("slide: -3,") && bends("vibrato: 2,"));
}

/// Which voices the effects of a program strike.
fn voices(sounds: &str, target: Target) -> Vec<i32> {
    let code = "let ALL: [sound; 5] = [FIRST, FIRST, HITS, HIGH, FIRST];
        let mut next: u16 = 0;
        system effects if next < 5 { play(ALL[next]); next += 1; }";
    let run = run(&built(sounds, code, target), 30, &[]);
    let struck = run.calls.iter();
    let mut voices: Vec<i32> = struck
        .filter(|(op, args)| *op == HalOp::Voice && args[3] > 0)
        .map(|(_, args)| args[0])
        .collect();
    voices.dedup();
    voices
}

#[test]
fn the_mega_drive_keeps_a_voice_for_samples() {
    assert_eq!(voices(SOUNDS, Target::MegaDrive), [4, 5, 4]);
    let without = SOUNDS.replace("sample { file: \"tone.wav\" }", "fm { noise: true }");
    let both = voices(&without, Target::MegaDrive);
    assert_eq!(both, voices(SOUNDS, Target::Pc));
}

/// The sixth voice has no FM there, so not every effect with a sample can go to it.
#[test]
fn an_effect_with_other_notes_too_goes_where_all_are_heard() {
    for mixed in [
        "notes: \"TONE kick\"",
        "instrument: TONE, notes: \"C4 kick\"",
    ] {
        let sounds = SOUNDS.replace("notes: \"TONE . TONE\"", mixed);
        assert_eq!(voices(&sounds, Target::MegaDrive), [4, 5, 4], "{mixed}");
        let only = sounds.replace("instrument: TONE, notes: \"C5\"", "notes: \"C5\"");
        assert_eq!(voices(&only, Target::MegaDrive), [4], "{mixed}");
    }
}

#[test]
fn mistakes_are_named() {
    for (inside, message) in [
        ("", "needs a `file`"),
        ("file: \"no.wav\"", "cannot read `no.wav`: no such file"),
        ("file: \"bad.wav\"", "cannot read `bad.wav`: the WAV file"),
        ("file: 3", "the name of a WAV file"),
        ("file: \"tone.wav\", root: \"X\"", "one note"),
        ("file: \"tone.wav\", release: 16", "from 0 to 15"),
        ("file: \"tone.wav\", loud: 1", "no setting `loud`"),
        ("file: \"tone.wav\", fm { }", "no blocks here"),
    ] {
        let sounds = format!("instrument I {{ sample {{ {inside} }} }}");
        let found = sound_messages(&sounds, "").join("\n");
        assert!(found.contains(message), "`{message}` is not in `{found}`");
    }
    for part in ["sample { file: \"tone.wav\" }", "fm { noise: true }"] {
        let found = sound_messages(&format!("instrument I {{ {part} {part} }}"), "");
        assert!(found[0].contains("one `sample` part"), "{found:?}");
    }
    // The part that a machine does not play is checked all the same.
    let both = "instrument I { fm { noise: true } sample { file: \"no.wav\" } }";
    let found = sound_messages(both, "").join("\n");
    assert!(found.contains("cannot read `no.wav`"), "{found}");
}
