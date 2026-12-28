//! How a drift feels: the tail breaks out first, and the car follows late.

use super::*;
use crate::laps::leave_the_others_out;

/// What a spy logs while the car drives alone with these buttons.
fn alone(name: &str, buttons: &str, spy: &str) -> Vec<i32> {
    let copy = with_spy(name, spy);
    leave_the_others_out(&copy);
    let mut machine = until_the_race(start(&copy, Target::Pc), Pad(Button::Start as u16));
    let script = Script::parse(buttons).expect("a script");
    let mut told = Vec::new();
    for frame in 0..320 {
        step(&mut *machine, script.pads(frame)[0]);
        told.extend(logged(&mut *machine));
    }
    told
}

/// Tells the way the car goes and where it points beside that, in degrees, every fourth
/// frame. The start looks to the east. `also` is done in each frame.
fn slide(name: &str, buttons: &str, also: &str) -> Vec<(i32, i32)> {
    let spy = format!(
        "system spy if mode == Mode::Race {{
            {also}
            if frames >= 68 && frames & 3 == 0 {{
                log(player.heading as i16 as i32 * 45 >> 13);
                log(nose[0] as i16 as i32 * 45 >> 13);
            }}
        }}"
    );
    alone(name, buttons, &spy)
        .as_chunks::<2>()
        .0
        .iter()
        .map(|two| (two[0], two[1]))
        .collect()
}

#[test]
fn the_tail_breaks_out_before_the_car_turns_and_holds_again_after() {
    let told = slide(
        "rally-slide",
        "177 1 b\n245 1 a+b+right\n251 1 a+b\n285 1 b",
        "",
    );
    // It is sideways while it still goes nearly straight on.
    assert!(
        told[..5]
            .iter()
            .any(|(goes, nose)| *goes < 20 && *nose > 50),
        "{told:?}"
    );
    // Then it comes round, and the tail stays out for as long as A is held.
    assert!(told[9].0 > 40 && told[9].1 > 35, "{told:?}");
    // Let go, it still turns a bit, and then goes where it points.
    let (goes, nose) = *told.last().expect("the end");
    assert!(goes > told[10].0 + 5 && nose == 0, "{told:?}");
}

#[test]
fn a_drift_right_after_sliding_around_goes_where_it_is_steered() {
    // Backwards, as a puddle may leave a car, when A is pressed.
    let backwards = "if frames == 66 { nose[0] = 0x9000; }";
    let told = slide("rally-slid", "177 1 b\n243 1 a+b+right", backwards);
    // Later it has gone around in a circle.
    let told = &told[..12];
    assert!(told.iter().all(|(goes, _)| *goes > -5), "{told:?}");
    assert!(told.iter().any(|(goes, _)| *goes > 60), "{told:?}");
}

/// Throws the car up in frame 86 of the race, in which it steers.
const THROWN: &str = "system throw if mode == Mode::Race && frames == 86 {
    for (car: mut Car) {
        if car.number == 0 {
            car.aloft = true;
            take_off(0);
        }
    }
}";

#[test]
fn a_whole_turn_right_out_of_a_drift_lands_straight() {
    let spy = THROWN.to_string()
        + "system spy if mode == Mode::Race && frames == 134 { log(spurt[0] as i32); }";
    // With and against the way that the tail hangs out.
    for way in ["left", "right"] {
        let buttons = format!("177 1 b\n245 1 a+b+right\n251 1 a+b\n266 1 b+{way}\n290 1 b");
        let told = alone(&format!("rally-out-{way}"), &buttons, &spy);
        assert!(told[0] > 0, "{way}");
    }
}

#[test]
fn a_drift_that_begins_with_the_landing_is_not_pulled_by_the_last_one() {
    // How far the car has turned to the right a step after it came down, held to the left.
    let spy = THROWN.to_string()
        + "let mut before: u16 = 0;
    let mut down: u8 = 0;
    system spy if mode == Mode::Race && frames > 90 && down < 4 {
        if air[0] > 0 { before = player.heading; return; }
        down += 1;
        if down == 4 { log(drift.side as i32); log((player.heading - before) as i16 as i32); }
    }";
    let buttons = "177 1 b\n245 1 a+b+right\n251 1 a+b\n262 1 a+b+left";
    let told = alone("rally-pulled", buttons, &spy);
    assert!(told[0] == -1 && told[1] <= 0, "{told:?}");
}
