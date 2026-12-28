//! The water that falls moves, on every machine.

use std::ops::Range;

use rivet_machine::{Machine, Pad};
use rivet_project::Target;

use super::opens_with;

/// Where a fall is in the picture of a party that stands at a cell: columns from the left of a
/// picture 320 pixels wide, and lines.
struct Fall {
    place: &'static str,
    columns: Range<usize>,
    lines: Range<usize>,
    /// Whether it stays at the left side of a narrower picture, as at the edge of its area.
    at_the_edge: bool,
}

const FALLS: [Fall; 4] = [
    Fall {
        place: "Area::TollBridge, 18, 16",
        columns: 136..184,
        lines: 70..128,
        at_the_edge: false,
    },
    Fall {
        place: "Area::Mountains, 6, 21",
        columns: 48..80,
        lines: 40..72,
        at_the_edge: true,
    },
    Fall {
        place: "Area::Mountains, 6, 21",
        columns: 48..80,
        lines: 136..168,
        at_the_edge: true,
    },
    Fall {
        place: "Area::EastRoad, 16, 6",
        columns: 88..120,
        lines: 0..132,
        at_the_edge: false,
    },
];

fn look(machine: &mut dyn Machine, fall: &Fall, frames: u32) -> Vec<u8> {
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    let width = machine.size().0 as usize;
    // Both sides of the picture are cut off alike, but for an area that begins at its side.
    let left = if fall.at_the_edge {
        0
    } else {
        (320 - width) / 2
    };
    let picture = machine.picture();
    let columns = (fall.columns.start - left) * 4..(fall.columns.end - left) * 4;
    let rows = fall.lines.clone().map(|y| &picture[y * width * 4..]);
    rows.flat_map(|row| row[columns.clone()].to_vec()).collect()
}

#[test]
fn falling_water_moves() {
    for target in [Target::Pc, Target::MegaDrive, Target::Snes] {
        for fall in &FALLS {
            let opening = format!("enter_area({}, Dir::Right);", fall.place);
            let mut machine = opens_with(target, &opening, "");
            let before = look(machine.as_mut(), fall, 300);
            let after = look(machine.as_mut(), fall, 8);
            let at = format!(
                "{}, {}, line {}",
                target.title(),
                fall.place,
                fall.lines.start
            );
            assert_ne!(before, after, "{at}");
        }
    }
}

/// The picture of the bridge's fall after the party has come to cell 18, 16 as `arrival` says.
/// The water stands still while a script runs, so any two ways there must look alike.
fn bridge_after(target: Target, before: &str, arrival: &str) -> Vec<u8> {
    let opening = format!("{before} {arrival} loop {{ wait(1); }}");
    let mut machine = opens_with(target, &opening, "");
    // Long enough for the walk, also where it drops frames.
    look(machine.as_mut(), &FALLS[0], 600)
}

#[test]
fn walking_toward_the_bridge_brings_its_water() {
    let there = "enter_area(Area::TollBridge, 18, 16, Dir::Down);";
    let walk = "enter_area(Area::TollBridge, 18, 6, Dir::Down);
        for i in 0..160 { leader[At].y += 1; wait(1); }";
    // In daylight, and by the light of the lantern that goes along.
    for before in ["", "set(Flag::PageTorn); set(Flag::FiresOut);"] {
        for target in [Target::Pc, Target::MegaDrive, Target::Snes] {
            let at = format!("{} {before}", target.title());
            let walked = bridge_after(target, before, walk);
            assert!(walked == bridge_after(target, before, there), "{at}");
        }
    }
}

#[test]
fn water_in_the_dark_stays_hidden() {
    // Far enough from the river that the lantern does not reach it.
    let opening =
        "set(Flag::PageTorn); set(Flag::FiresOut); enter_area(Area::TollBridge, 8, 16, Dir::Left);";
    let fall = Fall {
        place: "",
        columns: 250..290,
        lines: 70..128,
        at_the_edge: false,
    };
    for target in [Target::Pc, Target::MegaDrive, Target::Snes] {
        let mut machine = opens_with(target, opening, "");
        let before = look(machine.as_mut(), &fall, 300);
        let after = look(machine.as_mut(), &fall, 8);
        assert!(before == after, "{}", target.title());
    }
}
