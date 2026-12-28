//! The player who does what nobody had in mind: runs away, turns back, asks too early.

use rivet_machine::Button;

use super::bot::{Area, Bot, Place};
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
        for keeper in Keeper { if keeper != Keeper::Vail { set(KEEPER_COMES[keeper]); } }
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

/// At the door of the inn, where a script begins so many pixels before the end of each step.
fn at_the_inn(script: &str, left: u8) -> Bot {
    let mut bot = chapter(&format!(
        "chapter = 5; warp(Area::Village, HOUSE_X[1], HOUSE_Y[1], Dir::Up); lights_on(); }}
        system interrupt if view == View::Explore && here == Area::Village && !script.running {{
            if leader[Walk].left == {left} {{ run({script}); }}
        }}
        fn dozes() {{ wait(40); }}
        fn is_carried_away() {{ warp(Area::GateRoad, 23, 12, Dir::Up); }}
        fn afterwards() {{"
    ));
    bot.go_on();
    bot
}

/// A light may find somebody in the middle of their step onto a way.
#[test]
fn whoever_is_stopped_on_the_way_still_gets_there() {
    for left in [12, 6, 4] {
        let mut bot = at_the_inn("dozes", left);
        bot.tap(Button::Up);
        for _ in 0..20 {
            bot.go_on();
        }
        assert_eq!(bot.state.area, Area::House(1), "stopped at {left}");
    }
}

#[test]
fn whoever_is_carried_away_from_a_step_does_not_end_it_elsewhere() {
    for left in [12, 6, 4] {
        let mut bot = at_the_inn("is_carried_away", left);
        bot.tap(Button::Up);
        for _ in 0..20 {
            bot.go_on();
        }
        assert_eq!(bot.state.area, Area::GateRoad, "carried off at {left}");
        assert_eq!(bot.cell(), (23, 12));
    }
}

/// The boat has just brought them home, and lies beside them when all fires are out.
#[test]
fn nobody_sails_in_the_long_night() {
    for lantern in ["", "set(Flag::PageTorn); lantern = LANTERN_FULL;"] {
        let mut bot = chapter(&format!(
            "chapter = 8; set(Flag::HasBoat); set(Flag::SeenFrostmark); set(Flag::FiresOut);
            {lantern} warp(Area::Landing, 16, 19, Dir::Right);"
        ));
        bot.act_at(Place(Area::Landing, 16, 19), Button::Right);
        assert!(bot.is_at(Place(Area::Landing, 16, 19)));
        assert!(bot.frames() < 2000, "they were away for a while");
    }
}
