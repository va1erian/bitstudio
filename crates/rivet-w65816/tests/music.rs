//! Music keeps its tempo whatever the program does: the sound processor plays it
//! by its own clock.

#[path = "common/console.rs"]
mod console;

#[path = "common/rivet.rs"]
mod rivet;

use rivet_machine::{Machine, Pad};
use rivet_mir::Target;

/// Samples per second that the machine gives.
const RATE: f64 = 48_000.0;
/// What the loudness of a stretch of sound is measured over, in samples: 5 ms.
const HOP: usize = 240;

/// The left channel of the next `frames` frames.
fn listen(snes: &mut console::Console, frames: u32) -> Vec<f32> {
    let mut audio = Vec::new();
    for _ in 0..frames {
        // It keeps only the last second.
        snes.0.step([Pad::default(); 2]).expect("the console runs");
        snes.0.take_audio(&mut audio);
    }
    audio.iter().map(|sample| sample[0]).collect()
}

/// When notes begin after silence, in seconds.
fn onsets(samples: &[f32]) -> Vec<f64> {
    let loud: Vec<bool> = samples
        .chunks(HOP)
        .map(|hop| hop.iter().any(|sample| sample.abs() > 0.02))
        .collect();
    (8..loud.len())
        .filter(|&at| loud[at] && !loud[at - 8..at].contains(&true))
        .map(|at| (at * HOP) as f64 / RATE)
        .collect()
}

#[test]
fn music_keeps_its_tempo_in_frames_of_any_length() {
    // A note every 24 frames, while each turn of the main loop counts for long.
    for work in [0, 1, 3, 8, 20] {
        let sounds =
            "music TUNE { speed: 12, track { instrument: lead, volume: 12, notes: \"A4 .\" } }";
        let source = format!(
            "let mut sum: u16 = 0;
             on start {{ play_music(TUNE); }}
             system work {{
                 for i in 0..{work} as u16 {{ for j in 0..1500 as u16 {{ sum += i ^ j; }} }}
                 front.number(0, 0, sum as i32, 5);
             }}"
        );
        let mut snes = console::boot(&rivet::with_sounds(sounds, &source, Target::Snes));
        let heard = onsets(&listen(&mut snes, 480));
        let gaps: Vec<f64> = heard.windows(2).map(|two| two[1] - two[0]).collect();
        println!("work {work}: {gaps:.3?}");
        assert!(gaps.len() >= 17, "work {work}: only {} notes", gaps.len());
        let wrong = gaps.iter().find(|gap| (*gap - 24.0 / 60.1).abs() > 0.011);
        assert!(
            wrong.is_none(),
            "work {work}: {wrong:?} s between two notes"
        );
    }
}

#[test]
fn no_command_is_lost() {
    // Over a thousand, so that their one-byte count starts anew a few times, and
    // several in a row, which the driver has to take one after the other.
    let sounds = "sound NOTHING { notes: \".\" }
        sound BEEP { instrument: lead, volume: 12, speed: 6, notes: \"A5\" }
        music REST { track { instrument: lead, notes: \".\" } }";
    let source = "system go {
            let turn = screen.ticks % 24;
            if turn == 0 {
                play(NOTHING); play(NOTHING); play(NOTHING); play(BEEP); play_music(REST);
            }
            if turn > 12 { for i in 0..5 { play(NOTHING); } }
        }";
    let mut snes = console::boot(&rivet::with_sounds(sounds, source, Target::Snes));
    let heard = onsets(&listen(&mut snes, 720));
    let gaps: Vec<f64> = heard.windows(2).map(|two| two[1] - two[0]).collect();
    println!("{gaps:.3?}");
    assert!(gaps.len() >= 26, "only {} beeps", gaps.len() + 1);
    // One may wait for the next tick of the driver.
    let wrong = gaps.iter().find(|gap| (*gap - 24.0 / 60.1).abs() > 0.03);
    assert!(wrong.is_none(), "{wrong:?} s between two beeps");
}
