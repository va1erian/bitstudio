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
