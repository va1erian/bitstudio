//! The ride in the mine cart is won with a list of buttons, and also by somebody who is early
//! or late with all of them. Marn can do it alone.

use rivet_machine::{Button, Pad};
use rivet_project::Target;

use super::{is_dark, opens_with};

/// Logs in each frame for how many of them the cart has rolled, and a number below zero at
/// the end of the attempt.
const WATCH: &str = "
    let mut rolled = 0;
    system watch {
        if !ride.on { rolled = 0; return; }
        rolled += 1;
        log(rolled as i32);
    }";

/// The rail was left.
const CRASHED: i32 = -2;
const ARRIVED: i32 = -1;

/// For each part when to jump, from when until when to duck, and when to choose which rails.
struct Part {
    jumps: &'static [i32],
    ducks: &'static [(i32, i32)],
    rails: &'static [(i32, Button)],
}

const PARTS: [Part; 3] = [
    Part {
        jumps: &[
            183, 311, 720, 1006, 1160, 1309, 1386, 1646, 1770, 2004, 2231,
        ],
        ducks: &[
            (458, 496),
            (586, 624),
            (842, 880),
            (1508, 1545),
            (1840, 1878),
            (2122, 2160),
        ],
        rails: &[],
    },
    Part {
        jumps: &[337, 643, 930, 1198, 1592, 1971, 2055, 2235],
        ducks: &[(526, 574), (1276, 1325), (1696, 1730), (2137, 2185)],
        rails: &[(100, Button::Up), (1380, Button::Up)],
    },
    Part {
        jumps: &[146, 226, 626, 963, 1023, 1606, 1923, 2006, 2183, 2246],
        ducks: &[
            (316, 373),
            (696, 728),
            (1496, 1541),
            (1856, 1888),
            (2076, 2133),
        ],
        rails: &[
            (410, Button::Up),
            (790, Button::Down),
            // First she shouts the wrong ones.
            (1190, Button::Down),
            (1270, Button::Up),
        ],
    },
];

impl Part {
    /// What is held in a frame of the ride.
    fn pad(&self, frame: i32) -> Pad {
        let mut pad = Pad(0);
        let near = |from: &i32| (*from..from + 5).contains(&frame);
        pad.set(Button::A, self.jumps.iter().any(near));
        let ducks = self
            .ducks
            .iter()
            .any(|(from, to)| (*from..*to).contains(&frame));
        pad.set(Button::B, ducks);
        for (from, button) in self.rails {
            if near(from) {
                pad.set(*button, true);
            }
        }
        pad
    }
}

/// Rides one part, and says how it ended and after how many frames.
fn ride(number: usize, setup: &str, pad: impl Fn(i32) -> Pad) -> (i32, i32) {
    let opening = format!(
        "trade_seats(); show_shaft(); {setup}
        log(if ride_part({number}) {{ {ARRIVED} }} else {{ {CRASHED} }});"
    );
    let mut pc = opens_with(Target::Pc, &opening, WATCH);
    let mut rolled = 0;
    for _ in 0..4000 {
        pc.step_unseen([pad(rolled + 1), Pad(0)]).expect("it runs");
        for line in pc.take_log() {
            let told = line.parse().expect("a number");
            if told < 0 {
                return (told, rolled);
            }
            rolled = told;
        }
    }
    panic!("part {number} never ends");
}

/// How many frames the player may be early or late with everything.
const SPARE: i32 = 8;

#[test]
fn the_ride_is_won_with_time_to_spare() {
    for (number, part) in PARTS.iter().enumerate() {
        for late in [0, SPARE, -SPARE] {
            let (end, frames) = ride(number, "", |frame| part.pad(frame - late));
            assert_eq!(end, ARRIVED, "part {number}, {late} late: off at {frames}");
        }
    }
}

#[test]
fn whoever_does_nothing_leaves_the_rails() {
    for number in 0..PARTS.len() {
        assert_eq!(ride(number, "", |_| Pad(0)).0, CRASHED, "part {number}");
    }
}

/// Also while somebody presses every button.
#[test]
fn marn_steers_without_a_mistake() {
    let all = |frame| {
        let mut pad = Pad(0);
        for button in [Button::A, Button::B, Button::Up, Button::Down] {
            pad.set(button, frame % 9 < 3);
        }
        pad
    };
    for number in 0..PARTS.len() {
        let (end, frames) = ride(number, "ride.helped = true;", all);
        assert_eq!(end, ARRIVED, "part {number}: off at {frames}");
    }
}

/// The cart moves in every frame, so two pictures alike are a frame that came too late.
#[test]
fn the_consoles_keep_up_with_the_cart() {
    let opening = "trade_seats(); show_shaft(); ride.helped = true; ride_part(2);
        fade_out(); ride.on = false; wait(30000);";
    for target in [Target::MegaDrive, Target::Snes] {
        let mut machine = opens_with(target, opening, "");
        let mut before = Vec::new();
        let (mut seen, mut late) = (0, 0);
        for _ in 0..2600 {
            machine.step([Pad(0); 2]).expect("it runs");
            if !is_dark(machine.as_ref()) {
                seen += 1;
                late += i32::from(machine.picture() == before);
            }
            before = machine.picture().to_vec();
        }
        assert!(seen > 2300, "{}: only {seen} frames", target.title());
        assert_eq!(late, 0, "{} stumbles", target.title());
    }
}
