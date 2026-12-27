//! A button that goes down is pressed in one turn of the program, and one only,
//! however long the turns are.

mod common;

use common::machine;
use rivet_machine::{Button, Pad};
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

/// The pixels after all of it of a program that runs `body` in each turn and then
/// writes what it counted.
fn counted(body: &str, target: Target) -> Vec<u8> {
    let source = format!(
        "let mut one: u16 = 0;
        let mut two: u16 = 0;
        let mut waste: u16 = 0;
        system work {{
            {body}
            back.number(2, 2, one as i32, 3);
            back.number(2, 4, two as i32, 3);
        }}"
    );
    let mut machine = machine(&source, &Unsaved::new(), target);
    for frame in 0..STARTING + APART * (DOWN.len() as u32 + 1) {
        machine.step(pads(frame)).expect("it runs");
    }
    machine.picture().to_vec()
}

fn sees_every_press(work: &str) {
    let [one, two] = PRESSES;
    let body = format!(
        "if pad.pressed.a {{ one += 1; }}
        if pad2.pressed.b {{ two += 1; }}
        {work}"
    );
    let expected = format!("one = {one}; two = {two};");
    for target in Target::FLAT {
        assert!(
            counted(&body, target) == counted(&expected, target),
            "{}: a press was lost or counted twice",
            target.title()
        );
    }
}

#[test]
fn in_short_turns() {
    sees_every_press("");
}

/// Each turn of this takes several frames of a console.
#[test]
fn in_long_turns() {
    sees_every_press("for i in 0..9000 as u16 { waste += i ^ one; }");
}
