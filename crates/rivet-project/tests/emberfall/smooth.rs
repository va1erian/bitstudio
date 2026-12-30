//! Walking keeps up with the screen: the consoles count the frames that come late.

use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Target, Unsaved};

/// Ten cells of 16 pixels at 2 pixels in a frame.
const STEPS: u32 = 80;

/// Straight free ways, long enough for the camera to move all the time: the area, what
/// is set before, the cell to start at, and the way out and back.
const WAYS: [(&str, &str, i16, i16, [Button; 2]); 14] = [
    ("Village", "", 21, 17, [Button::Down, Button::Up]),
    (
        "Village",
        "set(Flag::FlameBack);",
        21,
        17,
        [Button::Down, Button::Up],
    ),
    // Past the brazier to the gate of the castle, which fills the picture.
    (
        "Village",
        "set(Flag::TrustWon); set(Flag::FlameBack);",
        20,
        17,
        [Button::Up, Button::Down],
    ),
    ("Castle", "", 14, 9, [Button::Down, Button::Up]),
    ("Mountains", "", 12, 12, [Button::Right, Button::Left]),
    ("Mountains", "", 33, 23, [Button::Down, Button::Up]),
    // In the Long Night: in its colours, and with the lantern.
    (
        "GateRoad",
        "set(Flag::FiresOut);",
        29,
        3,
        [Button::Down, Button::Up],
    ),
    (
        "EastRoad",
        "set(Flag::FiresOut); set(Flag::PageTorn);",
        23,
        29,
        [Button::Up, Button::Down],
    ),
    (
        "EastRoad",
        "set(Flag::FiresOut); set(Flag::PageTorn);",
        13,
        13,
        [Button::Left, Button::Right],
    ),
    // In the tower, with the smallest and the widest light of the blade, and beside a floor that has
    // its own.
    (
        "Tower",
        "set(Flag::TowerSeen); glow = 0;",
        4,
        89,
        [Button::Right, Button::Left],
    ),
    (
        "Tower",
        "set(Flag::TowerSeen); glow = 5;",
        4,
        89,
        [Button::Right, Button::Left],
    ),
    (
        "Tower",
        "set(Flag::TowerSeen); glow = 5;",
        2,
        83,
        [Button::Down, Button::Up],
    ),
    ("Tower", LIT, 2, 45, [Button::Right, Button::Left]),
    ("Tower", LIT, 6, 78, [Button::Up, Button::Down]),
];

const LIT: &str = "set(Flag::TowerSeen); glow = 5; set(Flag::MirrorLit);";

fn party_at(target: Target, area: &str, before: &str, x: i16, y: i16) -> Box<dyn Machine> {
    let opening = format!(
        "fn opening() {{
            party.size = 3;
            for i in 0..3 {{ ready(i); }}
            {before}
            enter_area(Area::{area}, {x}, {y}, Dir::Down);
            for (e: Entity, Prowler) {{ e.despawn(); }}
            lights_on();
        }}
        fn first_opening() {{"
    );
    let main = super::main_file().replace("fn opening() {", &opening);
    // No monster stops the party on its way.
    let walk = std::fs::read_to_string(format!("{}/src/walk.rv", super::ROOT)).expect("the game");
    let quiet = walk.replace("    meet_monsters(goal.ground);\n", "");
    assert_ne!(walk, quiet, "monsters are met elsewhere now");
    let unsaved = Unsaved::from([
        ("src/main.rv".to_owned(), main.into_bytes()),
        ("src/walk.rv".to_owned(), quiet.into_bytes()),
    ]);
    let mut machine = super::built(target, unsaved);
    // How long a console loads hangs on the length of the songs, and what chance does to the
    // villagers on when the party sets off. So that is counted from the first picture on.
    while machine
        .picture()
        .chunks(4)
        .all(|pixel| pixel[..3] == [0; 3])
    {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    for _ in 0..93 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    machine
}

/// Holds a button until the party has walked `STEPS` frames of the game, and returns
/// how many frames that took. In a late frame the picture stays as it was.
fn frames_to_walk(machine: &mut dyn Machine, way: Button) -> u32 {
    let mut pad = Pad(0);
    pad.set(way, true);
    let mut before = machine.picture().to_vec();
    let (mut moved, mut frames) = (0, 0);
    for _ in 0..4 * STEPS {
        machine.step([pad, Pad(0)]).expect("it runs");
        let changed = machine.picture() != before.as_slice();
        before = machine.picture().to_vec();
        moved += u32::from(changed);
        frames += u32::from(moved > 0);
        if moved == STEPS {
            break;
        }
    }
    assert_eq!(moved, STEPS, "something is in the way");
    for _ in 0..30 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    frames
}

/// At most `most` frames may pass for each way of `STEPS`.
fn walks_in(target: Target, most: u32) {
    let mut slow = Vec::new();
    for (area, before, x, y, ways) in WAYS {
        let mut machine = party_at(target, area, before, x, y);
        for way in ways {
            let frames = frames_to_walk(machine.as_mut(), way);
            println!("{area} {before} {way:?}: {frames}");
            if frames > most {
                slow.push(format!("{area} {before} {way:?}: {frames}"));
            }
        }
    }
    assert!(slow.is_empty(), "{}: late frames: {slow:?}", target.title());
}

/// The PC is never late, so this is a test of the ways.
#[test]
fn the_ways_are_free() {
    walks_in(Target::Pc, STEPS);
}

#[test]
fn walking_is_not_late_on_the_mega_drive() {
    walks_in(Target::MegaDrive, STEPS + 1);
}

#[test]
fn walking_is_not_late_on_the_super_nintendo() {
    walks_in(Target::Snes, STEPS + 1);
}
