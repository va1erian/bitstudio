//! Instruments: what is declared, chosen and carried.

use super::*;
use rivet_mir::instruments::{FmInstrument, NoteRange};

const PLUCK: &str = "instrument PLUCK {
    decay: 2, note: \"C2\",
    fm {
        algorithm: 4, feedback: 3,
        operator { level: 20 } operator { decay: 9, detune: -3 }
        operator { multiple: 2 } operator { }
    }
}";

/// A sound file with `declarations` and the sound `S`, which is played.
fn playing(declarations: &str, sound: &str) -> String {
    format!("{declarations} sound S {{ {sound} }}")
}

const PLAY: &str = "on start { play(S); }";

fn built(sounds: &str, target: Target) -> Result<Program, Vec<Diagnostic>> {
    try_sounds(sounds, PLAY, target)
}

fn program_of(sounds: &str) -> Program {
    built(sounds, Target::Pc).unwrap_or_else(|problems| panic!("{problems:#?}"))
}

/// The voice operations of a sound: instrument, pitch and volume.
fn notes(declarations: &str, sound: &str) -> Vec<(i32, i32, i32)> {
    let run = run(&program_of(&playing(declarations, sound)), 40, &[]);
    let voices = run.calls.iter().filter(|(op, _)| *op == HalOp::Voice);
    voices.map(|(_, a)| (a[1], a[2], a[3])).collect()
}

fn problem(sounds: &str, part: &str) {
    let found = sound_messages(sounds, "").join("\n");
    assert!(found.contains(part), "`{part}` is not in `{found}`");
}

#[test]
fn a_program_carries_what_it_plays() {
    let source = playing(PLUCK, "instrument: piano, notes: \"C4 PLUCK . PLUCK A4\"");
    for target in Target::ALL {
        let assets = built(&source, target).expect("it compiles").assets;
        let [FmInstrument::Patch(pluck), FmInstrument::Patch(_)] = &assets.instruments[..] else {
            panic!("{:?}", assets.instruments)
        };
        assert_eq!((pluck.algorithm, pluck.feedback), (4, 3));
        let [bends, falls, doubled, plain] = pluck.operators;
        assert_eq!((bends.level, falls.decay, falls.detune), (20, 9, -3));
        assert_eq!((doubled.multiple, plain.multiple, plain.attack), (2, 1, 31));
        // Only recordings need to know at which notes.
        let played = NoteRange::of(60 * 16).with(69 * 16);
        let ranges = match target {
            Target::Snes => vec![Some(NoteRange::of(36 * 16)), Some(played)],
            _ => Vec::new(),
        };
        assert_eq!(assets.ranges, ranges);
    }
    assert!(compiled("on start { }").assets.instruments.is_empty());
}

#[test]
fn notes_can_name_instruments() {
    let found = notes(
        PLUCK,
        "volume: 9, speed: 5, vibrato: 0, notes: \"A4 PLUCK\"",
    );
    let struck: Vec<_> = found
        .iter()
        .filter(|n| n.2 == 9)
        .map(|n| (n.0, n.1))
        .collect();
    // The second keeps its own pitch and, losing half a step a frame, its fall.
    assert_eq!(struck[0], (1, 69 * 16));
    assert!(struck.contains(&(0, 36 * 16)), "{found:?}");
    assert!(found.contains(&(0, 36 * 16, 8)), "{found:?}");
}

#[test]
fn tracks_have_the_last_word() {
    let own = notes(
        PLUCK,
        "instrument: PLUCK, volume: 8, speed: 9, notes: \"C4\"",
    );
    assert_eq!(own.iter().map(|n| n.2).min(), Some(0));
    assert!(own.contains(&(0, 60 * 16, 5)), "{own:?}");
    let kept = notes(
        PLUCK,
        "instrument: PLUCK, decay: 0, volume: 8, speed: 9, notes: \"C4\"",
    );
    assert!(kept.iter().all(|n| n.2 == 8 || n.2 == 0), "{kept:?}");
}

#[test]
fn a_program_may_use_the_librarys_names() {
    let mine = "instrument piano { fm { noise: true } }";
    let program = program_of(&playing(mine, "instrument: piano, notes: \"C4\""));
    assert_eq!(program.assets.instruments, [FmInstrument::Noise]);
    problem(&format!("{mine} {mine}"), "already declared");
}

#[test]
fn mistakes_are_named() {
    let play = |sound: &str| playing("", sound);
    problem(
        &play("instrument: kazoo, notes: \"C4\""),
        "no instrument `kazoo`",
    );
    problem(&play("wave: square, notes: \"C4\""), "no setting `wave`");
    problem(&play("notes: \"C4 kazoo\""), "kazoo");
    problem(&play("notes: \"C4 piano\""), "piano");
    for (inside, message) in [
        ("", "needs an `fm` part"),
        ("loud: 3,", "no setting `loud`"),
        ("note: 3, fm { noise: true }", "one note"),
        ("wave { waves: \"99\" }", "one `fm` part"),
        ("fm { noise: true } fm { noise: true }", "one `fm` part"),
        ("fm { algorithm: 8 }", "7"),
        ("fm { }", "four `operator` blocks"),
        ("fm { tape { } }", "blocks named `operator`"),
        ("fm { noise: true, feedback: 2 }", "no other settings"),
    ] {
        problem(&format!("instrument I {{ {inside} }}"), message);
    }
}

#[test]
fn the_super_nintendo_has_room_for_so_many_recordings() {
    let source = |count: usize| {
        let names: Vec<String> = (0..count).map(|n| format!("I{n}")).collect();
        let four = "operator {} ".repeat(4);
        let declare = |name| format!("instrument {name} {{ note: \"C4\", fm {{ {four} }} }}");
        let declared: String = names.iter().map(declare).collect();
        let notes = format!("instrument: I0, notes: \"{}\"", names.join(" "));
        playing(&declared, &notes)
    };
    assert!(built(&source(64), Target::Snes).is_ok());
    let Err(problems) = built(&source(65), Target::Snes) else {
        panic!("65 fit")
    };
    assert!(format!("{problems:?}").contains("more than 64 recordings"));
    assert!(built(&source(65), Target::MegaDrive).is_ok());
}
