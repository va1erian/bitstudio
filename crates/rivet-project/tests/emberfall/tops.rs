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
        let behind = lines_seen(target, 14, 7);
        assert!((16..28).contains(&behind), "{name}: {behind} lines behind");
        let before = lines_seen(target, 14, 10);
        assert!(before > 28, "{name}: {before} lines in front");
    }
}

#[test]
fn a_closed_window_gives_the_tops_back() {
    // The box covers the roof of the well.
    let opening = "enter_area(Area::Village, 14, 7, Dir::Down); lights_on();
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
