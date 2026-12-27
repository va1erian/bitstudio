//! The side stories of the first two chapters: debts that are made and paid, trials that
//! go well or badly, and ways that need no fight.

use rivet_machine::{Button, Pad};
use rivet_project::Target;

use super::bot::{self, Bot};
use super::{main_file, opens_with, probed};

// Flags of these chapters by their place in `Flag`, in `src/actions.rv`.
const GATE_TRIED: usize = 55;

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

#[test]
fn small_debts_are_made_and_paid() {
    let told = numbers(
        "greta_and_the_apple(); log(owes(Debt::Apple) as i32); log(party.gold as i32);
        greta_and_the_apple(); log(has_paid(Debt::Apple) as i32); log(party.gold as i32);
        owe(Debt::Soup); log(olaf_and_the_soup() as i32); log(olaf_and_the_soup() as i32);
        hermit_gets_soup(); log(has_paid(Debt::Soup) as i32);
        painter(); log(owes(Debt::Painter) as i32);
        set(Flag::FlameBack); painter(); log(has_paid(Debt::Painter) as i32);
        log(party.gold as i32);",
        10,
    );
    assert_eq!(told, [1, 30, 1, 28, 1, 0, 1, 1, 1, 88]);
}

/// A trial that fails takes the story another way, and never stops it.
#[test]
fn trials_go_on_either_way() {
    for (value, flag) in [(18, "FishRead"), (3, "FishGuessed")] {
        let skill = [all_have("Mind", value), all_have("Agility", value)].concat();
        let told = numbers(
            &format!(
                "{skill} per_and_the_fish(); look_up_the_fish(); log(is(Flag::{flag}) as i32);
                per_and_the_fish(); log(has_paid(Debt::Fish) as i32);
                odo_and_the_flag(); log(has_paid(Debt::Flag) as i32); log(bag[Item::Bomb] as i32);"
            ),
            4,
        );
        assert_eq!(told, [1, 1, 1, i32::from(value == 18)], "with {value}");
    }
}

/// Ysra's lesson costs nothing, whatever happens in it.
#[test]
fn the_lesson_leaves_the_party_as_it_was() {
    let told = numbers(
        "hero.hp[0] = 9; hero.mp[1] = 3; bag[Item::Herb] = 2; embers.next = -2; lesson();
        log(hero.hp[0] as i32); log(hero.mp[1] as i32); log(bag[Item::Herb] as i32);
        log(party.gold as i32); log(hero.xp[0]); log(embers.next as i32);",
        6,
    );
    assert_eq!(told, [9, 3, 2, 30, 0, -2]);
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
    assert!(bot.has(bot::SENTRY_BEATEN), "'carrot' is worth nothing");
    assert!(bot.can_reach(18, 12), "the way into the camp is barred");
}

/// The gate of the cave opens without its key.
#[test]
fn a_strong_hero_lifts_the_gate() {
    let might = all_have("Might", 18);
    let mut bot = weak_party(&format!("{might} enter_area(Area::Cave, 24, 19, Dir::Up);"));
    bot.act_at(bot::GATE, Button::Up);
    assert!(bot.has(GATE_TRIED) && bot.has(bot::GATE_OPEN));
    assert!(!bot.has(bot::CHEST_KEY));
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
    assert!(bot.has(bot::HAS_BOAT), "the king kept his boat");
    assert_eq!(bot.state.party, 3);
    assert_eq!(bot.state.level, 5, "Finn has the lowest level of them");
}
