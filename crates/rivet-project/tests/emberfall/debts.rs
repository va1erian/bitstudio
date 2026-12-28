//! The side stories of the first two chapters: debts that are made and paid, trials that
//! go well or badly, and ways that need no fight.

use rivet_machine::{Button, Pad};
use rivet_project::Target;

use super::bot::{self, Bot};
use super::{main_file, opens_with, probed};

/// The numbers a script logs, while the player says yes to everything.
pub fn numbers(script: &str, wanted: usize) -> Vec<i32> {
    let opening = format!("enter_area(Area::Village, 21, 17, Dir::Up); lights_on(); {script}");
    let mut pc = opens_with(Target::Pc, &opening, "");
    let mut told = Vec::new();
    for frame in 0..30_000 {
        let mut pad = Pad(0);
        pad.set(Button::A, frame % 8 < 3);
        pc.step_unseen([pad, Pad(0)]).expect("it runs");
        let lines = pc.take_log().into_iter();
        told.extend(lines.map(|line| line.parse::<i32>().expect("a number")));
        if told.len() >= wanted {
            return told;
        }
    }
    panic!("the story stands still after {told:?}");
}

/// A script that sets one stat of both heroes: 18 is as good as they get, 3 never helps.
fn all_have(stat: &str, value: i16) -> String {
    format!("for who in 0..2 {{ hero.stats[who * STATS + Stat::{stat} as i16] = {value}; }}")
}

/// The game with a party of two that could win no fight.
fn weak_party(opening: &str) -> Bot {
    let opening = format!(
        "fn opening() {{
            party.size = 2;
            for i in 0..15 {{ hero.stats[i] = 3; }}
            ready(0);
            ready(1);
            {opening}
            lights_on();
        }}
        fn first_opening() {{"
    );
    probed(main_file().replace("fn opening() {", &opening))
}

/// Nobody says what the password is not, and with it the sentries step aside.
#[test]
fn whoever_listens_to_nobody_needs_no_fight() {
    let mut bot = weak_party("listen_to_nobody(); enter_area(Area::Mountains, 18, 15, Dir::Up);");
    bot.act_at(bot::SENTRIES, Button::Up);
    assert!(
        bot.has(bot::flag("SentryBeaten")),
        "'carrot' is worth nothing"
    );
    assert!(bot.can_reach(18, 12), "the way into the camp is barred");
}

/// The gate of the cave opens without its key.
#[test]
fn a_strong_hero_lifts_the_gate() {
    let might = all_have("Might", 18);
    let mut bot = weak_party(&format!("{might} enter_area(Area::Cave, 24, 19, Dir::Up);"));
    bot.act_at(bot::GATE, Button::Up);
    assert!(bot.has(bot::flag("GateTried")) && bot.has(bot::flag("GateOpen")));
    assert!(!bot.has(bot::flag("ChestKey")));
    assert!(bot.can_reach(24, 17), "the gate still stands");
}

/// A party of two that never met Finn gets a third, who is as experienced as they are.
#[test]
fn the_king_sends_for_a_third() {
    let mut bot = weak_party(
        "hero.level[0] = 5; hero.level[1] = 5;
        set(Flag::MetCaptain); set(Flag::TrustWon); set(Flag::QuestGiven);
        set(Flag::FlameBack); set(Flag::NewsHeard);
        enter_area(Area::Castle, 14, 8, Dir::Up);",
    );
    bot.go_on();
    assert_eq!(bot.state.party, 2);
    bot.act_at(bot::KING, Button::Up);
    assert!(bot.has(bot::flag("HasBoat")), "the king kept his boat");
    assert_eq!(bot.state.party, 3);
    assert_eq!(bot.state.level, 5, "Finn has the lowest level of them");
}
