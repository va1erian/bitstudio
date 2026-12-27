//! Every song and effect of the examples on every machine.

use bitstudio_sound::{
    Book, KEYS, LOWEST_KEY, Machines, Piece, Recordings, Roll, Step, Voice, builtin, limits,
};
use rivet_compiler::Source;
use rivet_machine::Pad;
use rivet_project::{Game, Project, Target, Unsaved};
use std::collections::BTreeMap;

/// Louder than what the machines make of silence.
const HEARD: f32 = 0.004;

/// The samples in a millisecond.
const MILLISECOND: usize = rivet_machine::SAMPLE_RATE as usize / 1000;

fn example(name: &str) -> (Vec<Source>, Book) {
    let root = format!("{}/../../examples/{name}", env!("CARGO_MANIFEST_DIR"));
    let project = Project::open(root).expect("an example");
    let sources = project.sources(&Unsaved::new()).expect("sources");
    let book = Book::read(&sources, &project.files(&Unsaved::new()));
    (sources, book)
}

/// Where the sound changes by more than a trace within a millisecond. The level
/// alone does not tell: switched on, a Mega Drive takes a while to settle.
fn first_sound(samples: &[[f32; 2]]) -> Option<usize> {
    let changes = |slice: &[[f32; 2]]| (slice[MILLISECOND][0] - slice[0][0]).abs() > HEARD;
    samples.windows(MILLISECOND + 1).position(changes)
}

/// The milliseconds from Start to the first sound of each machine.
fn starts(book: &Book, piece: &Piece) -> Vec<f64> {
    let mut machines = Machines::ready(&book.script(piece, 0, &[]));
    assert_eq!(machines.problems(), [], "{}", piece.name);
    let mut heard: BTreeMap<usize, Vec<[f32; 2]>> = BTreeMap::new();
    // A track may begin with rests.
    let first = piece.tracks.iter().map(|track| {
        let rests = track
            .steps
            .iter()
            .take_while(|s| matches!(s, Step::Rest | Step::Hold));
        rests.count() as u32 * track.speed
    });
    for _ in 0..first.min().unwrap_or(0) + 40 {
        machines.step(None);
        for (place, target) in Target::FLAT.into_iter().enumerate() {
            heard
                .entry(place)
                .or_default()
                .extend(machines.sound(target));
        }
    }
    let start = |samples: &Vec<[f32; 2]>| {
        let at = first_sound(samples);
        let at = at.unwrap_or_else(|| panic!("{} is silent", piece.name));
        at as f64 / f64::from(rivet_machine::SAMPLE_RATE) * 1000.0
    };
    heard.values().map(start).collect()
}

/// Plays everything in all sources of an example, and says how much that is.
fn all_play(name: &str) -> usize {
    let (sources, book) = example(name);
    play_all(&sources, &book)
}

fn play_all(sources: &[Source], book: &Book) -> usize {
    let mut count = 0;
    for piece in sources.iter().flat_map(|source| book.pieces(&source.name)) {
        count += 1;
        assert_eq!(piece.problems.everywhere(), None, "{}", piece.name);
        let starts = starts(book, piece);
        println!("{:14} {starts:.1?} ms", piece.name);
        let first = starts.iter().copied().fold(f64::MAX, f64::min);
        let last = starts.iter().copied().fold(0.0, f64::max);
        let two_frames = 2.0 / 60.0 * 1000.0;
        let near = last - first < two_frames;
        assert!(near, "{} starts apart: {starts:?}", piece.name);
    }
    count
}

/// What a new project starts with, which no machine changes either.
#[test]
fn the_starter_plays_everywhere() {
    let source = |name: &str, text: &str| Source {
        name: name.into(),
        text: text.into(),
    };
    let sources = [
        source(
            "main.rv",
            include_str!("../../rivet-project/templates/starter/src/main.rv"),
        ),
        source(
            "sound.snd",
            include_str!("../../rivet-project/templates/starter/src/sound.snd"),
        ),
    ];
    let book = Book::read(&sources, &Recordings::default());
    assert_eq!(play_all(&sources, &book), 2);
    let tune = &book.pieces("sound.snd")[0];
    let roll = Roll::new(tune, 0, &[]);
    assert_eq!(limits(&roll, tune, &book.band()), []);
}

#[test]
fn bricks_plays_everywhere() {
    assert!(all_play("bricks") > 0);
}

#[test]
fn chess_plays_everywhere() {
    assert!(all_play("chess") > 0);
}

#[test]
fn emberfall_plays_everywhere() {
    assert!(all_play("emberfall") > 0);
}

#[test]
fn the_other_examples_play_everywhere() {
    let examples = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples");
    for entry in std::fs::read_dir(examples).expect("the examples") {
        let name = entry.expect("an example").file_name();
        let name = name.to_str().expect("a name").to_owned();
        if !["bricks", "chess", "emberfall"].contains(&name.as_str()) {
            println!("{name}: {} songs and effects", all_play(&name));
        }
    }
}

/// The program that plays a piece has none of the constants of the project.
#[test]
fn instruments_made_with_constants_play_everywhere() {
    let constants = "let LOUD: i16 = 20; let NOISY: bool = false;";
    let text = "instrument MINE {
            decay: LOUD / 10, vibrato: LOUD - 18,
            fm {
                noise: NOISY, algorithm: LOUD / 5, feedback: LOUD / 10,
                operator { level: LOUD, detune: 0 - LOUD / 10 }
                operator { decay: LOUD / 2, multiple: 1 }
                operator { attack: LOUD + 11 }
                operator { release: LOUD / 4 }
            }
        }
        sound S { instrument: MINE, volume: LOUD / 2, notes: \"C4 - E4 -\" }";
    let source = |name: &str, text: &str| Source {
        name: name.into(),
        text: text.into(),
    };
    let book = Book::read(
        &[source("main.rv", constants), source("a.snd", text)],
        &Recordings::default(),
    );
    let piece = &book.pieces("a.snd")[0];
    assert_eq!(piece.problems.everywhere(), None);
    let program = book.script(piece, 0, &[]).sounds;
    assert!(
        !program.contains("LOUD") && !program.contains("NOISY"),
        "{program}"
    );
    assert_eq!(starts(&book, piece).len(), 3);
}

/// The loudness of each semitone from C2 to B7 in each twentieth of a second.
/// Unlike the wave itself this does not depend on where in its cycle a voice
/// was when it was struck, which on the consoles is a matter of chance.
fn pitches(samples: &[[f32; 2]]) -> Vec<Vec<f32>> {
    let rate = rivet_machine::SAMPLE_RATE as f32;
    let strength = |slice: &[[f32; 2]], semitone: i32| {
        let pitch = 440.0 * ((semitone - 69) as f32 / 12.0).exp2();
        let turn = std::f32::consts::TAU * pitch / rate;
        let mean = slice.iter().map(|s| s[0]).sum::<f32>() / slice.len() as f32;
        let (mut x, mut y) = (0.0, 0.0);
        for (at, sample) in slice.iter().enumerate() {
            // A window without edges, so that each tone stays in its semitone.
            let part = at as f32 / slice.len() as f32;
            let window = 0.5 - 0.5 * (std::f32::consts::TAU * part).cos();
            let value = (sample[0] - mean) * window;
            let angle = turn * at as f32;
            x += value * angle.cos();
            y += value * angle.sin();
        }
        x.hypot(y)
    };
    let slices = samples.chunks_exact(samples.len() / 20);
    let row = |slice| {
        (36..108)
            .map(|semitone| strength(slice, semitone))
            .collect()
    };
    slices.map(row).collect()
}

/// How alike two sounds are: 1 is the same, 0 has nothing in common.
fn likeness(a: &[[f32; 2]], b: &[[f32; 2]]) -> f32 {
    let (a, b) = (pitches(a), pitches(b));
    let dot = |a: &[Vec<f32>], b: &[Vec<f32>]| -> f32 {
        let pairs = a.iter().flatten().zip(b.iter().flatten());
        pairs.map(|(a, b)| a * b).sum()
    };
    dot(&a, &b) / (dot(&a, &a) * dot(&b, &b)).sqrt()
}

/// The same, if one may be up to half a frame later than the other: the Super Nintendo's
/// sound processor has a clock of its own, so it drifts from the pictures.
fn likeness_nearby(a: &[[f32; 2]], b: &[[f32; 2]]) -> f32 {
    let half = rivet_machine::SAMPLE_RATE as usize / 120;
    let end = a.len().min(b.len()) - half;
    let later = likeness(&a[half..half + end], &b[..end]);
    let earlier = likeness(&a[..end], &b[half..half + end]);
    likeness(a, b).max(later).max(earlier)
}

/// A second of sound from the first note on.
fn from_first(samples: &[[f32; 2]]) -> &[[f32; 2]] {
    let second = rivet_machine::SAMPLE_RATE as usize;
    let first = first_sound(samples).expect("a sound");
    &samples[first..first + second]
}

/// Emberfall with its effects turned down to nothing.
fn without_effects(project: &Project) -> Unsaved {
    let file = "src/options.rv";
    let text = std::fs::read_to_string(project.root().join(file)).expect("the options");
    let silent = text.replace("effects: i16 = 10", "effects: i16 = 0");
    assert_ne!(text, silent, "the options have changed");
    Unsaved::from([(file.to_owned(), silent.into_bytes())])
}

/// Emberfall plays this song on its title screen, where flames are heard over it.
#[test]
fn a_preview_sounds_like_the_game() {
    // The Super Nintendo is silent for up to two seconds, while it gets its recordings.
    const FRAMES: u32 = 210;
    let root = format!("{}/../../examples/emberfall", env!("CARGO_MANIFEST_DIR"));
    let project = Project::open(root).expect("an example");
    let (_, book) = example("emberfall");
    let pieces = book.pieces("src/sound.snd");
    let play = |name: &str| {
        let piece = pieces.iter().find(|p| p.name == name).expect("a song");
        let mut machines = Machines::ready(&book.script(piece, 0, &[]));
        let mut heard = Target::FLAT.map(|_| Vec::new());
        for _ in 0..FRAMES {
            machines.step(None);
            for (samples, target) in heard.iter_mut().zip(Target::FLAT) {
                samples.extend_from_slice(machines.sound(target));
            }
        }
        heard
    };
    let (preview, other) = (play("TITLE_SONG"), play("BATTLE_SONG"));
    for (place, target) in Target::FLAT.into_iter().enumerate() {
        let program = project
            .check(target, &without_effects(&project))
            .expect("it compiles");
        let game = Game::build(&program).expect("the game builds");
        let mut machine = game.machine().expect("it starts");
        let mut heard = Vec::new();
        for _ in 0..FRAMES {
            machine.step([Pad(0); 2]).expect("it runs");
            machine.take_audio(&mut heard);
        }
        let same = likeness(from_first(&heard), from_first(&preview[place]));
        let different = likeness(from_first(&heard), from_first(&other[place]));
        println!("{target:?}: {same:.3} like the preview, {different:.3} like another");
        assert!(same > 0.95, "{target:?}: {same}");
        assert!(different < 0.8, "{target:?}: {different}");
    }
}

/// What each machine plays in `count` frames from here on.
fn record(machines: &mut Machines, count: u32, key: Option<u8>) -> [Vec<[f32; 2]>; 3] {
    let mut heard = Target::FLAT.map(|_| Vec::new());
    for _ in 0..count {
        machines.step(key);
        for (samples, target) in heard.iter_mut().zip(Target::FLAT) {
            samples.extend_from_slice(machines.sound(target));
        }
    }
    heard
}

/// A song that starts in the middle is what it is there when it is played from
/// the beginning.
#[test]
fn a_song_can_start_anywhere() {
    let (_, book) = example("emberfall");
    let pieces = book.pieces("src/sound.snd");
    let piece = pieces.iter().find(|p| p.name == "BATTLE_SONG").unwrap();
    // The second place is in the second round.
    for from in [500, piece.frames() + 333] {
        let play = |wanted: u32| {
            let script = book.script(piece, wanted, &[]);
            assert!(script.start <= wanted && wanted - script.start <= 120.max(wanted));
            let mut machines = Machines::ready(&script);
            machines.skip(u64::from(from - script.start));
            (script.start, record(&mut machines, 90, None))
        };
        let ((start, whole), (turned, part)) = (play(0), play(from));
        assert_eq!(start, 0);
        assert!(turned > from - 120, "{turned}");
        for (place, target) in Target::FLAT.into_iter().enumerate() {
            let same = likeness_nearby(&whole[place], &part[place]);
            println!("{target:?} from {from}: {same:.3}");
            assert!(same > 0.95, "{target:?} from {from}: {same}");
        }
    }
}

#[test]
fn a_silent_track_is_not_heard() {
    let text = "music M { track { notes: \"C4 - - -\" } track { notes: \"C6 - - -\" } }";
    let source = |text: &str| Source {
        name: "a.snd".into(),
        text: text.into(),
    };
    let book = Book::read(&[source(text)], &Recordings::default());
    let alone = Book::read(
        &[source("music M { track { notes: \"C4 - - -\" } }")],
        &Recordings::default(),
    );
    let play = |book: &Book, silent: &[bool]| {
        let script = book.script(&book.pieces("a.snd")[0], 0, silent);
        record(&mut Machines::ready(&script), 60, None)
    };
    let (one, both) = (play(&alone, &[]), play(&book, &[false, false]));
    let muted = play(&book, &[false, true]);
    for place in 0..Target::FLAT.len() {
        assert!(likeness_nearby(&one[place], &muted[place]) > 0.99);
        assert!(likeness(&one[place], &both[place]) < 0.95);
    }
}

/// A song that is too much for one machine is heard on the others.
#[test]
fn one_machine_may_lack_the_room() {
    let voice = "fm { algorithm: 7, operator {} operator {} operator {} operator {} }";
    let names: Vec<String> = (0..65).map(|n| format!("I{n}")).collect();
    let declare = |name| format!("instrument {name} {{ note: \"C4\", {voice} }}\n");
    let declared: String = names.iter().map(declare).collect();
    let text = format!("{declared} sound S {{ notes: \"{}\" }}", names.join(" "));
    let book = Book::read(
        &[Source {
            name: "a.snd".into(),
            text,
        }],
        &Recordings::default(),
    );
    let piece = &book.pieces("a.snd")[0];
    assert_eq!(piece.problems.everywhere(), None);
    let problem = piece.problems.on(Target::Snes).expect("too many");
    assert!(problem.contains("more than 64 recordings"), "{problem}");
    assert_eq!(piece.problems.on(Target::MegaDrive), None);
    let mut machines = Machines::ready(&book.script(piece, 0, &[]));
    let silent: Vec<_> = machines.problems().iter().map(|p| p.0).collect();
    assert_eq!(silent, [Target::Snes]);
    assert!(first_sound(&record(&mut machines, 20, None)[1]).is_some());
}

/// The frequency that `samples` repeat with, from how often they do.
fn frequency(samples: &[[f32; 2]], expected: f64) -> f64 {
    let rate = f64::from(rivet_machine::SAMPLE_RATE);
    let mean = samples.iter().map(|s| s[0]).sum::<f32>() / samples.len() as f32;
    let lags = (rate / expected * 0.9) as usize..(rate / expected * 1.1) as usize + 2;
    let alike = |lag: &usize| -> f32 {
        let pairs = samples.iter().zip(&samples[*lag..]).take(4000);
        pairs.map(|(a, b)| (a[0] - mean) * (b[0] - mean)).sum()
    };
    let best = lags.max_by(|a, b| alike(a).total_cmp(&alike(b)));
    rate / best.expect("a lag") as f64
}

#[test]
fn every_key_plays_its_note() {
    let script = Book::default().keyboard(&Voice::plain("organ"));
    let mut machines = Machines::ready(&script);
    assert_eq!(machines.problems(), []);
    record(&mut machines, 10, None);
    for key in [0, 23, 36, 45, 60, KEYS - 24] {
        let heard = record(&mut machines, 24, Some(key));
        let note = f64::from(LOWEST_KEY + key);
        let expected = 440.0 * ((note - 69.0) / 12.0).exp2();
        for (samples, target) in heard.iter().zip(Target::FLAT) {
            let found = frequency(&samples[samples.len() / 2..], expected);
            let off = (found / expected).log2() * 12.0;
            assert!(off.abs() < 0.6, "{target:?} key {key}: {off} semitones");
        }
        record(&mut machines, 20, None);
    }
}

#[test]
fn every_instrument_has_a_keyboard() {
    let book = Book::default();
    for instrument in builtin() {
        assert_eq!(instrument.problems.everywhere(), None);
        let script = book.keyboard(&Voice::plain(&instrument.name));
        let mut machines = Machines::ready(&script);
        assert_eq!(machines.problems(), [], "{}", instrument.name);
        for (samples, target) in record(&mut machines, 20, Some(36)).iter().zip(Target::FLAT) {
            let heard = first_sound(samples).is_some();
            assert!(heard, "{} on {target:?}", instrument.name);
        }
    }
}

/// What each machine plays in the first frames of a song with these tracks.
fn played(tracks: &[&str]) -> [Vec<[f32; 2]>; 3] {
    played_by(&format!("music M {{ speed: 30, {} }}", tracks.join(" ")))
}

/// What each machine plays in the first frames of the first song of `text`.
fn played_by(text: &str) -> [Vec<[f32; 2]>; 3] {
    let book = Book::read(
        &[Source {
            name: "a.snd".into(),
            text: text.into(),
        }],
        &Recordings::default(),
    );
    let mut machines = Machines::ready(&book.script(&book.pieces("a.snd")[0], 0, &[]));
    assert_eq!(machines.problems(), []);
    let mut heard = [const { Vec::new() }; 3];
    for _ in 0..25 {
        machines.step(None);
        for (target, sound) in Target::FLAT.into_iter().zip(&mut heard) {
            sound.extend_from_slice(machines.sound(target));
        }
    }
    heard
}

/// How fast a sound goes up and down beside how loud it is: more for noise that
/// is clocked faster.
fn brightness(sound: &[[f32; 2]]) -> f32 {
    let settled = &sound[sound.len() / 4..];
    let mean = settled.iter().map(|s| s[0]).sum::<f32>() / settled.len() as f32;
    let loud: f32 = settled.iter().map(|s| (s[0] - mean).powi(2)).sum();
    let steps = settled.windows(2).map(|w| (w[1][0] - w[0][0]).powi(2));
    steps.sum::<f32>() / loud
}

/// How much of a sound is not in another, 0 if they are the same.
fn difference(sound: &[[f32; 2]], other: &[[f32; 2]]) -> f32 {
    let mean = sound.iter().map(|s| s[0]).sum::<f32>() / sound.len() as f32;
    let loud: f32 = sound.iter().map(|s| (s[0] - mean).powi(2)).sum();
    let apart = sound.iter().zip(other).map(|(a, b)| (a[0] - b[0]).powi(2));
    apart.sum::<f32>() / loud
}

/// The limits that the editor marks are those of the machines, and the PC has
/// none of them.
#[test]
fn the_marked_limits_are_real() {
    const LOUD: &str = "track { instrument: noise, volume: 15, notes: \"C7\" }";
    const LOW: &str = "track { instrument: noise, volume: 12, notes: \"C3\" }";
    let place = |target| Target::FLAT.iter().position(|t| *t == target).unwrap();
    let [pc, megadrive, snes] = [Target::Pc, Target::MegaDrive, Target::Snes].map(place);
    let (one, two) = (played(&[LOUD]), played(&[LOUD, LOW]));
    // The one noise generator follows the loudest voice.
    let apart = |at: usize| difference(&one[at], &two[at]);
    // An interrupt begins the song, which may shift it by a part of a sample.
    assert!(apart(megadrive) < 0.05, "{}", apart(megadrive));
    assert!(apart(pc) > 0.5, "{}", apart(pc));
    // Two noises of different pitches sound as two of the same.
    let pitches = |a: &str, b: &str| {
        let track = |note: &str| format!("track {{ instrument: noise, notes: \"{note}\" }}");
        played(&[&track(a), &track(b)])
    };
    let mixed = pitches("C7", "C3");
    let same = [pitches("C7", "C7"), pitches("C3", "C3")];
    let among = |at: usize| {
        let mixed = brightness(&mixed[at]);
        let same = same.each_ref().map(|other| brightness(&other[at]));
        same.iter().any(|other| (mixed / other - 1.0).abs() < 0.03)
    };
    assert!(among(snes));
    assert!(!among(pc));
    // Above G#8 nothing gets higher.
    let tone = |note: &str| played(&[&format!("track {{ instrument: organ, notes: \"{note}\" }}")]);
    let (below, top, above) = (tone("G8"), tone("G#8"), tone("B8"));
    for at in [pc, snes] {
        assert_eq!(top[at], above[at]);
    }
    // The higher note takes the 68000 a few cycles more or less on its way to the
    // chip, which may be heard a sample later.
    let apart = |other: &[Vec<[f32; 2]>; 3]| {
        let (top, other) = (&top[megadrive], &other[megadrive]);
        let shifts = [(0, 0), (0, 1), (1, 0)];
        let apart = shifts.map(|(a, b)| difference(&top[a..], &other[b..]));
        apart.into_iter().fold(f32::INFINITY, f32::min)
    };
    assert!(apart(&above) < 0.05, "{}", apart(&above));
    assert!(apart(&below) > 0.5, "{}", apart(&below));
}
