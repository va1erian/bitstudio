//! Who is on their feet when a fight is won jumps for joy, and who was felled stays down.

use rivet_machine::Pad;
use rivet_project::Target;

use super::opens_with;

/// Logs, in every frame, how high the first two heroes are off the ground.
const WATCH: &str = "system watch { log(joy_of(0) as i32 * 100 + joy_of(1) as i32); }";

#[test]
fn the_felled_do_not_jump() {
    // The second hero is down when the last foe falls.
    let opening = "party.size = 3; ready(2);
        enter_area(Area::Village, SQUARE_X, SQUARE_Y, Dir::Down);
        begin_fight(Group::Meadow);
        hero.hp[1] = 0;
        enter_battle(Group::Meadow);
        for i in 0..foes.size { foes.hp[i] = 0; }
        spoils();";
    let mut machine = opens_with(Target::Pc, opening, WATCH);
    let mut heights = Vec::new();
    for _ in 0..400 {
        machine.step([Pad(0); 2]).expect("it runs");
        let lines = machine.take_log();
        heights.extend(
            lines
                .iter()
                .map(|line| line.parse::<i32>().expect("a number")),
        );
    }
    assert!(heights.iter().any(|h| h / 100 > 0), "nobody jumps");
    assert!(heights.iter().all(|h| h % 100 == 0), "the felled one jumps");
}
