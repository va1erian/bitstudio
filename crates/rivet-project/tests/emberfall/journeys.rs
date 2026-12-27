//! Journeys are saved at the crystals and go on from the title, as a player does it.

use rivet_machine::Button;

use super::bot::{self, Area, Bot, Place};
use super::saves::{COPY, DATA, HEAD};
use super::{main_file, probed};

/// Where the party comes back at each crystal, and which way the crystal is from there.
const PLACES: [(Place, Button); 15] = [
    (Place(Area::House(1), 9, 8), Button::Right),
    (Place(Area::House(8), 9, 8), Button::Right),
    (Place(Area::GateRoad, 20, 12), Button::Right),
    (Place(Area::Mountains, 11, 20), Button::Right),
    (Place(Area::Castle, 3, 25), Button::Right),
    (Place(Area::Cave, 30, 12), Button::Left),
    (Place(Area::Lake, 18, 10), Button::Right),
    (Place(Area::OldShrine, 20, 10), Button::Right),
    (Place(Area::Parlour(17), 9, 8), Button::Right),
    (Place(Area::LampHouse, 5, 18), Button::Left),
    (Place(Area::House(26), 9, 8), Button::Right),
    (Place(Area::Mine, 25, 19), Button::Right),
    (Place(Area::Cabin(30), 9, 8), Button::Right),
    (Place(Area::Hearthrow, 24, 9), Button::Right),
    (Place(Area::TowerGallery, 13, 12), Button::Right),
];
/// A way out of each place, or on from there.
const WAYS: [(i32, i32); 15] = [
    (6, 10),
    (6, 10),
    (10, 9),
    // The bandit at the bridge bars the way down, early in the story.
    (14, 21),
    (14, 28),
    (31, 8),
    (13, 1),
    (8, 1),
    (6, 10),
    (8, 13),
    (6, 10),
    // The door of ice is shut, and the valve is in the other direction.
    (9, 33),
    (6, 10),
    (21, 8),
    (9, 14),
];

/// The game with a new journey that begins with a script instead of dice and prologue.
/// What the title does stays.
fn new_game(script: &str) -> Bot {
    let mut main = main_file();
    for (from, to) in [
        ("    make_party();", script),
        ("    prologue();", ""),
        ("    into_village();", ""),
    ] {
        assert!(main.contains(from));
        main = main.replacen(from, to, 1);
    }
    probed(main + include_str!("saves.rv"))
}

/// What a slot holds in both of its copies.
fn copies(memory: &[u8], slot: usize) -> [&[u8]; 2] {
    [0, 1].map(|copy| &memory[(slot * 2 + copy) * COPY + HEAD..][..DATA])
}

/// Saves at the crystal beside the party in the slot that is offered.
fn save(bot: &mut Bot, towards: Button) -> Vec<u8> {
    bot.tap(towards);
    bot.tap(Button::A);
    bot.go_on();
    bot.take_save().expect("the crystal saved")
}

/// Early in the story and late in it, with state that no new game has.
#[test]
fn a_journey_is_saved_and_goes_on_at_every_crystal() {
    for flags in ["", "for i in 0..flags.len() { flags[i] = true; }"] {
        for (at, ((place, towards), way)) in PLACES.into_iter().zip(WAYS).enumerate() {
            let mut bot = new_game(&format!(
                "mix(7); for i in 0..flags.len() {{ flags[i] = false; }} {flags} crystal = {at}; go_on();"
            ));
            bot.go_on();
            assert!(bot.is_at(place), "crystal {at}: {:?}", bot.state);
            save(&mut bot, towards);
            bot.reset();
            bot.go_on();
            assert!(bot.is_at(place), "back at {at}: {:?}", bot.state);
            assert!(bot.can_reach(way.0, way.1), "crystal {at}: no way on");
            // What came back is saved again, now in the slot's other copy.
            let memory = save(&mut bot, towards);
            let [first, second] = copies(&memory, 0);
            assert_eq!(first, second, "crystal {at}");
            assert_eq!(usize::from(first[0]), at);
        }
    }
}

/// From the crystal before the wyrm to the end of the first half.
#[test]
fn a_loaded_journey_can_be_played_to_the_flame() {
    let mut bot = new_game(
        "party.size = 3;
        for i in 0..15 { hero.stats[i] = 11; }
        for i in 0..3 { ready(i); hero.xp[i] = 1850; }
        set(Flag::MetCaptain); set(Flag::TrustWon); set(Flag::QuestGiven);
        set(Flag::BanditBeaten); set(Flag::GateOpen);
        crystal = 5; go_on();",
    );
    bot.go_on();
    save(&mut bot, Button::Left);
    bot.reset();
    bot.go_on();
    assert_eq!(bot.state.party, 3);
    bot.fight_at(bot::WYRM, bot::flag("WyrmBeaten"));
    bot.act_at(bot::BRAZIER, Button::Up);
    assert!(bot.has(bot::flag("FlameBack")), "the brazier is still cold");
}

/// A new game beside a saved one is offered an empty slot, and leaves the other alone
/// unless the player says otherwise.
#[test]
fn a_new_game_leaves_other_journeys_alone() {
    let mut bot = new_game("mix(7); crystal = 0; go_on();");
    bot.go_on();
    let before = save(&mut bot, Button::Right);
    bot.reset();
    choose_new_game(&mut bot);
    let after = save(&mut bot, Button::Right);
    assert_eq!(copies(&before, 0), copies(&after, 0));
    assert_eq!(copies(&after, 0)[0], copies(&after, 1)[0]);

    // In a third run, up to the first slot. With a no nothing is written.
    bot.reset();
    choose_new_game(&mut bot);
    bot.tap(Button::Right);
    let first_slot = [Button::A, Button::A, Button::Up, Button::Up, Button::A];
    press(&mut bot, &first_slot);
    press(&mut bot, &[Button::B]);
    assert_eq!(bot.take_save(), None, "it wrote without a yes");
    press(&mut bot, &first_slot);
    press(&mut bot, &[Button::A]);
    assert!(bot.take_save().is_some(), "it did not write after a yes");
    bot.go_on();
}

/// Waits for the title, and chooses its second line.
fn choose_new_game(bot: &mut Bot) {
    press(bot, &[Button::B, Button::Down, Button::A]);
    bot.go_on();
}

/// Presses buttons with a pause before each, in which a question can be typed.
fn press(bot: &mut Bot, buttons: &[Button]) {
    for button in buttons {
        bot.wait(150);
        bot.tap(*button);
    }
    bot.wait(150);
}
