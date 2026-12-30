//! The demo of raster effects keeps up with the display, and shows each effect
//! where it says.

use std::collections::HashSet;

use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Project, Target};

/// Until the coast is on the screen, with all its rows. The Super Nintendo gets its
/// instruments before.
const STARTING: u32 = 90;
/// Twelve hours of 128 frames.
const DAY: u32 = 12 * 128;

const BARS: std::ops::Range<usize> = 12..60;
const HILLS: std::ops::Range<usize> = 104..144;
const SEA: std::ops::Range<usize> = 144..224;

fn copper(target: Target) -> Box<dyn Machine> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/copper");
    let project = Project::open(root).expect("a manifest");
    let game = project.build(target).expect("it builds");
    game.machine().expect("it loads")
}

fn step(machine: &mut dyn Machine, frames: u32, buttons: &[Button]) {
    let mut pad = Pad(0);
    for button in buttons {
        pad.set(*button, true);
    }
    for _ in 0..frames {
        machine.step([pad, Pad(0)]).expect("it runs");
    }
}

/// The frames of a day that showed the picture of the one before. The sea and
/// the hills move with every picture, so these are the late ones.
fn repeated(target: Target) -> Vec<u32> {
    let mut machine = copper(target);
    step(machine.as_mut(), STARTING, &[]);
    let mut before = machine.picture().to_vec();
    let mut repeated = Vec::new();
    for frame in 0..DAY {
        step(machine.as_mut(), 1, &[]);
        if machine.picture() == before {
            repeated.push(frame);
        }
        before.copy_from_slice(machine.picture());
    }
    repeated
}

#[test]
fn every_frame_is_new_on_the_pc() {
    assert_eq!(repeated(Target::Pc), []);
}

#[test]
fn every_frame_is_new_on_the_mega_drive() {
    assert_eq!(repeated(Target::MegaDrive), []);
}

#[test]
fn every_frame_is_new_on_the_super_nintendo() {
    assert_eq!(repeated(Target::Snes), []);
}

/// The lines among `lines`, left of the boat's way and the sign, that change
/// within some frames.
fn moving(machine: &mut dyn Machine, lines: std::ops::Range<usize>) -> bool {
    let width = machine.size().0 as usize * 4;
    let part =
        |machine: &dyn Machine| machine.picture()[lines.start * width..lines.end * width].to_vec();
    let before = part(machine);
    step(machine, 9, &[]);
    part(machine) != before
}

/// The colours at the left edge of the sky, which nothing covers.
fn sky_colours(machine: &dyn Machine) -> usize {
    let width = machine.size().0 as usize * 4;
    let colours: HashSet<&[u8]> = BARS.map(|y| &machine.picture()[y * width..][..3]).collect();
    colours.len()
}

#[test]
fn each_effect_is_shown_alone() {
    for target in Target::FLAT {
        let mut machine = copper(target);
        let machine = machine.as_mut();
        // The boat has not come to the screen's middle, and is not in the sky.
        step(machine, STARTING, &[]);
        let title = target.title();
        for (name, coloured, bars, hills) in [
            ("gradient", true, false, false),
            ("bars", true, true, false),
            ("bands", false, false, true),
            ("waves", false, false, false),
        ] {
            step(machine, 1, &[Button::A]);
            step(machine, 4, &[]);
            assert_eq!(
                sky_colours(machine) > 1,
                coloured,
                "{name} on {title}: colours"
            );
            assert_eq!(moving(machine, BARS), bars, "{name} on {title}: bars");
            assert_eq!(moving(machine, HILLS), hills, "{name} on {title}: hills");
        }
        assert!(moving(machine, SEA), "waves on {title}");
        step(machine, 1, &[Button::B]);
        step(machine, 4, &[]);
        assert!(
            moving(machine, BARS) && moving(machine, HILLS),
            "all on {title}"
        );
    }
}

#[test]
fn a_pause_holds_everything_until_start() {
    for target in Target::FLAT {
        let mut machine = copper(target);
        let machine = machine.as_mut();
        step(machine, STARTING, &[]);
        let title = target.title();
        step(machine, 1, &[Button::Start]);
        step(machine, 4, &[]);
        // The next hour would have come, and the light of another one.
        let before = machine.picture()[BARS.start * machine.size().0 as usize * 4..].to_vec();
        step(machine, 200, &[]);
        step(machine, 1, &[Button::A]);
        step(machine, 4, &[]);
        let after = &machine.picture()[BARS.start * machine.size().0 as usize * 4..];
        assert!(before == after, "it stands still on {title}");
        step(machine, 1, &[Button::Start]);
        step(machine, 4, &[]);
        assert!(
            moving(machine, BARS) && moving(machine, SEA),
            "it goes on on {title}"
        );
    }
}
