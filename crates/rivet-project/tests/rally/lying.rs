//! What lies on the road and beside it, among the tops of the scenery, and the signs of what
//! comes from behind.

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

#[test]
fn a_lump_is_seen_where_a_puddle_was_or_is() {
    let spy = "fn lump_seen() -> i32 {
        if front.get(lies_x[0], lies_y[0]) == WARES.at(0) { 1 } else { 0 }
    }
    system spy if mode == Mode::Race {
        if frames == 200 {
            lies_x[0] = drawn.column + 12;
            lies_y[0] = drawn.row + 12;
            change(0, true);
            lies_x[9] = lies_x[0];
            lies_y[9] = lies_y[0];
            change(9, true);
            log(lump_seen());
            change(9, false);
        }
        // Each one is looked at within seven frames.
        if frames == 210 {
            log(lump_seen());
            change(0, false);
            change(9, true);
            log(lump_seen());
            change(0, true);
            log(lump_seen());
        }
    }";
    let told = told(&mut *at_a_standstill("rally-both", spy, Target::Pc));
    assert_eq!(told, [1, 1, 0, 1]);
}

/// How often a Roller is announced in half a second that is so many stops behind the player
/// on the road, and has passed so many more in the race.
fn announced(name: &str, behind: u16, passed: u16) -> usize {
    let spy = format!(
        "system spy if mode == Mode::Race && frames >= 200 {{
            if frames == 200 {{
                player.drives = true;
                become(5, State::Rolling, ROLLS_FOR);
            }}
            passed_stops[5] = passed_stops[0] + {passed};
            // Out of sight.
            for (car: mut Car) {{
                if car.number == 5 {{ car.stop = player.stop - {behind}; car.x = (view.x + 300) as fix; }}
            }}
        }}
        fn count_sign() {{ if frames >= 210 && frames < 240 {{ log(1); }} }}"
    );
    let near = "if behind > WARNS { return; }";
    let copy = with_spy(name, &spy);
    choose_track(&copy, 1);
    replace(&copy, "main.rv", "PATIENCE: u16 = 600", "PATIENCE: u16 = 1");
    replace(&copy, "rivals.rv", "if frames < STARTS[i]", "if true");
    replace(&copy, "thrown.rv", near, &format!("{near} count_sign();"));
    told(&mut *start(&copy, Target::Pc)).len()
}

#[test]
fn a_roller_is_announced_by_where_it_is_and_not_by_its_lap() {
    // Right behind on the road, but more than a lap ahead in the race.
    assert!(announced("rally-near", 16, 600) > 0);
    // Far away on the road, but so far ahead that a lap less is just behind.
    assert_eq!(announced("rally-far", 60, 290), 0);
}

#[test]
fn left_on_the_title_goes_back_to_the_track_before() {
    let copy = with_spy("rally-title", "");
    let shown = "let name = TRACK_NAMES[track.number];";
    let log = format!("{shown} log(track.number as i32);");
    replace(&copy, "main.rv", shown, &log);
    let mut machine = start(&copy, Target::Pc);
    let script = Script::parse(
        "60 1 right\n65 1 none\n70 1 left\n75 1 none\n80 1 left\n85 1 none\n90 1 right",
    )
    .expect("a script");
    let mut told = Vec::new();
    for frame in 0..100 {
        step(&mut *machine, script.pads(frame)[0]);
        told.extend(logged(&mut *machine));
    }
    assert_eq!(told, [0, 1, 0, 2, 0]);
}
