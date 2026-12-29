//! Instruments that are recordings, in the editor.

use bitstudio_sound::{Book, Limit, Machines, Recordings, Roll, Voice, limits};
use rivet_compiler::Source;
use rivet_project::{Kind, Project, Target, Unsaved};

fn sampler() -> Book {
    example("sampler").0
}

/// The sounds of an example, and the names of its sources.
fn example(name: &str) -> (Book, Vec<String>) {
    let root = format!("{}/../../examples/{name}", env!("CARGO_MANIFEST_DIR"));
    let project = Project::open(root).expect("an example");
    let files = Unsaved::new();
    let sources = project.sources(Target::Pc, &files).expect("sources");
    let book = Book::read(Kind::Flat, &sources, &project.files(&files));
    (book, sources.into_iter().map(|s| s.name).collect())
}

/// How loud the loudest of half a second is on each machine.
fn loudest(machines: &mut Machines, key: Option<u8>) -> [f32; 3] {
    let mut most = [0.0_f32; 3];
    for _ in 0..30 {
        machines.step(key);
        for (most, target) in most.iter_mut().zip(Target::FLAT) {
            let sound = machines.sound(target).windows(40);
            let changes = sound.map(|w| (w[39][0] - w[0][0]).abs());
            *most = changes.fold(*most, f32::max);
        }
    }
    most
}

#[test]
fn a_recording_is_heard_from_the_keyboard_and_in_an_effect() {
    let book = sampler();
    let mut keys = Machines::ready(&book.keyboard(&Voice::plain("CHOIR")));
    assert_eq!(keys.problems(), []);
    let heard = loudest(&mut keys, Some(33));
    assert!(heard.iter().all(|level| *level > 0.02), "{heard:?}");

    let pieces = book.pieces("src/sound.snd");
    let hit = pieces.iter().find(|p| p.name == "HIT").expect("an effect");
    let mut machines = Machines::ready(&book.script(hit, 0, &[]));
    assert_eq!(machines.problems(), []);
    let heard = loudest(&mut machines, None);
    assert!(heard.iter().all(|level| *level > 0.02), "{heard:?}");
}

#[test]
fn a_file_that_is_not_there_is_the_instruments_problem() {
    let source = |text: &str| Source {
        name: "a.snd".into(),
        text: text.into(),
    };
    let text = "instrument A { sample { file: \"none.wav\" } }";
    let book = Book::read(Kind::Flat, &[source(text)], &Recordings::default());
    let problem = book.instruments("a.snd")[0].problems.everywhere();
    assert!(problem.is_some_and(|p| p.contains("none.wav")));
}

#[test]
fn two_recordings_at_once_are_too_many_for_one_machine_unless_one_is_a_drum() {
    let snare = "track { notes: \". SNARE .\" }";
    let choir = "track { instrument: CHOIR, notes: \"C4 - -\" }";
    let string = "track { instrument: STRING, notes: \". C4 D4\" }";
    let kick = "track { notes: \"KICK - .\" }";
    for (tracks, found) in [
        ([kick, snare], 2),
        ([choir, snare], 0),
        ([choir, string], 2),
    ] {
        assert_eq!(
            met(&tracks.concat()),
            vec![Limit::OneSample; found],
            "{tracks:?}"
        );
    }
}

#[test]
fn what_has_a_voice_too_is_no_recording_for_the_mega_drive() {
    let choir = "track { instrument: CHOIR, notes: \"C4 - -\" }";
    let both = "track { instrument: BOTH, notes: \". C4 D4\" }";
    let own = "instrument BOTH { fm { noise: true } sample { file: \"samples/choir.wav\" } }";
    assert_eq!(met_with(own, &[choir, both].concat()), []);
    // It is noise there, and never on the Super Nintendo.
    let noise = "track { instrument: noise, notes: \"C6 - -\" }";
    let found = met_with(own, &[noise, both].concat());
    assert!(!found.is_empty() && found.iter().all(|limit| *limit == Limit::OneNoise));
}

/// The limits that a song with these tracks meets.
fn met(tracks: &str) -> Vec<Limit> {
    met_with("", tracks)
}

/// The same, with declarations of its own.
fn met_with(own: &str, tracks: &str) -> Vec<Limit> {
    let book = sampler();
    let text = book.text("src/sound.snd").expect("the file");
    let song = format!("music TWO {{ speed: 1, {tracks} }}");
    let book = book.with("src/sound.snd", &format!("{text}\n{own}\n{song}"));
    let pieces = book.pieces("src/sound.snd");
    let two = pieces.iter().find(|p| p.name == "TWO").expect("the song");
    assert_eq!(two.problems.everywhere(), None);
    let found = limits(&Roll::new(two, 0, &[]), two, &book.band());
    found.into_iter().map(|(_, limit)| limit).collect()
}

/// Every song of the games, where the Mega Drive has the FM voices for the rest.
#[test]
fn the_games_never_want_two_recorded_tunes_at_once() {
    for name in [
        "bricks",
        "chess",
        "copper",
        "emberfall",
        "rally",
        "shapes",
        "tether",
    ] {
        let (book, files) = example(name);
        let mut songs = 0;
        for file in &files {
            for piece in book.pieces(file) {
                assert_eq!(piece.problems.everywhere(), None, "{name}: {}", piece.name);
                let found = limits(&Roll::new(piece, 0, &[]), piece, &book.band());
                let clash = found.iter().any(|(_, limit)| *limit == Limit::OneSample);
                assert!(!clash, "{name}: {}", piece.name);
                songs += 1;
            }
        }
        assert!(songs > 0, "{name}");
    }
}
