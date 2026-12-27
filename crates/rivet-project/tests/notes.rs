//! The room for notes, on the machines that keep them in a table: the PC and
//! the Mega Drive.

mod common;

use common::machine;
use rivet_machine::Pad;
use rivet_project::{Project, Target, Unsaved};

/// A song of four tracks of 1024 steps each, its own by `number`.
fn song(number: usize) -> String {
    const NOTES: [&str; 8] = ["C4", "D4", "E4", "F4", "G4", "A4", "B4", "C5"];
    let mut text = format!("music SONG{number} {{ speed: 3,\n");
    for track in 0..4 {
        let step = |step| NOTES[(number + track * 2 + step * (number + 1)) % 8];
        let words: Vec<&str> = (0..1024).map(step).collect();
        text += &format!("track {{ notes: \"{}\" }}\n", words.join(" "));
    }
    text + "}\n"
}

const EFFECT: &str = "sound OVER { instrument: bell, volume: 15, speed: 30, notes: \"C6 G6\" }\n";

/// What a machine plays in two seconds of a program with these sounds.
fn heard(sounds: String, song: usize, target: Target) -> Vec<[f32; 2]> {
    let files = Unsaved::from([("src/sound.snd".into(), sounds.into_bytes())]);
    let code = format!("on start {{ play_music(SONG{song}); play(OVER); }}");
    let mut machine = machine(&code, &files, target);
    let mut audio = Vec::new();
    for _ in 0..120 {
        machine.step([Pad(0); 2]).expect("it runs");
        machine.take_audio(&mut audio);
    }
    audio
}

/// On the PC, a song sounds sample for sample as it does when it is the only one.
/// The emulated Mega Drive's samples of two such programs are not equal, so
/// they are not compared; which notes its chip is told of,
/// `rivet-m68k/tests/notes.rs` checks.
#[test]
fn forty_kb_of_songs_build_and_play() {
    let all: String = (0..5).map(song).collect();
    let all = format!("{all}{EFFECT}");
    for target in [Target::Pc, Target::MegaDrive] {
        let what = target.title();
        let first = heard(all.clone(), 0, target);
        let last = heard(all.clone(), 4, target);
        assert!(
            first.iter().any(|sample| sample[0] != 0.0),
            "{what}: silent"
        );
        assert!(first != last, "{what}: the songs are alike");
        if target == Target::Pc {
            let alone = heard(song(0) + EFFECT, 0, target);
            assert!(first == alone, "the first song");
            let alone = heard(song(4) + EFFECT, 4, target);
            assert!(last == alone, "the last song");
        }
    }
}

/// A variable that no sound was put in is silent, even where the table of notes has
/// nothing else in it.
#[test]
fn an_unset_sound_is_silent() {
    let files = Unsaved::from([("src/sound.snd".into(), Vec::new())]);
    let code = "struct Foe { cry: sound, theme: music }
        on start { let foe = spawn(Foe {}); play(foe[Foe].cry); play_music(foe[Foe].theme); }";
    for target in Target::FLAT {
        let mut machine = machine(code, &files, target);
        let mut audio = Vec::new();
        for frame in 0..60 {
            if let Err(problem) = machine.step([Pad(0); 2]) {
                panic!("{}, frame {frame}: {problem}", target.title());
            }
            machine.take_audio(&mut audio);
        }
        // An idle Mega Drive's output is steady, but not 0.
        let moves = |pair: &[[f32; 2]]| (pair[1][0] - pair[0][0]).abs() > 0.004;
        assert!(!audio.windows(2).any(moves), "{}: a sound", target.title());
    }
}

/// What is wrong with a program that has these sounds.
fn problems(sounds: String, target: Target) -> Vec<String> {
    let files = Unsaved::from([
        ("src/main.rv".into(), b"on start { }".to_vec()),
        ("src/sound.snd".into(), sounds.into_bytes()),
    ]);
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
    let project = Project::open(root).expect("a manifest");
    let found = project.check(target, &files).err().unwrap_or_default();
    found.iter().map(ToString::to_string).collect()
}

#[test]
fn more_notes_than_fit_are_an_error() {
    // 36864 steps, a byte each.
    let sounds: String = (0..9).map(song).collect();
    for target in [Target::Pc, Target::MegaDrive] {
        // The eighth song is the one that no longer fits.
        let wanted = "src/sound.snd:43:7: the sounds take more than 32 KiB";
        assert_eq!(problems(sounds.clone(), target), [wanted]);
    }
}

#[test]
fn a_track_that_names_129_drums_is_an_error_at_its_notes() {
    let mut sounds = String::new();
    let mut notes = Vec::new();
    for drum in 0..129 {
        sounds += &format!("instrument K{drum} {{ note: \"C3\", fm {{ noise: true }} }}\n");
        notes.push(format!("K{drum}"));
    }
    sounds += &format!("sound ROLL {{\n notes: \"{}\" }}", notes.join(" "));
    // The Super Nintendo too, so that a program builds for all machines or none.
    for target in Target::FLAT {
        let wanted = "src/sound.snd:131:9: a track names at most 128 different instruments";
        assert_eq!(problems(sounds.clone(), target), [wanted]);
    }
}
