//! The colours of a gradient on a Mega Drive that has much else to do.

mod common;

use common::machine;
use rivet_machine::{Machine, Pad};
use rivet_project::{Target, Unsaved};
use rivet_sample::Wave;

/// A gradient, music, and `work` in every picture. How much comes before it changes, so
/// that it is everywhere in the lines.
const SOURCE: &str = r#"
    let SKY: gradient = gradient(0, color(0, 0, 255), 40, color(255, 255, 0),
                                 80, color(0, 0, 255), 223, color(255, 128, 0));
    let mut time: u16 = 0;
    let mut sum: i16 = 0;
    let mut whole: u16 = 0;
    on start { screen.gradient(SKY, 0); play_music(TUNE); }
    system work {
        time += 1;
        for i in 0..(time % 41) { sum += 3; }
        WORK
    }
"#;

/// A recording that goes on all the time beside a drum, for which the Z80 reads the ROM
/// more often than for anything else.
const RECORDINGS: &str = "
    instrument HELD { sample { file: \"held.wav\" } }
    instrument DRUM { note: \"C4\", sample { file: \"drum.wav\" } }
    music TUNE { speed: 2, track { instrument: HELD, volume: 12, notes: \"A4 C5 E5 -\" }
                 track { instrument: DRUM, volume: 12, notes: \"C4 C4 C4 C4\" } }";

/// Music for which the Z80 reads nothing.
const TONES: &str = "
    music TUNE { speed: 2, track { instrument: bass, volume: 12, notes: \"A2 - E2 -\" } }";

/// The divisions that take a 68000 the longest: those with a small quotient.
const DIVISIONS: [&str; 2] = [
    "for i in 0..150 { sum += (0 - time as i16 - i) / 30011; }",
    "for i in 0..150 as u16 { whole += (time + i) / 60001; }",
];

/// Whether each line has one colour from edge to edge.
fn plain(machine: &dyn Machine) -> bool {
    let width = machine.size().0 as usize;
    let mut rows = machine.picture().chunks(width * 4);
    rows.all(|row| row.chunks(4).all(|pixel| pixel == &row[..4]))
}

/// A second of a tone, which goes on if it has a note of its own.
fn tone(root: Option<u16>) -> Vec<u8> {
    let wave = Wave {
        rate: 22_000,
        samples: (0..22_000).map(|i| (i % 50 * 400) as i16).collect(),
        root,
        repeat: root.map(|_| 11_000),
    };
    wave.to_bytes()
}

/// How many of 1080 pictures have a line that begins in the colour of another.
fn dots(work: &str, sounds: &str) -> usize {
    let mut files = Unsaved::new();
    files.insert("held.wav".into(), tone(Some(69 * 16)));
    files.insert("drum.wav".into(), tone(None));
    files.insert("src/sound.snd".into(), sounds.into());
    let mut machine = machine(&SOURCE.replace("WORK", work), &files, Target::MegaDrive);
    let mut dots = 0;
    for frame in 0..1140 {
        machine.step([Pad(0); 2]).expect("it runs");
        if frame >= 60 && !plain(machine.as_ref()) {
            dots += 1;
        }
    }
    dots
}

#[test]
fn divisions_leave_the_lines_alone() {
    for work in DIVISIONS {
        assert_eq!(dots(work, TONES), 0, "{work}");
    }
}

#[test]
fn divisions_beside_recordings_leave_the_lines_alone() {
    for work in DIVISIONS {
        // Recordings alone make one or two (docs/language.md, "What it costs").
        let dots = dots(work, RECORDINGS);
        assert!(dots <= 4, "{dots} of 1080 pictures have dots: {work}");
    }
}
