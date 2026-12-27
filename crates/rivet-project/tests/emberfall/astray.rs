//! The player who does what nobody had in mind: runs away, turns back, asks too early.

use rivet_machine::Button;

use super::chapter;

/// `View::Fight`.
const FIGHT: i32 = 2;

/// Whoever stays at the bell when that did not work, and the party has run away: below the
/// first floor there is nowhere to go back to, and the tower is no place without them.
#[test]
fn the_first_floor_is_held_before_anybody_goes_on() {
    // Nobody can pull the rope, but all of them can run.
    let mut bot = chapter(
        "chapter = 9;
        for i in 0..3 {
            hero.stats[i * STATS + Stat::Might as i16] = 1;
            hero.stats[i * STATS + Stat::Agility as i16] = 18;
            hero.most_hp[i] = 900;
            hero.hp[i] = 900;
        }
        for i in 0..OTHER_CITIES { set(KEEPER_COMES[i]); }
        set(Flag::LetterRegretted); set(Flag::VailComes); set(Flag::TowerSeen);
        warp(Area::Tower, 9, 93, Dir::Up);",
    );
    let mut ran = false;
    let holder = |bot: &super::bot::Bot| bot.ground(13, 90) == 0;
    while bot.view() != FIGHT {
        bot.tap(Button::Down);
        bot.tap(Button::A);
        assert!(bot.frames() < 20_000, "nobody has heard it");
    }
    while !bot.is_free() {
        if bot.view() == FIGHT && !ran {
            // Up from the first order is the last: to run.
            bot.tap(Button::Up);
        } else if bot.view() != FIGHT {
            ran = true;
        }
        bot.tap(Button::A);
    }
    assert!(ran && holder(&bot), "nobody holds the first floor");
}
