//! Things in an area hide whoever is behind them, on every machine, and windows
//! that share a playfield with them leave nothing behind.

use rivet_machine::{Button, Machine, Pad};
use rivet_project::Target;

use super::opens_with;

/// Until every machine shows the area: a Super Nintendo takes two seconds to start.
const STARTING: u32 = 200;

const MACHINES: [Target; 3] = [Target::Pc, Target::MegaDrive, Target::Snes];

fn run(machine: &mut dyn Machine, button: Option<Button>, frames: u32) {
    let mut pad = Pad(0);
    if let Some(button) = button {
        pad.set(button, true);
    }
    for _ in 0..frames {
        machine.step([pad, Pad(0)]).expect("it runs");
    }
}

/// The picture of the village with the leader in a cell, or with nobody.
fn village(target: Target, x: i32, y: i32, people: bool) -> Box<dyn Machine> {
    let hide = "for (e: Entity, Person) { e.remove(Sprite); }";
    let opening = format!(
        "enter_area(Area::Village, {x}, {y}, Dir::Down);
        {} lights_on(); wait(30000);",
        if people { "" } else { hide }
    );
    let mut machine = opens_with(target, &opening, "");
    run(machine.as_mut(), None, STARTING);
    machine
}

/// How many lines of the leader are seen in a cell of the village.
fn lines_seen(target: Target, x: i32, y: i32) -> usize {
    let [with, without] = [true, false].map(|people| village(target, x, y, people));
    let (width, height) = with.size();
    let (width, height) = (width as usize, height as usize);
    // The camera has the leader in the middle; other people are farther away.
    let columns = width / 2 - 16..width / 2 + 16;
    let differs = |line: usize| {
        let part = (line * width + columns.start) * 4..(line * width + columns.end) * 4;
        with.picture()[part.clone()] != without.picture()[part]
    };
    let middle = height / 2 - 32..height / 2 + 32;
    middle.filter(|&line| differs(line)).count()
}

#[test]
fn the_brazier_hides_who_is_behind_it_and_not_who_is_before_it() {
    for target in MACHINES {
        let name = target.title();
        let behind = lines_seen(target, 22, 12);
        assert!((16..28).contains(&behind), "{name}: {behind} lines behind");
        let before = lines_seen(target, 22, 15);
        assert!(before > 28, "{name}: {before} lines in front");
    }
}

#[test]
fn a_closed_window_gives_the_tops_back() {
    // The box covers the roof of the well.
    let opening = "enter_area(Area::Village, 31, 8, Dir::Down); lights_on();
        wait(250); open_box(); wait(200); close_box(); wait(30000);";
    for target in MACHINES {
        let mut machine = opens_with(target, opening, "");
        run(machine.as_mut(), None, STARTING);
        let before = machine.picture().to_vec();
        // The Super Nintendo takes up to 120 frames more to start than the PC.
        run(machine.as_mut(), None, 200);
        assert!(machine.picture() != before, "no window opened");
        run(machine.as_mut(), None, 220);
        assert!(machine.picture() == before, "{}", target.title());
    }
}

#[test]
fn a_closed_menu_gives_the_tops_back() {
    let opening = "enter_area(Area::House, 7, 5, Dir::Down); lights_on();";
    for target in MACHINES {
        let mut machine = opens_with(target, opening, "");
        run(machine.as_mut(), None, STARTING);
        let before = machine.picture().to_vec();
        run(machine.as_mut(), Some(Button::Start), 3);
        run(machine.as_mut(), None, 90);
        assert!(machine.picture() != before, "no menu opened");
        run(machine.as_mut(), Some(Button::B), 3);
        run(machine.as_mut(), None, 120);
        assert!(machine.picture() == before, "{}", target.title());
    }
}

/// The pictures of the time in which the fires of both bowls have shown all that they do.
fn fires(machine: &mut dyn Machine) -> Vec<Vec<u8>> {
    let mut pictures = Vec::new();
    for _ in 0..48 {
        run(machine, None, 1);
        pictures.push(machine.picture().to_vec());
    }
    pictures
}

/// Until a walk of the script below has begun and is over, but not yet the wait behind it.
fn there_and_back(machine: &mut dyn Machine, at_first: &[Vec<u8>]) {
    let left = (0..400).any(|_| {
        run(machine, None, 1);
        !at_first.iter().any(|picture| picture == machine.picture())
    });
    assert!(left, "nobody went away");
    run(machine, None, 320);
}

/// What comes into sight on the way is drawn in parts, and there a bowl is a case of its own.
#[test]
fn a_burning_bowl_looks_the_same_to_whoever_comes_back() {
    let village = "set(Flag::FlameBack); enter_area(Area::Village, 21, 17, Dir::Down);
        things.clear(); light_brazier(336, 208);";
    let hearthrow = "set(Flag::HearthSeen); set(Flag::VailComes);
        enter_area(Area::Hearthrow, 21, 26, Dir::Down); things.clear();";
    for (city, enter) in [("Emberfall", village), ("Hearthrow", hearthrow)] {
        // Nobody else is there, and nobody is seen.
        let opening = format!(
            "{enter} for (e: Entity, Person) {{ e.remove(Sprite); }}
            lights_on(); wait(250);
            walk(leader, Dir::Down, 16); walk(leader, Dir::Up, 16); wait(400);
            walk(leader, Dir::Left, 16); walk(leader, Dir::Right, 16); wait(400);
            walk(leader, Dir::Right, 16); walk(leader, Dir::Left, 16); wait(30000);"
        );
        for target in MACHINES {
            let mut machine = opens_with(target, &opening, "");
            run(machine.as_mut(), None, STARTING);
            let at_first = fires(machine.as_mut());
            for way in ["below", "the left", "the right"] {
                there_and_back(machine.as_mut(), &at_first);
                let same = fires(machine.as_mut())
                    .iter()
                    .all(|picture| at_first.contains(picture));
                assert!(same, "{}: {city}, from {way}", target.title());
            }
        }
    }
}

/// The rim of the bowl reaches one line into the tiles above it, and is behind the fire there too.
#[test]
fn nothing_of_the_bowl_is_in_front_of_its_fire() {
    for target in MACHINES {
        let [lit, cold] = ["", "flame.despawn();"].map(|end| {
            let opening = format!(
                "set(Flag::FlameBack); enter_area(Area::Village, 21, 17, Dir::Down);
                things.clear(); light_brazier(336, 208);
                for (e: Entity, Person) {{ e.remove(Sprite); }}
                lights_on(); {end} wait(30000);"
            );
            let mut machine = opens_with(target, &opening, "");
            run(machine.as_mut(), None, STARTING);
            machine
        });
        let width = lit.size().0 as usize;
        // The leader is in the middle of the screen, and that of the fire is half a cell beside it.
        let middle = width / 2 + 6..width / 2 + 10;
        let rows = lit.picture().chunks(width * 4);
        let lines: Vec<usize> = rows
            .zip(cold.picture().chunks(width * 4))
            .enumerate()
            .filter(|(_, (lit, cold))| {
                let part = middle.start * 4..middle.end * 4;
                lit[part.clone()] != cold[part]
            })
            .map(|(line, _)| line)
            .collect();
        let whole = lines.windows(2).all(|pair| pair[1] == pair[0] + 1);
        assert!(
            lines.len() > 16 && whole,
            "{}: only lines {lines:?}",
            target.title()
        );
    }
}
