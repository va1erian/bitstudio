//! What lies on the road and beside it, among the tops of the scenery, as it is seen.

use super::*;

/// Long Drop with a spy, where all cars stand still, so that nothing is drawn anew.
fn at_a_standstill(name: &str, spy: &str, target: Target) -> Box<dyn Machine> {
    let copy = with_spy(&format!("{name}-{target:?}"), spy);
    choose_track(&copy, 1);
    laps::leave_the_others_out(&copy);
    replace(&copy, "main.rv", "PATIENCE: u16 = 600", "PATIENCE: u16 = 1");
    replace(&copy, "rivals.rv", "if frames < STARTS[i]", "if true");
    start(&copy, target)
}

const ALL: [Target; 3] = [Target::Pc, Target::MegaDrive, Target::Snes];

fn told(machine: &mut dyn Machine) -> Vec<i32> {
    let mut told = Vec::new();
    // A Super Nintendo loads for longer than the others.
    for _ in 0..800 {
        step(machine, Pad(0));
        told.extend(logged(machine));
    }
    told
}

/// Lays a puddle at one place of the screen after the other, and does this at each.
fn puddles(each: &str) -> String {
    format!(
        "system spy if mode == Mode::Race && frames == 200 {{
            for y in 0..10 {{
                for x in 0..18 {{
                    lies_x[9] = drawn.column + 5 + x * 2;
                    lies_y[9] = drawn.row + 5 + y * 2;
                    {each}
                }}
            }}
        }}"
    )
}

/// Frames in which everything that moves at a standstill has had all of its looks.
const LOOKS: u32 = 64;

/// Whoever leaves a puddle behind them on the grass does so beside things too.
#[test]
fn the_scenery_is_whole_again_when_a_puddle_has_dried() {
    for target in ALL {
        let race = |name, each| {
            let mut machine = at_a_standstill(name, &puddles(each), target);
            told(&mut *machine);
            machine
        };
        let dried = race("rally-dried", "change(9, true); change(9, false);");
        let mut dry = race("rally-dry", "");
        // The puddles take a console some frames, by which the two are apart: what moves
        // may have the same look a little later only.
        let is_whole = (0..LOOKS).any(|_| {
            let is_same = dry.picture() == dried.picture();
            step(&mut *dry, Pad(0));
            is_same
        });
        assert!(is_whole, "{target:?}");
    }
}

#[test]
fn a_puddle_does_not_stand_in_a_tree() {
    // Consoles log nothing, so it gets dark when a top is lost.
    let each = "let before = front.get(lies_x[9], lies_y[9]);
        change(9, true);
        let is_seen = front.get(lies_x[9], lies_y[9]) != before;
        log(if before == blank { 0 } else { 2 } + if is_seen { 1 } else { 0 });
        if before != blank && is_seen { screen.fade(0); }";
    for target in ALL {
        let mut machine = at_a_standstill("rally-behind", &puddles(each), target);
        let told = told(&mut *machine);
        assert!(!is_dark(&*machine), "{target:?}");
        if target == Target::Pc {
            // Those on the ground are seen, and those behind something are not.
            assert!(told.contains(&1) && told.contains(&2), "{told:?}");
            assert!(!told.contains(&0) && !told.contains(&3), "{told:?}");
        }
    }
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
