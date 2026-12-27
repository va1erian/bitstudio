//! A button that goes down is pressed in one turn of the program, and one only,
//! however long the turns are.

mod common;

use common::machine;
use rivet_machine::{Button, Pad, encode_png};
use rivet_project::{Target, Unsaved};

/// The frames from one thing that the pads do to the next: more than a long turn.
const APART: u32 = 40;
/// What they do: how long a button is down on the first pad and on the second.
/// Each begins at another point of a turn.
const DOWN: [(u32, u32); 6] = [(1, 0), (0, 1), (2, 3), (25, 0), (0, 25), (1, 1)];
/// The presses that are, on each pad.
const PRESSES: [u16; 2] = [4, 4];
/// Frames until the program has begun, on every machine.
const STARTING: u32 = 30;

/// The buttons held in `frame`: A on the first pad, B on the second.
fn pads(frame: u32) -> [Pad; 2] {
    let Some(since) = frame.checked_sub(STARTING) else {
        return [Pad(0); 2];
    };
    let nth = (since / APART) as usize;
    let into = (since % APART).checked_sub(nth as u32);
    let down = DOWN.get(nth).copied().unwrap_or((0, 0));
    let held = |frames: u32, button: Button| {
        let now = into.is_some_and(|into| into < frames);
        Pad(if now { button as u16 } else { 0 })
    };
    [held(down.0, Button::A), held(down.1, Button::B)]
}

/// The rows that the counts are written in.
const COUNTS: usize = 48;

/// Those rows after all of it, of a program that has `declares` and `files`, runs
/// `body` in each turn and then writes what it counted.
fn counted(declares: &str, body: &str, files: &Unsaved, target: Target) -> Vec<u8> {
    let source = format!(
        "{declares}
        let mut one: u16 = 0;
        let mut two: u16 = 0;
        let mut waste: u16 = 0;
        system work {{
            {body}
            back.number(2, 2, one as i32, 3);
            back.number(2, 4, two as i32, 3);
        }}"
    );
    let mut machine = machine(&source, files, target);
    for frame in 0..STARTING + APART * (DOWN.len() as u32 + 1) {
        machine.step(pads(frame)).expect("it runs");
    }
    let row = machine.size().0 as usize * 4;
    machine.picture()[..row * COUNTS].to_vec()
}

fn sees_every_press(declares: &str, work: &str, files: &Unsaved, targets: &[Target]) {
    let [one, two] = PRESSES;
    let presses = format!(
        "if pad.pressed.a {{ one += 1; }}
        if pad2.pressed.b {{ two += 1; }}
        {work}"
    );
    let literal = format!("one = {one}; two = {two}; {work}");
    for &target in targets {
        assert!(
            counted(declares, &presses, files, target)
                == counted(declares, &literal, files, target),
            "{}: a press was lost or counted twice",
            target.title()
        );
    }
}

#[test]
fn in_short_turns() {
    sees_every_press("", "", &Unsaved::new(), &Target::FLAT);
}

/// Each turn of this takes several frames of a console.
#[test]
fn in_long_turns() {
    let work = "for i in 0..9000 as u16 { waste += i ^ one; }";
    sees_every_press("", work, &Unsaved::new(), &Target::FLAT);
}

/// 96 frames of 32x32 dots, 32 in a row, no two alike.
fn sheet() -> Vec<u8> {
    let rgba = (0..1024 * 96u32).flat_map(|at| {
        // Mixes the frame and the place in it (Knuth's multiplier).
        let (x, y) = (at % 1024, at / 1024);
        let place = (y / 32 * 32 + x / 32) * 4096 + (y % 32) * 64 + x % 32;
        let on = place.wrapping_mul(2_654_435_769) & 0x0040_0000 != 0;
        if on { [255; 4] } else { [0, 0, 0, 255] }
    });
    encode_png(1024, 96, &rgba.collect::<Vec<u8>>()).expect("a picture")
}

/// Turns whose new frames take a console several blanks to send, in which the program
/// waits and does not look at the pads itself.
#[test]
fn through_the_blanks_of_streamed_frames() {
    let declares = "let BIG = image(\"big.png\", 32, 32, 30); let mut time: u16 = 0;";
    let draws = "time += 1;
        for i in 0..24 as u16 {
            let frame = ((time & 3) * 24 + i) as u8;
            screen.draw(BIG, frame, (i % 8) as i16 * 32, 80 + (i / 8) as i16 * 33, 0);
        }";
    let files = [("big.png".into(), sheet())].into_iter().collect();
    let consoles = [Target::MegaDrive, Target::Snes];
    sees_every_press(declares, draws, &files, &consoles);
}
