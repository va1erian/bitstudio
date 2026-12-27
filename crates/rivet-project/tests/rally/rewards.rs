//! What earns a player a spurt besides drifts: the start, a turn in the air, a slipstream.

use super::*;

/// Runs a race of a player with this spy and these buttons, from its first picture on.
fn told(name: &str, spy: &str, buttons: &str, frames: u32) -> Vec<i32> {
    let machine = start(&with_spy(name, spy), Target::Pc);
    let mut machine = until_the_race(machine, Pad(Button::Start as u16));
    let script = Script::parse(buttons).expect("a script");
    let mut told = Vec::new();
    for frame in 0..frames {
        step(&mut *machine, script.pads(frame)[0]);
        told.extend(logged(&mut *machine));
    }
    told
}

/// How far the player gets in the first second, with B held from this picture on.
fn after_a_start(pressed: u32) -> i32 {
    let spy = "system spy if mode == Mode::Race && frames == 60 { log(place_x[0] as i32); }";
    let buttons = format!("{pressed} 1 b");
    told(&format!("rally-start-{pressed}"), spy, &buttons, 300)[0]
}

#[test]
fn whoever_presses_while_the_1_is_shown_gets_away_best() {
    // The 3 is shown from picture 41 on, the 2 from 86, the 1 from 131, and at 176 it goes.
    let (early, right, late) = (after_a_start(60), after_a_start(150), after_a_start(180));
    assert!(early < late && late < right, "{early}, {late}, {right}");
}

/// Throws the player up at top speed, and tells the spurt and the speed after the landing.
const THROWN: &str = "system spy if mode == Mode::Race {
    for (car: mut Car) {
        if car.number == 0 && frames == 60 {
            car.aloft = true;
            take_off(0);
        }
        if car.number == 0 && frames == 108 {
            log(spurt[0] as i32);
            log((car.speed * 100.0) as i32);
        }
    }
}";

/// Holds a direction for so many frames in the air.
fn after_a_jump(turned: u32) -> (bool, i32) {
    let end = 245 + turned;
    let buttons = format!("177 1 b\n245 1 b+right\n{end} 1 b");
    let told = told(&format!("rally-jump-{turned}"), THROWN, &buttons, 300);
    (told[0] > 0, told[1])
}

#[test]
fn a_whole_turn_in_the_air_is_worth_a_spurt_and_half_a_one_costs_speed() {
    let [straight, whole, half] = [0, 24, 12].map(after_a_jump);
    assert!(!straight.0 && straight.1 >= 250, "{straight:?}");
    for whole in [whole, after_a_jump(22), after_a_jump(26)] {
        assert!(whole.0 && whole.1 > straight.1, "{whole:?}");
    }
    assert!(!half.0 && half.1 < 220, "{half:?}");
}

/// Keeps the player this close behind the car ahead for a second, and then beside its lane.
/// Tells whether there was a spurt before and after that.
fn after_following(far: i32) -> Vec<i32> {
    let spy = format!(
        "system spy if mode == Mode::Race && frames > 60 {{
            let ahead = order[(place_of[0].max(1)) - 1];
            for (car: mut Car) {{
                if car.number == 0 {{
                    car.x = (place_x[ahead] - {far}) as fix;
                    car.y = (place_y[ahead] + if frames < 130 {{ 0 }} else {{ 16 }}) as fix;
                    place_x[0] = car.x as i16;
                    place_y[0] = car.y as i16;
                }}
            }}
            if frames == 128 || frames == 164 {{ log(spurt[0] as i32); }}
        }}"
    );
    told(&format!("rally-behind-{far}"), &spy, "177 1 b", 400)
}

#[test]
fn whoever_pulls_out_of_a_slipstream_gets_a_spurt() {
    let close = after_following(24);
    assert!(close[0] == 0 && close[1] > 0, "{close:?}");
    assert_eq!(after_following(60), [0, 0]);
}

#[test]
fn a_spring_out_of_a_drift_does_not_land_crooked() {
    // The direction and A stay pressed, as they are by somebody who drifts.
    let spy = "let mut shaken: bool = false;
    system spy if mode == Mode::Race {
        if frames == 80 {
            log(drift.side as i32);
            holds[0] = Item::Spring;
            opening[0] = 0;
            item_hand.pressed = true;
        }
        if frames == 90 { log(if air[0] > 0 { 1 } else { 0 }); log(drift.side as i32); }
        if frames > 90 && camera.shakes > 0 { shaken = true; }
        if frames == 140 { log(if shaken { 1 } else { 0 }); }
    }";
    let buttons = "177 1 b\n245 1 a+b+right";
    assert_eq!(told("rally-spring", spy, buttons, 400), [1, 1, 0, 0]);
}

#[test]
fn nobody_gets_faster_by_being_hit() {
    for (name, hit) in [("flat", "flatten(0, 3)"), ("slid", "slip_on(0)")] {
        // A player who stands still.
        let spy = format!(
            "system spy if mode == Mode::Race {{
                if frames == 60 {{ {hit}; }}
                if frames == 70 {{
                    log(if state[0] == State::Fine {{ 0 }} else {{ 1 }});
                    for (car: Car) {{ if car.number == 0 {{ log((car.speed * 100.0) as i32); }} }}
                }}
            }}"
        );
        let told = told(&format!("rally-stands-{name}"), &spy, "", 400);
        assert_eq!(told, [1, 0], "{name}");
    }
}
