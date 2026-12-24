//! Instruments: what is declared, chosen and carried.

use super::*;
use rivet_mir::instruments::{FmInstrument, WaveSource};

const PLUCK: &str = "instrument PLUCK {
    decay: 2, note: \"C2\",
    fm {
        algorithm: 4, feedback: 3,
        operator { level: 20 } operator { decay: 9, detune: -3 }
        operator { multiple: 2 } operator { }
    }
    wave { fade: 12, cycles: 2, sweep: 3, repeat: 1, waves: \"99 50 | 99 20 | 90\" }
}";

fn playing(declarations: &str, sound: &str) -> String {
    format!("{declarations} sound S {{ {sound} }} start {{ play(S); }}")
}

/// The voice operations of a sound: instrument, pitch and volume.
fn notes(declarations: &str, sound: &str) -> Vec<(i32, i32, i32)> {
    let run = run_with(&playing(declarations, sound), 40, &[]);
    let voices = run.calls.iter().filter(|(op, _)| *op == HalOp::Voice);
    voices.map(|(_, a)| (a[1], a[2], a[3])).collect()
}

fn problem(source: &str, part: &str) {
    let found = messages(source).join("\n");
    assert!(found.contains(part), "`{part}` is not in `{found}`");
}

#[test]
fn a_program_carries_the_targets_part_of_what_it_plays() {
    let source = playing(PLUCK, "instrument: piano, notes: \"C4 PLUCK . PLUCK\"");
    let on = |target| try_compile(&source, target).expect("it compiles").assets;
    let megadrive = on(Target::MegaDrive);
    assert!(megadrive.waves.is_empty());
    let [FmInstrument::Patch(pluck), _] = &megadrive.fm[..] else {
        panic!("{:?}", megadrive.fm)
    };
    assert_eq!((pluck.algorithm, pluck.feedback), (4, 3));
    let [bends, falls, doubled, plain] = pluck.operators;
    assert_eq!((bends.level, falls.decay, falls.detune), (20, 9, -3));
    assert_eq!((doubled.multiple, plain.multiple, plain.attack), (2, 1, 31));
    for target in [Target::Snes, Target::Pc] {
        let assets = on(target);
        assert!(assets.fm.is_empty());
        assert_eq!(assets.waves.len(), 2);
        assert_eq!(assets.waves[0].envelope.fade, 12);
        let WaveSource::Table(table) = &assets.waves[0].source else {
            panic!("no waves")
        };
        assert!(table.is_valid());
        assert_eq!((table.cycles, table.sweep, table.repeat_from), (2, 3, 2));
        assert_eq!(table.waves, [vec![99, 50], vec![99, 20], vec![90]]);
    }
    assert!(compiled("start { }").assets.waves.is_empty());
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
    let mine = "instrument piano { fm { noise: true } wave { noise: true } }";
    let program = compiled(&playing(mine, "instrument: piano, notes: \"C4\""));
    assert_eq!(program.assets.waves[0].source, WaveSource::Noise);
    problem(&format!("{mine} {mine}"), "already declared");
}

#[test]
fn a_missing_part_is_only_missed_where_it_is_needed() {
    let source = playing(
        "instrument CHIP { fm { noise: true } }",
        "instrument: CHIP, notes: \"C4\"",
    );
    assert!(try_compile(&source, Target::MegaDrive).is_ok());
    problem(&source, "`CHIP` cannot be played on this machine");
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
        ("", "needs an `fm` or a `wave` part"),
        ("loud: 3,", "no setting `loud`"),
        ("note: 3, wave { noise: true }", "one note"),
        ("tape { }", "an `fm` and a `wave` part"),
        ("fm { algorithm: 8 }", "7"),
        ("fm { }", "four `operator` blocks"),
        ("fm { tape { } }", "blocks named `operator`"),
        ("fm { noise: true, feedback: 2 }", "no other settings"),
        ("wave { }", "`waves` is missing"),
        ("wave { waves: 3 }", "written as a string"),
        ("wave { waves: \"99 100\" }", "`100` is not a level"),
        ("wave { waves: \"99 | 0 0\" }", "not all of them 0"),
        ("wave { waves: \"\" }", "not all of them 0"),
        ("wave { cycles: 3, waves: \"99\" }", "1, 2 or 4"),
        (
            "wave { repeat: 2, waves: \"99\" }",
            "more than there are waves",
        ),
        ("wave { noise: true, sweep: 2 }", "no setting `sweep`"),
        ("wave { waves: \"99\" operator { } }", "no blocks here"),
    ] {
        problem(&format!("instrument I {{ {inside} }} start {{ }}"), message);
    }
    let many = vec!["9"; 17].join("|");
    let long = vec!["9"; 64].join(" ");
    let wave = |waves: &str| format!("instrument I {{ wave {{ waves: \"{waves}\" }} }}");
    problem(&wave(&many), "at most 16 waves");
    problem(&wave(&long), "up to 63 harmonics");
}

#[test]
fn a_program_has_room_for_so_many_waves() {
    let sixteen = vec!["9"; 16].join("|");
    let names = ["A1x", "B1x", "C1x", "D1x", "E1x"];
    let declared: String = names
        .iter()
        .map(|n| format!("instrument {n} {{ note: \"C4\", wave {{ waves: \"{sixteen}\" }} }}"))
        .collect();
    let four = playing(&declared, "notes: \"A1x B1x C1x D1x\", instrument: A1x");
    assert_eq!(compiled(&four).assets.waves.len(), 4);
    let five = playing(&declared, "notes: \"A1x B1x C1x D1x E1x\", instrument: A1x");
    problem(&five, "more than 64 waves");
}
