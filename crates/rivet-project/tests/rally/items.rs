//! Items: who gets one, what each of them does, and that nobody suffers for long.

use super::*;

/// Lets somebody drive along Long Drop alone with a spy, and tells what it logs.
fn alone(name: &str, spy: &str, frames: u32) -> Vec<i32> {
    let copy = with_spy(name, spy);
    choose_track(&copy, 1);
    laps::leave_the_others_out(&copy);
    replace(&copy, "main.rv", "PATIENCE: u16 = 600", "PATIENCE: u16 = 1");
    let mut machine = start(&copy, Target::Pc);
    let mut told = Vec::new();
    for _ in 0..frames {
        step(&mut *machine, Pad(0));
        told.extend(logged(&mut *machine));
    }
    told
}

/// Puts a car besides the first one into the game: number 5, which nobody steers.
const A_STANDING_CAR: &str = "
    fn stand_at(stop: u16) {
        place_x[5] = STOP_X[stop];
        place_y[5] = STOP_Y[stop];
        air[5] = 0;
    }";

/// Something that happens to the player's car or that it does, once, in this frame of the race.
fn once(frame: u32, what: &str) -> String {
    format!(
        "system once if mode == Mode::Race && frames == {frame} {{
            for (e: Entity, car: Car) {{ {what} }}
        }}"
    )
}

#[test]
fn a_lump_gives_one_item_and_is_back_after_four_seconds() {
    // The frames in which one is gone, and those in which it is there again.
    let spy = "let mut gone: bool = false;
    system spy if mode == Mode::Race {
        let mut all = true;
        for i in 0..LUMPS_LIE { all = all && lies[i]; }
        if gone == all { log(if all { frames as i32 } else { 0 - frames as i32 }); }
        if gone == all && !all { log(if holds[0] == Item::Nothing { 0 } else { 1 }); }
        gone = !all;
    }";
    let told = alone("rally-lump", spy, 1500);
    let [gone, holds, back] = told[..3] else {
        panic!("{told:?}")
    };
    assert!(gone < 0 && holds == 1, "{told:?}");
    // The last look at it may just have been when it was taken.
    assert!((230..=250).contains(&(back + gone)), "{told:?}");
}

#[test]
fn whoever_drives_past_a_lump_gets_nothing() {
    // Beside the road, at its edge, and on it.
    let spy = "system spy if mode == Mode::Race && frames == 200 {
        let stop = LUMPS[3];
        for beside in 0..3 {
            holds[0] = Item::Nothing;
            let far = 40 - beside * 14;
            place_x[0] = STOP_X[stop] + if AHEAD_Y[stop] == 0 { 0 } else { far };
            place_y[0] = STOP_Y[stop] + if AHEAD_Y[stop] == 0 { far } else { 0 };
            pick_up(0, stop);
            log(if holds[0] == Item::Nothing { 0 } else { 1 });
        }
    }";
    // The one at the edge takes the lump, and so there is none for the last.
    assert_eq!(alone("rally-past", spy, 500), [0, 1, 0]);
}

/// On every track, and where a road is slanted too.
#[test]
fn each_of_three_lumps_lies_across_the_road_and_is_taken_by_who_drives_there() {
    let spy = "system spy if mode == Mode::Race && frames == 200 {
        for i in 0 as u16..27 {
            track.number = i / 9;
            open_track();
            lay_out();
            each(i % 9);
        }
    }
    fn each(i: u16) {
        let stop = LUMPS[track.number * 3 + i / 3];
        holds[0] = Item::Nothing;
        place_x[0] = lies_x[i] * 8 + 8;
        place_y[0] = lies_y[i] * 8 + 8;
        let beside = beside_road(0, stop);
        pick_up(0, stop);
        log(if lies[i] || holds[0] == Item::Nothing { 99 } else { beside as i32 });
    }";
    let told = alone("rally-three", spy, 500);
    assert_eq!(told.len(), 27, "{told:?}");
    for three in told.as_chunks::<3>().0 {
        let [left, middle, right] = *three;
        assert!((-24..=-15).contains(&left) && middle.abs() <= 3, "{told:?}");
        assert!((15..=24).contains(&right), "{told:?}");
    }
}

#[test]
fn whoever_is_hit_is_flat_and_slow_and_then_safe() {
    let spy = once(200, "flatten(0, 3);")
        + "system spy if mode == Mode::Race && frames > 200 {
        for (car: Car) {
            if state[0] == State::Flat && frames > 210 { log((car.speed * 10.0) as i32); }
            if state[0] == State::Safe { if flatten(0, 3) { log(3000); } else { log(1000); } }
        }
    }";
    let told = alone("rally-flat", &spy, 560);
    let flat = told.iter().filter(|&&each| each < 1000).count();
    let safe = told.iter().filter(|&&each| each == 1000).count();
    assert!((38..=52).contains(&flat), "{flat} frames flat");
    assert!((110..=124).contains(&safe), "{safe} frames safe");
    // Half as fast as at top speed at most, and nothing can hit it when it has got up.
    let slow = told.iter().filter(|&&each| each < 1000).all(|&s| s <= 13);
    assert!(slow && !told.contains(&3000), "{told:?}");
}

#[test]
fn a_glaze_takes_one_hit() {
    let spy = once(
        200,
        "holds[0] = Item::Glaze; use_item(e, 0); flatten(0, 3);",
    ) + "system spy if mode == Mode::Race && frames == 202 {
        log(if state[0] == State::Safe { 1 } else { 0 });
    }";
    assert_eq!(alone("rally-glaze", &spy, 500), [1]);
}

#[test]
fn a_lump_flattens_the_first_car_on_its_way_and_not_who_has_thrown_it() {
    let spy = A_STANDING_CAR.to_string()
        + &once(200, "holds[0] = Item::Lump; use_item(e, 0);")
        + "let mut ahead: u16 = 0;
    system spy if mode == Mode::Race {
        // Five stops further, and in the lane of the ball.
        if frames == 200 { ahead = ball.stop + 5; ball.lane = 0; }
        if frames >= 200 { stand_at(ahead); }
        if frames == 260 {
            log(state[5] as i32);
            log(state[0] as i32);
            log(ball.left as i32);
        }
    }";
    // Flat, fine, and no ball any more. The car alone is steered, so 5 stays as it is.
    assert_eq!(alone("rally-ball", &spy, 700), [1, 0, 0]);
}

#[test]
fn a_roller_is_fast_and_leaves_nobody_standing() {
    let spy = A_STANDING_CAR.to_string()
        + &once(200, "holds[0] = Item::Roller; use_item(e, 0); part(5, 0, 4, 0);")
        + "system spy if mode == Mode::Race && frames > 200 {
        for (car: Car) {
            if frames == 201 { log(state[5] as i32); }
            if frames == 240 { log((car.speed * 100.0) as i32); }
            if frames > 201 && state[0] != State::Rolling && !stopped { stopped = true; log(frames as i32); }
        }
    }
    let mut stopped: bool = false;";
    let told = alone("rally-roller", &spy, 900);
    assert!(told[0] == 1 && told[1] > 230, "{told:?}");
    // Four seconds.
    assert!((436..=444).contains(&told[2]), "{told:?}");
}

#[test]
fn a_puddle_makes_whoever_drives_through_it_slide_and_dries() {
    // The car itself comes by again after a lap, but by then it is dry.
    let spy = once(200, "holds[0] = Item::Slip; use_item(e, 0);")
        + "system spy if mode == Mode::Race && frames >= 200 {
        let i: u16 = LUMPS_LIE;
        if frames == 210 {
            log(state[0] as i32);
            place_x[0] = lies_x[i] * 8 + 8;
            place_y[0] = lies_y[i] * 8 + 8;
            feel_slips(0);
            log(state[0] as i32);
        }
        if lies[i] != there { there = lies[i]; log(frames as i32); }
    }
    let mut there: bool = false;";
    let told = alone("rally-slip", &spy, 1200);
    assert_eq!(told[..3], [200, 0, 3], "{told:?}");
    // Twelve seconds, but for the last look.
    assert!((900..=930).contains(&told[3]), "{told:?}");
}

/// A puddle lies in whole tiles, and so nearer in some places than in others.
#[test]
fn nobody_slides_on_the_puddle_that_they_just_left() {
    let spy = "system spy if mode == Mode::Race && frames >= 200 && frames < 456 {
        let heading = (frames - 200) as u8;
        for at in 0..64 {
            place_x[0] = 400 + (at & 7);
            place_y[0] = 400 + (at >> 3);
            spill(0, heading);
            feel_slips(0);
            if state[0] != State::Fine { log(heading as i32); state[0] = State::Fine; }
            for i in LUMPS_LIE..ALL_LIE { lies[i] = false; }
        }
        if heading == 255 { log(-1); }
    }";
    assert_eq!(alone("rally-own", spy, 900), [-1]);
}

#[test]
fn a_car_that_comes_down_on_another_flattens_it() {
    let spy = A_STANDING_CAR.to_string()
        + &once(200, "holds[0] = Item::Spring; use_item(e, 0);")
        + "system spy if mode == Mode::Race && frames > 200 {
        place_x[5] = place_x[0];
        place_y[5] = place_y[0];
        if frames == 230 || frames == 250 { log(state[5] as i32); }
    }";
    assert_eq!(alone("rally-land", &spy, 700), [0, 1]);
}

/// A Super Nintendo has time for one ball and one Roller. And whoever drives has to know.
#[test]
fn a_player_is_warned_of_every_lump_from_behind() {
    // Balls that are thrown from far behind at somebody who stands still in the race.
    let spy = "let mut warned: bool = false;
    system spy if mode == Mode::Race {
        if frames == 400 { player.drives = true; }
        if frames == 500 {
            throw(3, player.stop);
            ball.stop = player.stop - 20;
            ball.x = STOP_X[ball.stop];
            ball.y = STOP_Y[ball.stop];
            ball.lane = beside_road(0, player.stop);
            aim_ball();
        }
        if noise.left == 20 && noise.rank == RANK_REWARD && frames > 500 { warned = true; }
        if state[0] == State::Flat { log(if warned { 1 } else { 0 }); state[0] = State::Safe; }
    }";
    let told = alone("rally-warned", spy, 1000);
    assert_eq!(told, [1]);
}

/// The puddles and lumps are painted over the scenery, which is drawn as the camera moves.
#[test]
fn what_lies_on_the_road_is_there_to_be_seen() {
    let spy = "system spy if mode == Mode::Race {
        for i in 0..LUMPS_LIE {
            let x = between(view.x, lies_x[i] * 8) + MIDDLE_X;
            let y = between(view.y, lies_y[i] * 8) + MIDDLE_Y;
            if lies[i] && x > 24 && x < 270 && y > 40 && y < 180 { log(x as i32 * 1000 + y as i32); }
        }
    }
    // Nobody is in the way.
    fn nowhere(x: i16) -> i16 { 400 }";
    let copy = with_spy("rally-lying", spy);
    choose_track(&copy, 1);
    laps::leave_the_others_out(&copy);
    replace(&copy, "main.rv", "PATIENCE: u16 = 600", "PATIENCE: u16 = 1");
    replace(
        &copy,
        "cars.rv",
        "MIDDLE_X - STANDS_X - half)) as fix",
        "nowhere(half))) as fix",
    );
    let mut machine = start(&copy, Target::Pc);
    let mut seen = 0;
    for frame in 0..3000 {
        step(&mut *machine, Pad(0));
        for at in logged(&mut *machine) {
            seen += 1;
            // The white of the question mark.
            let (x, y) = (at as usize / 1000 + 10, at as usize % 1000 + 5);
            let pixel = &machine.picture()[(y * 320 + x) * 4..][..3];
            assert!(
                alike(pixel, &[255; 3]),
                "frame {frame}: {pixel:?} at {x}, {y}"
            );
        }
    }
    assert!(seen > 300, "{seen} lumps");
}
