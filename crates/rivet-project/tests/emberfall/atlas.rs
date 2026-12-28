//! The map of the world: it is looked at from the notebook, and chosen from at a crystal.

use rivet_machine::Button;

use super::bot::{Area, Bot, Place};
use super::{chapter, main_file, probed};

const GATE_CRYSTAL: Place = Place(Area::GateRoad, 20, 12);

/// A party in chapter 3 beside the crystal at the gate road, which has met these others.
fn beside_the_crystal(met: &[u32]) -> Bot {
    let met: u32 = met.iter().map(|number| 1 << number).sum();
    let mut bot = chapter(&format!(
        "chapter = 3; crystals_met = {met}; enter_area(Area::GateRoad, 20, 12, Dir::Right);"
    ));
    bot.go_on();
    assert!(bot.is_at(GATE_CRYSTAL));
    bot
}

/// Looks at the crystal, goes some lines down, and accepts whatever comes.
fn ask_for(bot: &mut Bot, line: usize) {
    bot.tap(Button::Right);
    bot.tap(Button::A);
    for _ in 0..line {
        bot.tap(Button::Down);
    }
    bot.go_on();
}

#[test]
fn crystals_know_each_other_from_chapter_3_on() {
    let mut bot = beside_the_crystal(&[4]);
    ask_for(&mut bot, 1);
    assert!(bot.is_at(Place(Area::Castle, 3, 25)), "{:?}", bot.state);
}

/// Those beyond the sea are not offered, so the crystal only saves.
#[test]
fn no_crystal_reaches_over_the_sea() {
    let mut bot = beside_the_crystal(&[1, 6]);
    ask_for(&mut bot, 1);
    assert!(bot.is_at(GATE_CRYSTAL));
}

/// With C on the page of the notebook, and back to where one was.
#[test]
fn the_notebook_shows_the_map() {
    let mut bot = beside_the_crystal(&[]);
    for button in [
        Button::Start,
        Button::Down,
        Button::Down,
        Button::Down,
        Button::A,
    ] {
        bot.tap(button);
        bot.wait(20);
    }
    assert_eq!(bot.view(), 0, "the menu is open");
    bot.tap(Button::C);
    bot.wait(60);
    assert_eq!(bot.view(), 3, "the map is open");
    bot.tap(Button::B);
    bot.wait(60);
    assert_eq!(bot.view(), 0, "the menu is back");
    for _ in 0..3 {
        bot.tap(Button::B);
        bot.wait(20);
    }
    bot.go_on();
    assert!(bot.is_at(GATE_CRYSTAL));
}

/// A Super Nintendo shows only the middle of the painting.
#[test]
fn every_area_has_a_place_on_every_screen() {
    let check = "fn opening() {
        let mut lost = 0;
        for area in Area {
            let house = area == Area::House;
            if !house && (ATLAS_X[area] < 40 || ATLAS_X[area] > 280 || ATLAS_Y[area] < 8 || ATLAS_Y[area] > 216) { lost += 1; }
            if !house && AREA_NAMES[area].len() == 0 { lost += 1; }
        }
        party.size = 2; ready(0); ready(1);
        party.gold = lost as i32;
        enter_area(Area::Village, 21 + lost, 17, Dir::Up); lights_on();
    }
    fn first_opening() {";
    let mut bot = probed(main_file().replace("fn opening() {", check));
    bot.go_on();
    assert!(bot.is_at(Place(Area::Village, 21, 17)), "some are lost");
}
