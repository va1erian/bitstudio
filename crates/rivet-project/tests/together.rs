//! One program beyond every size that used to be the most, all at once: texts, maps,
//! their blocks, paintings, stages and songs. It is shown and heard on every machine.
//!
//! Each kind has tests of its own; this one is for what they share, such as the list
//! of tables and the banks of a ROM.

mod common;
#[path = "common/large.rs"]
mod large;

use std::fmt::Write as _;

use common::{machine, project};
use large::{COLOURS, FULL, PAINTED, SIDE, block, bright, colour, map, paintings, parts};
use rivet_machine::{Button, Pad, SAMPLE_RATE, encode_png};
use rivet_project::{MANIFEST, Target, Unsaved};

/// What the design of a five-hour Emberfall needs, from issues 41 to 46, or more.
const PAINTINGS: usize = 45;
const SONGS: usize = 20;
/// Different blocks in the maps, besides the empty one.
const BLOCKS: usize = 9000;
/// Texts of [`FILLER`] letters that only take room.
const FILLERS: usize = 420;
const FILLER: usize = 200;

/// The steps of each of the four tracks of a song.
const STEPS: usize = 256;

/// What each scene shows: a stage with its painting, a text, and plays: a song.
/// They are the first, one in the middle and the last of the large program.
const SCENES: [(usize, &str, usize); 3] = [
    (0, "First: gypsy quilt.", 0),
    (22, "Middle: a jovial fox?", 10),
    (PAINTINGS - 1, "Last: 42 { dwarves }", SONGS - 1),
];

/// The tiles of the painting that a scene shows, side by side.
const TILES: [usize; 6] = [0, 1, 41, 555, PAINTED - 2, PAINTED - 1];

/// The colour of the marker of a stage, a tile that no other stage has. All of 64 differ
/// by more than a Mega Drive rounds.
fn marker(stage: usize) -> [u8; 3] {
    [0, 2, 4].map(|shift| (stage >> shift & 3) as u8 * 85)
}

/// Declares the markers and the stages, each of a painting and its marker.
fn declare_stages(numbers: &[usize], files: &mut Unsaved) -> String {
    let mut source = String::new();
    for &number in numbers {
        let [red, green, blue] = marker(number);
        let pixels = [red, green, blue, 255].repeat(64);
        let png = encode_png(8, 8, &pixels).expect("a picture");
        files.insert(format!("k{number}.png"), png);
        let _ = writeln!(
            source,
            "let K{number} = tiles(\"k{number}.png\");
            let S{number} = stage(P{number}, K{number});"
        );
    }
    source
}

/// The maps: their sides in blocks, and the first of their blocks counted through all.
const MAPS: [(usize, usize, usize); 4] = [
    (SIDE / 2, SIDE / 2, 0),
    (SIDE / 2, SIDE / 2, FULL),
    (SIDE / 2, SIDE / 2, FULL * 2),
    (16, 8, FULL * 3),
];

/// The lowest note that is played, C3, and how many semitones from it on are.
const LOWEST: usize = 48;
const RANGE: usize = 24;

/// The four notes of a song, in semitones above [`LOWEST`]. All it plays is these.
fn chord(song: usize) -> [usize; 4] {
    [0, 1, 2, 3].map(|track| (song * 5 + track * 7) % RANGE)
}

/// A song whose tracks strike their note again and again. The instrument is a sine, so
/// that each note is one frequency.
fn song(number: usize) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let mut text = format!("music SONG{number} {{ speed: 8,\n");
    for semitone in chord(number) {
        let midi = LOWEST + semitone;
        let name = format!("{}{}", NAMES[midi % 12], midi / 12 - 1);
        let bar = format!("{name} - - - - - - - ");
        let notes = bar.repeat(STEPS / 8);
        let _ = writeln!(
            text,
            "track {{ instrument: SINE, volume: 10, notes: \"{notes}\" }}"
        );
    }
    text + "}\n"
}

const SINE: &str = "instrument SINE { fm { algorithm: 7,
    operator { level: 8 } operator { level: 127 } operator { level: 127 } operator { level: 127 }
} }\n";

/// Declares texts that are never shown. The short ones at the end fill the hole at the
/// end of a table into which no long one goes, so that what follows is in the next.
fn fillers(name: &str, from: usize, count: usize) -> String {
    let long = (from..from + count).map(|n| format!("{n:05} {}", "quo vadis ".repeat(20)));
    let long = long.map(|text| text[..FILLER].to_string());
    let short = (0..40).map(|n| format!("{name}{n:03}"));
    let texts: Vec<String> = long
        .chain(short)
        .map(|text| format!("\"{text}\""))
        .collect();
    let (length, texts) = (texts.len(), texts.join(", "));
    format!("let {name}: [text; {length}] = [{texts}];\n")
}

/// Code that counts in `bad` which cells of the maps are not what they should be.
fn map_checks(files: &mut Unsaved) -> (String, String) {
    let (mut declarations, mut checks) = (String::new(), String::new());
    for (number, (width, height, first)) in MAPS.into_iter().enumerate() {
        let data = map(width, height, first, |n| n % BLOCKS);
        files.insert(format!("m{number}.map"), data);
        let _ = writeln!(declarations, "let M{number} = map(\"m{number}.map\");");
        for local in [0, width * height / 2 + 5, width * height - 1] {
            let cells = block((first + local) % BLOCKS);
            for (corner, value) in cells.into_iter().enumerate() {
                let x = local % width * 2 + corner % 2;
                let y = local / width * 2 + corner / 2;
                let _ = writeln!(
                    checks,
                    "if M{number}.at({x}, {y}) != {value} {{ bad += 1; }}"
                );
            }
        }
    }
    (declarations, checks)
}

/// A program that shows [`SCENES`], the next one whenever Start is pressed. The backdrop
/// is yellow if the maps are right. If not `large`, it has nothing but what it shows and
/// no maps, and so stays within one table for everything.
fn program(large: bool) -> (String, Unsaved) {
    let manifest = "title = \"Test\"\n[font]\nletters = 200";
    let mut files = Unsaved::from([(MANIFEST.into(), manifest.into())]);
    let mut source = paintings(PAINTINGS, &mut files);
    let (mut maps, mut checks) = (String::new(), String::new());
    let mut stages: Vec<usize> = SCENES.iter().map(|scene| scene.0).collect();
    let mut songs: Vec<usize> = SCENES.iter().map(|scene| scene.2).collect();
    let mut between = [String::new(), String::new()];
    if large {
        (maps, checks) = map_checks(&mut files);
        stages = (0..PAINTINGS).collect();
        songs = (0..SONGS).collect();
        between = [
            fillers("A", 0, FILLERS / 2),
            fillers("B", FILLERS / 2, FILLERS / 2),
        ];
    } else {
        let shown = |line: &&str| {
            stages
                .iter()
                .any(|n| line.starts_with(&format!("let P{n} ")))
        };
        source = source.lines().filter(shown).collect::<Vec<_>>().join("\n");
    }
    let sounds: String = songs.into_iter().map(song).collect();
    files.insert("src/sound.snd".into(), (SINE.to_string() + &sounds).into());
    source += &maps;
    source += &declare_stages(&stages, &mut files);
    let [(_, first, _), (_, middle, _), (_, last, _)] = SCENES;
    let [before, after] = between;
    let _ = writeln!(
        source,
        "let T0 = \"{first}\";\n{before}let T1 = \"{middle}\";\n{after}let T2 = \"{last}\";"
    );
    let mut turns = String::new();
    for (number, (stage, _, song)) in SCENES.into_iter().enumerate() {
        let _ = writeln!(turns, "if scene == {number} {{ screen.stage(S{stage});");
        for (column, tile) in TILES.into_iter().enumerate() {
            let _ = writeln!(turns, "front.put({column}, 1, P{stage}.at({tile}));");
        }
        let column = TILES.len();
        let _ = writeln!(turns, "front.put({column}, 1, K{stage}.at(0));");
        let _ = writeln!(turns, "say(T{number}); play_music(SONG{song}); }}");
    }
    source += &format!(
        "let mut bad: i16 = 0;
        let mut scene: u16 = 0;
        fn check() {{ {checks} }}
        fn say(words: text) {{ front.text(1, 4, words); front.write(8, 6, words); }}
        fn show() {{
            front.clear();
            {turns}
            check();
            screen.backdrop(if bad == 0 {{ color(255, 255, 0) }} else {{ color(255, 0, 255) }});
        }}
        on start {{ show(); }}
        system next {{ if pad.pressed.start {{ scene += 1; show(); }} }}"
    );
    (source, files)
}

/// What a scene looks like, and a second of what it sounds like.
struct Seen {
    picture: Vec<u8>,
    width: u32,
    sound: Vec<f32>,
}

impl Seen {
    /// Whether the tile after the [`TILES`] is the marker of `stage`.
    fn is_marked(&self, stage: usize) -> bool {
        let at = (12 * self.width as usize + TILES.len() * 8 + 4) * 4;
        let seen = &self.picture[at..at + 3];
        let near = |(a, b): (&u8, u8)| a.abs_diff(b) <= 32;
        seen.iter().zip(marker(stage)).all(near)
    }
}

/// Runs the program through its scenes.
fn play(large: bool, target: Target) -> [Seen; 3] {
    let (source, files) = program(large);
    let mut machine = machine(&source, &files, target);
    let mut run = |frames: usize, pad: Pad| {
        let mut audio = Vec::new();
        for _ in 0..frames {
            machine.step([pad, Pad(0)]).expect("it runs");
            machine.take_audio(&mut audio);
        }
        let mono = audio.iter().map(|sides| (sides[0] + sides[1]) / 2.0);
        Seen {
            picture: machine.picture().to_vec(),
            width: machine.size().0,
            sound: mono.collect(),
        }
    };
    [0, 1, 2].map(|scene| {
        if scene > 0 {
            run(4, Pad(Button::Start as u32));
            run(150, Pad(0));
        } else {
            // The Super Nintendo first sends the songs to its sound processor.
            run(240, Pad(0));
        }
        run(60, Pad(0))
    })
}

/// How much of the sound has the frequency `hertz`, as an amplitude.
fn part(samples: &[f32], hertz: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    let length = samples.len() as f64;
    for (i, sample) in samples.iter().enumerate() {
        let at = std::f64::consts::TAU * i as f64;
        // A Hann window keeps the notes out of each other.
        let value = f64::from(*sample) * (1.0 - (at / length).cos());
        let phase = at * hertz / f64::from(SAMPLE_RATE);
        re += value * phase.cos();
        im += value * phase.sin();
    }
    re.hypot(im) * 2.0 / length
}

/// The four loudest semitones of the range, and whether each stands out from the rest.
fn heard(samples: &[f32]) -> ([usize; 4], bool) {
    let hertz = |note: usize| 440.0 * 2f64.powf((note as f64 - 69.0) / 12.0);
    let loud = |semitone: usize| part(samples, hertz(LOWEST + semitone));
    let mut notes: Vec<(f64, usize)> = (0..RANGE).map(|n| (loud(n), n)).collect();
    notes.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut four = [0, 1, 2, 3].map(|i| notes[i].1);
    four.sort_unstable();
    (four, notes[3].0 > 0.005 && notes[3].0 > 4.0 * notes[4].0)
}

/// How much of each kind the program has, on the PC.
#[test]
fn the_program_is_beyond_every_old_limit() {
    let (source, mut files) = program(true);
    files.insert("src/main.rv".into(), source.into());
    let program = project(&files).check(Target::Pc, &files);
    let program = program.expect("it compiles");
    let held = |names: &str| -> usize {
        let of_kind = program.tables.iter().filter(|t| t.name.starts_with(names));
        of_kind.map(|table| table.data.len()).sum()
    };
    let cells = held("__CELLS") + held("__MORE_CELLS");
    for (what, has, old) in [
        (
            "bytes of texts",
            held("__TEXT") + held("__FAR_TEXT"),
            32 << 10,
        ),
        ("blocks in maps", held("__PLACES"), 16_384),
        ("cells of different blocks", held("__BLOCKS"), 4 * 4096),
        ("tiles of paintings", cells, 32_768),
        ("stages", program.assets.stages.len(), 32),
        ("steps of songs", held("__STEPS"), 16_384),
    ] {
        assert!(has > old, "{has} {what}, and {old} were possible before");
    }
}

fn plays_all_scenes(target: Target) {
    let large = play(true, target);
    let small = play(false, target);
    for (scene, (number, _, song)) in SCENES.into_iter().enumerate() {
        let what = format!("{}, scene {scene}", target.title());
        let seen = &large[scene];
        let backdrop = bright(&seen.picture, seen.width, (200, 100));
        assert_eq!(backdrop, [true, true, false], "{what}: a map");
        for (column, tile) in TILES.into_iter().enumerate() {
            let shown = bright(&seen.picture, seen.width, (column * 8 + 4, 12));
            let wanted = parts(COLOURS[colour(number, tile)]);
            assert_eq!(shown, wanted, "{what}: tile {tile}");
        }
        assert!(seen.is_marked(number), "{what}: not stage {number}");
        // The texts, which the small program has in its first table.
        let same = seen.picture == small[scene].picture;
        assert!(same, "{what}: the pictures differ");
        let mut wanted = chord(song);
        wanted.sort_unstable();
        assert_eq!(heard(&seen.sound), (wanted, true), "{what}: song {song}");
    }
}

#[test]
fn it_plays_on_the_pc() {
    plays_all_scenes(Target::Pc);
}

#[test]
fn it_plays_on_the_mega_drive() {
    plays_all_scenes(Target::MegaDrive);
}

#[test]
fn it_plays_on_the_super_nintendo() {
    plays_all_scenes(Target::Snes);
}
