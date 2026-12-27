//! Pictures of fights are not painted below the panel. Something covers that place until the
//! picture is dark.

use std::ops::Range;

use rivet_machine::{Button, Machine, Pad};
use rivet_project::Target;

use super::opens_with;

/// The lines of the picture above the panel, and those in the middle of it.
const ABOVE: Range<usize> = 32..144;
const PANEL: Range<usize> = 168..208;
/// The columns in the middle of the panel, from the left side of a picture 256 pixels wide.
const COLUMNS: Range<usize> = 72..184;
/// The brightest that a picture is which counts as dark.
const DARK: u8 = 96;

fn brightest(machine: &dyn Machine, lines: Range<usize>) -> u8 {
    let width = machine.size().0 as usize;
    let left = (width - 256) / 2;
    let picture = machine.picture();
    let rows =
        lines.map(|y| &picture[(y * width + left) * 4..][COLUMNS.start * 4..COLUMNS.end * 4]);
    let colours = rows.flat_map(|row| row.chunks(4)).flat_map(|dot| &dot[..3]);
    colours.copied().max().expect("a picture")
}

/// Goes on with A until the fight is won and left.
fn is_covered(target: Target, group: &str) {
    let opening = format!(
        "party.size = 3; ready(2); hero.xp[0] = 3000;
        set(Flag::FlameBack);
        enter_area(Area::Village, SQUARE_X, SQUARE_Y, Dir::Down);
        begin_fight(Group::{group});
        for i in 0..foes.size {{ foes.hp[i] = 1; }}
        enter_battle(Group::{group});
        while is_going_on() {{ give_orders(); play_round(); }}
        spoils();
        leave_battle();
        // This is how the test knows that it is over.
        fade_out();
        wait(30000);"
    );
    let mut machine = opens_with(target, &opening, "");
    let mut seen = false;
    for frame in 0..4000 {
        let mut pad = Pad(0);
        pad.set(Button::A, frame % 16 < 3);
        machine.step([pad, Pad(0)]).expect("it runs");
        let above = brightest(machine.as_ref(), ABOVE);
        seen |= above >= DARK;
        assert!(
            above < DARK || brightest(machine.as_ref(), PANEL) > 0,
            "{} {group}: nothing covers the hole in frame {frame}",
            target.title()
        );
    }
    let over = brightest(machine.as_ref(), ABOVE) < DARK;
    assert!(
        seen && over,
        "{} {group}: the fight never ends",
        target.title()
    );
}

#[test]
fn nobody_sees_what_is_not_painted() {
    for target in Target::FLAT {
        is_covered(target, "Tundra");
    }
}
