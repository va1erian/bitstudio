//! That a pause names the button that leaves the race as the pad of each console does. What
//! else a pause does has tests in Rivet, which run on the PC.

use super::*;

/// Makes a pause dark if its second line begins with a Y. The flat consoles have no log.
const SPY: &str = "system spy if mode == Mode::Rest {
    let first = front.get((view.x >> 3) - 4, drawn.row + LEAVE_ROW);
    screen.fade(if first == letter(\"Y\".at(0)) { 0 } else { 15 });
}";

#[test]
fn a_pause_names_a_button_that_is_there() {
    let copy = with_spy("rally-rest", SPY);
    for target in Target::FLAT {
        let mut machine = until_the_race(start(&copy, target), Pad(Button::Start as u32));
        for _ in 0..STARTING {
            step(&mut *machine, Pad(0));
        }
        let title = target.title();
        assert!(!is_dark(&*machine), "a race on {title}");
        step(&mut *machine, Pad(Button::Start as u32));
        for _ in 0..10 {
            step(&mut *machine, Pad(0));
        }
        // Its Y is where the others have C.
        assert_eq!(is_dark(&*machine), target == Target::Snes, "{title}");
    }
}
