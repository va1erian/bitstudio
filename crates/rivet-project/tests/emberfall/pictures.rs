//! The consoles draw the same pictures, each with its own colours.

use std::collections::HashMap;

use rivet_machine::Machine;
use rivet_project::Target;

use super::{game, main_file, opens_with};

/// The columns of a Mega Drive's picture beside that of a Super Nintendo.
const SIDE: usize = 32;

type Color = [u8; 3];

fn color(machine: &dyn Machine, x: usize, y: usize) -> Color {
    let at = (y * machine.size().0 as usize + x) * 4;
    let pixel = &machine.picture()[at..at + 3];
    [pixel[0], pixel[1], pixel[2]]
}

/// How many frames later than the Mega Drive the Super Nintendo may start.
const LATER: usize = 16;

/// Checks that the machines show the same down to line `lines`: wherever the
/// Super Nintendo has a colour, the Mega Drive has the one it is rounded to.
fn alike(scene: &str, mega_drive: &dyn Machine, snes: &dyn Machine, lines: usize) {
    if let Err(difference) = compare(mega_drive, snes, lines) {
        panic!("{scene}: {difference}");
    }
}

/// The same for pictures that move with time, as the Super Nintendo starts later.
fn alike_in_time(scene: &str, mega_drive: &dyn Machine, snes: &mut dyn Machine) {
    for _ in 0..LATER {
        if compare(mega_drive, snes, 224).is_ok() {
            return;
        }
        snes.step(Default::default()).expect("it runs");
    }
    alike(scene, mega_drive, snes, 224);
}

fn compare(mega_drive: &dyn Machine, snes: &dyn Machine, lines: usize) -> Result<(), String> {
    let mut rounded: HashMap<Color, Color> = HashMap::new();
    for y in 0..lines {
        for x in 0..snes.size().0 as usize {
            let coarse = color(mega_drive, x + SIDE, y);
            let fine = color(snes, x, y);
            let known = *rounded.entry(fine).or_insert(coarse);
            if known != coarse {
                return Err(format!("{fine:?} is {known:?} and {coarse:?} at {x}, {y}"));
            }
        }
    }
    let colors = rounded.len();
    if colors <= 24 {
        return Err(format!("there are only {colors} colours"));
    }
    Ok(())
}

#[test]
fn the_consoles_draw_the_same_scenes() {
    // In the areas, the camera is far enough from the sides for both.
    let scenes = [
        ("the wyrm", "battle(Group::Wyrm);"),
        ("the bridge", "battle(Group::Bandit);"),
        (
            "the cave",
            "enter_area(Area::Cave, 12, 9, Dir::Up); lights_on();",
        ),
        (
            "the coast",
            "enter_area(Area::World, 27, 25, Dir::Up); lights_on();",
        ),
    ];
    for (scene, opening) in scenes {
        let [mega_drive, mut snes] = [Target::MegaDrive, Target::Snes].map(|target| {
            let mut machine = opens_with(target, opening, "");
            for _ in 0..300 {
                machine.step(Default::default()).expect("it runs");
            }
            machine
        });
        alike_in_time(scene, mega_drive.as_ref(), snes.as_mut());
    }
}

#[test]
fn the_consoles_draw_the_same_title() {
    let both = [Target::MegaDrive, Target::Snes].map(|target| {
        let mut machine = game(target, main_file());
        for _ in 0..200 {
            machine.step(Default::default()).expect("it runs");
        }
        machine
    });
    // Below are the words that come and go.
    alike("the title", both[0].as_ref(), both[1].as_ref(), 192);
}
