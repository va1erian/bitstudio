//! Jorun's son is brought in from the dark by the two bells of Saltmere.

use rivet_machine::Button;

use super::bot::{self, Bot};
use super::chapter;

/// The party beside Jorun, who has just asked it to ring.
fn at_the_bells() -> Bot {
    let mut bot = chapter(
        "chapter = 3; set(Flag::HasBoat); set(Flag::SeenFrostmark); set(Flag::MetKeeper);
        enter_area(Area::Haven, 9, 13, Dir::Left); lights_on(); ring_him_in(); roll_up();",
    );
    while bot.view() != 4 {
        bot.wait(1);
    }
    bot.wait(80);
    bot
}

/// Whoever rings nothing, or only one bell, loses nobody and gets nobody home.
#[test]
fn nobody_drowns() {
    for button in [None, Some(Button::Left), Some(Button::Right)] {
        let mut bot = at_the_bells();
        for _ in 0..300 {
            match button {
                Some(button) => bot.tap(button),
                None => bot.wait(8),
            }
            let (x, y) = bot.state.boat;
            assert!((90..230).contains(&x) && (10..185).contains(&y), "{x} {y}");
        }
        assert_eq!(bot.view(), 4, "he came in with {button:?}");
    }
}

/// Between the rocks he comes in, in less than two minutes.
#[test]
fn he_hears_both_bells() {
    let mut bot = at_the_bells();
    let before = bot.frames();
    bot.go_on();
    let seconds = (bot.frames() - before) / 60;
    assert!((20..120).contains(&seconds), "{seconds} seconds");
    assert!(bot.is_at(bot::JORUN));
}
