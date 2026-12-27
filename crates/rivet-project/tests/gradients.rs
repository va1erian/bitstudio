//! The colours of a gradient on a Mega Drive that has much else to do.

mod common;

use common::machine;
use rivet_machine::{Machine, Pad};
use rivet_project::{Target, Unsaved};
use rivet_sample::Wave;

/// Divisions that take a 68000 the longest: a small negative quotient. How much comes
/// before them changes, so that they are everywhere in the lines.
const SOURCE: &str = r#"
    let SKY: gradient = gradient(0, color(0, 0, 255), 40, color(255, 255, 0),
                                 80, color(0, 0, 255), 223, color(255, 128, 0));
    let mut time: u16 = 0;
    let mut sum: i16 = 0;
    on start { screen.gradient(SKY, 0); play_music(TUNE); }
    system work {
        time += 1;
        for i in 0..(time % 41) { sum += 3; }
        for i in 0..150 { sum += (0 - time as i16 - i) / 30011; }
    }
"#;

/// A recording that goes on all the time, for which the Z80 reads the ROM.
const SOUNDS: &str = "
    instrument HELD { sample { file: \"held.wav\" } }
    music TUNE { speed: 2, track { instrument: HELD, volume: 12, notes: \"A4 C5 E5 -\" }
                 track { instrument: bass, volume: 12, notes: \"A2 - E2 -\" } }";

/// Whether each line has one colour from edge to edge.
fn plain(machine: &dyn Machine) -> bool {
    let width = machine.size().0 as usize;
    let mut rows = machine.picture().chunks(width * 4);
    rows.all(|row| row.chunks(4).all(|pixel| pixel == &row[..4]))
}

#[test]
fn divisions_beside_a_recording_leave_the_lines_alone() {
    let wave = Wave {
        rate: 22_000,
        samples: (0..22_000).map(|i| (i % 50 * 400) as i16).collect(),
        root: Some(69 * 16),
        repeat: Some(11_000),
    };
    let mut files = Unsaved::new();
    files.insert("held.wav".into(), wave.to_bytes());
    files.insert("src/sound.snd".into(), SOUNDS.into());
    let mut machine = machine(SOURCE, &files, Target::MegaDrive);
    let mut dots = 0;
    for frame in 0..1140 {
        machine.step([Pad(0); 2]).expect("it runs");
        if frame >= 60 && !plain(machine.as_ref()) {
            dots += 1;
        }
    }
    // A recording alone makes one or two of them (docs/language.md, "What it costs").
    assert!(dots <= 4, "{dots} of 1080 pictures have dots");
}
