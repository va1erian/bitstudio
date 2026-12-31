//! Plays `examples/undergrounds` on both of its machines. Its rules have tests of their own in
//! `examples/undergrounds/tests`, which run on the PC; these are about what a console makes of it.

use rivet_machine::script::Script;
use rivet_machine::{Machine, Pad};
use rivet_project::{Game, Project, Target, Unsaved};

const MACHINES: [Target; 2] = [Target::Pc3d, Target::Ps1];

/// Stands in every room for a second, with as many foes as there can be and all lamps lit, and then walks out of it by
/// one of its doors, so that two rooms are seen at once. It logs how long that took, in 60ths of a second.
const TOUR: &str = "
let mut shown: u16 = 0;
let mut rounds: u16 = 0;
let mut since: u16 = 0;

fn furnish_room(plan: Plan) {
    let room = entry[0] as u16;
    let next = beside(room, probe_side());
    turned = true;
    dusk = BRIGHT;
    for one in 0..ROOMS { after[one] = before[one]; given[one] = -1; }
    plans[room] = plan;
    // No plan of a fight comes twice, so this is the fullest neighbour that there can be.
    plans[next] = if plan == Plan::FightBarrels { Plan::FightFire } else { Plan::FightBarrels };
    stuck[room] = 0;
    stuck[next] = 0;
    arrive(0, room, FROM_BELOW);
    // One of the bridges is gone after the Turn.
    if is_pit(hero[Pos].at) { hero[Pos].at = before_door(2) + vec(0.0, 0.0, 3.0); }
    hero[Body].life = HEALTH;
    while count_foes() < MOST_SLIMES { put_slime(here.at + vec(count_foes() as fix * 6.0 - 12.0, 0.0, 6.0), NO_MARK, 3); }
}

// A way that leads to another room of the grid.
fn probe_side() -> u16 {
    let room = entry[0] as u16;
    if beside(room, 0) != NOWHERE { 0 } else { 2 }
}

// The camera needs a moment until it is behind whoever stands there, and in some rooms that is on the stairs.
fn walk_to_door(side: u16) {
    hero[Pos].at = before_door(side) - way_of(side);
    hero[Body].face = way_of(side).yaw();
    look_from_here();
    freeze = 30;
}

system probe {
    if game.mode != Mode::Below { signs.ticks = 0; begin_contract(); warden.on = false; return; }
    // Nobody is to be hurt while the clock runs.
    for (slime: mut Slime) { slime.waits = 60; }
    if rounds == 0 {
        if shown == Plan.len() { rounds = 1000; return; }
        furnish_room(Plan.at(shown as i16, Plan::Up));
    }
    if rounds == 1 { since = screen.ticks; }
    // The map lies over the room, and both have to fit.
    if rounds >= 10 && rounds < 30 {
        for n in 0..ROOMS { known[n] = roles[n] != Role::Nothing; }
        draw_map();
    }
    if rounds == 61 { log((screen.ticks - since) as i32); walk_to_door(probe_side()); }
    if rounds == 81 { freeze = 0; pass(probe_side()); }
    if rounds == 82 { since = screen.ticks; }
    if rounds == 107 { log((screen.ticks - since) as i32); }
    if rounds < 1000 { rounds += 1; }
    if rounds == 120 { rounds = 0; shown += 1; }
}
";

/// The game with a probe behind it.
fn undergrounds(probe: &str, target: Target) -> Box<dyn Machine> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/undergrounds");
    let project = Project::open(folder).expect("the example");
    let source = std::fs::read_to_string(format!("{folder}/src/main.rv")).expect("its source");
    let files = Unsaved::from([("src/main.rv".into(), format!("{source}\n{probe}").into())]);
    let program = project.check(target, &files).expect("it is right");
    let game = Game::build(&program).expect("it fits");
    game.machine().expect("it loads")
}

/// No face of any room is left out, and each is as fast as the others.
#[test]
fn every_room_is_drawn_whole_and_in_time() {
    for target in MACHINES {
        let mut machine = undergrounds(TOUR, target);
        let mut times = Vec::new();
        for frame in 0..5000 {
            machine.step([Pad(0); 2]).expect("it runs");
            let logged = machine.take_log();
            assert!(!machine.lacks().faces, "in frame {frame}, after {times:?}");
            times.extend(
                logged
                    .iter()
                    .map(|line| line.parse::<i32>().expect("a number")),
            );
            if times.len() == 28 {
                break;
            }
        }
        assert_eq!(times.len(), 28, "all rooms were seen");
        for both in times.chunks(2) {
            // With the most foes there can be, the fullest rooms may take a PlayStation half as long again: 20 pictures
            // a second in place of 30. So may the half second in which two rooms are seen.
            assert!(both[0] <= 91 && both[1] <= 38, "{target:?} {times:?}");
        }
    }
}

/// From the title past the desk and into the room of the first bandit, who holds up both arms: the eyes on him, three steps,
/// both arms around him, and down the hole behind him.
const FIRST_FIGHT: &str = "70 1 start\n76 1 none\n104 1 a\n110 1 none\n230 1 l\n236 1 none\n260 1 up\n300 1 none\n\
    310 1 a\n316 1 none\n370 1 a\n376 1 none";

#[test]
fn the_first_bandit_goes_down_the_hole_on_both() {
    let probe = "let mut placed: bool = false;
    system probe {
        if game.mode == Mode::Below && !placed && game.ticks > 40 {
            placed = true;
            arrive(0, beside(here.cell, 0), FROM_BELOW);
            hero[Pos].at = here.at + vec(0.0, 0.0, -19.0);
            hero[Body].face = 0;
            look_from_here();
        }
        log(tally.pits as i32);
        log(flames as i32);
        log(if hero != none { hero[Body].life as i32 } else { 0 });
        log(if hero != none && watched != none { 1 } else { 0 });
    }";
    let script = Script::parse(FIRST_FIGHT).expect("a script");
    for target in MACHINES {
        let mut machine = undergrounds(probe, target);
        let mut last = Vec::new();
        let mut has_watched = false;
        for frame in 0..560 {
            machine.step(script.pads(frame)).expect("it runs");
            let logged = machine.take_log();
            if logged.len() >= 4 {
                last = logged[logged.len() - 4..].to_vec();
                has_watched |= last[3] == "1";
            }
        }
        // One is down there, no flame was needed, and nobody has hit the mercenary.
        assert_eq!(last[..3], ["1", "3", "60"], "{target:?}");
        assert!(has_watched, "{target:?}");
    }
}
