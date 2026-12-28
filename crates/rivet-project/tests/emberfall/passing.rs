//! Chapter 9 can be played to the end of the walk, whether the party was good to people before
//! or not, and whoever stays on which floor.

use rivet_machine::Button;

use super::bot::{Area, Bot, Place, flag};
use super::chapter;
use super::hearthrow::{cross_the_ice, numbers};
use super::story::Port;

pub const BEFORE_VAIL: Place = Place(Area::Hearthrow, 18, 24);
const WINCH: Place = Place(Area::Tower, 16, 46);
const GATE: Place = Place(Area::GateRoad, 9, 9);

/// Where each keeper is, from where the party comes, and the flag of whoever has a light.
const CITIES: [(&str, Place, &str); 6] = [
    (
        "Area::Haven, 15, 24",
        Place(Area::Haven, 17, 13),
        "OonaComes",
    ),
    (
        "Area::Brightholm, 19, 45",
        Place(Area::Brightholm, 22, 15),
        "OrsolaComes",
    ),
    (
        "Area::Oster, 19, 38",
        Place(Area::Oster, 8, 19),
        "GrellComes",
    ),
    (
        "Area::LowHarbour, 13, 6",
        Place(Area::LowHarbour, 33, 13),
        "HarbourComes",
    ),
    (
        "Area::Castle, 14, 28",
        Place(Area::Castle, 14, 7),
        "AldricComes",
    ),
    (
        "Area::Mountains, 22, 42",
        Place(Area::Mountains, 16, 21),
        "HalvardComes",
    ),
];

/// The same as a journey: where one has to sail before, whoever is at home first.
pub const KEEPERS: [(Option<Port>, Place, &str); 6] = [
    (None, CITIES[4].1, CITIES[4].2),
    (None, CITIES[5].1, CITIES[5].2),
    (Some(Port::Frostmark), CITIES[0].1, CITIES[0].2),
    (Some(Port::Brightholm), CITIES[1].1, CITIES[1].2),
    (Some(Port::Oster), CITIES[2].1, CITIES[2].2),
    (Some(Port::LowHarbour), CITIES[3].1, CITIES[3].2),
];

/// Whoever has settled everything, and has been good to every city.
const KIND: &str =
    "set(Flag::BoyDry); set(Flag::LightLower); set(Flag::EngineLow); set(Flag::WallTold);
    set(Flag::WaitedAtDoor); set(Flag::ReceiptsTorn);
    for debt in Debt { owed[debt] = Owed::Paid; }";
/// Whoever took the other way each time, and owes everybody.
const UNKIND: &str = "for debt in Debt { owed[debt] = Owed::Open; } party.gold = 0;";

/// The morning after the Long Night. What was decided before is left to `before`.
fn that_morning(before: &str) -> Bot {
    let mut bot = chapter(&format!(
        "for i in 0..3 {{ hero.xp[i] = 20000; hero.weapon[i] = Item::OldIce; hero.armor[i] = Item::WhiteCoat; }}
        for flag in 0..flags.len() {{ flags[flag] = flag < Flag::OonaComes as i16; }}
        flags[Flag::Never as i16] = false; flags[Flag::ReceiptsTorn as i16] = false; flags[Flag::EngineLow as i16] = false;
        flags[Flag::LightLower as i16] = false; flags[Flag::WallTold as i16] = false; flags[Flag::WaitedAtDoor as i16] = false;
        receipts = 0; chapter = 9; {before}"
    ));
    bot.go_on();
    bot.train();
    bot
}

fn passes(bot: &Bot, name: &str) {
    assert!(bot.has(flag(name)), "{name}: {:?}", bot.state);
}

/// Every city can be the first, and nobody is out of reach.
#[test]
fn a_light_can_be_passed_on_in_every_city() {
    for before in [KIND, UNKIND] {
        for (from, place, comes) in CITIES {
            let mut bot = that_morning(&format!("{before} warp({from}, Dir::Up);"));
            bot.act_at(place, Button::Up);
            passes(&bot, comes);
        }
    }
}

/// Up the tower. The first name of the list stays on each floor, who is seldom the best.
fn climb(bot: &mut Bot) {
    while bot.state.area != Area::TowerGallery {
        bot.train();
        // Whoever was carried down begins at the first floor again.
        match bot.state.area {
            Area::Tower if bot.cell().1 <= 15 => bot.visit(Place(Area::TowerGallery, 9, 13)),
            Area::Tower if (68..80).contains(&bot.cell().1) => cross_the_ice(bot),
            Area::Tower if (64..68).contains(&bot.cell().1) => bot.visit(Place(Area::Tower, 4, 63)),
            Area::Tower if (48..64).contains(&bot.cell().1) => {
                bot.visit(Place(Area::Tower, 15, 47))
            }
            Area::Tower if (42..48).contains(&bot.cell().1) => bot.act_at(WINCH, Button::Up),
            Area::Tower if (32..42).contains(&bot.cell().1) => bot.visit(Place(Area::Tower, 4, 31)),
            Area::Tower if bot.cell().1 < 32 => bot.visit(Place(Area::Tower, 15, 15)),
            _ => bot.visit(Place(Area::Tower, 15, 79)),
        }
    }
    bot.visit(Place(Area::TowerGallery, 9, 3));
    bot.tap(Button::Up);
}

/// From the boats to the last picture, and behind it.
fn to_the_end(before: &str) {
    let mut bot = that_morning(&format!(
        "{before} for keeper in Keeper {{ if keeper != Keeper::Vail {{ set(KEEPER_COMES[keeper]); }} }} go_ashore_in_the_north();"
    ));
    passes(&bot, "LetterRegretted");
    bot.act_at(BEFORE_VAIL, Button::Right);
    passes(&bot, "VailComes");
    up_the_tower(&mut bot);
    walk_to_the_end(&mut bot);
}

/// Whoever falls up there is carried down, and what is done stays done.
pub fn up_the_tower(bot: &mut Bot) {
    while !bot.has(flag("StarHome")) {
        climb(bot);
        while bot.state.area != Area::Hearthrow && !bot.has(flag("StarHome")) {
            bot.wait(30);
            bot.go_on();
        }
    }
}

/// From the bed at Hilde's to the gate, and behind the last picture.
pub fn walk_to_the_end(bot: &mut Bot) {
    bot.go_on();
    assert_eq!(bot.state.area, Area::House(1), "nobody wakes up at Hilde's");
    bot.act_at(GATE, Button::Right);
    assert!(bot.is_at(GATE), "the walk does not go on: {:?}", bot.state);
}

#[test]
fn whoever_was_good_to_everybody_comes_home() {
    to_the_end(KIND);
}

#[test]
fn whoever_was_good_to_nobody_comes_home() {
    to_the_end(UNKIND);
}

/// What a script logs in chapter 9, while the player says yes to everything, or no.
fn told(area: &str, script: &str, button: Button) -> i32 {
    let script = format!(
        "party.size = 3; ready(2); lights_on(); chapter = 9; set(Flag::Relit); set(Flag::DoorOpened);
        enter_area({area}, Dir::Up); wait(2); {script}"
    );
    numbers(&script, 1, button)[0]
}

/// Whoever keeps their light for now is not told off, and can come back.
#[test]
fn nobody_has_to_pass_a_light_on_at_once() {
    let all_six = "for keeper in Keeper { if keeper != Keeper::Vail { set(KEEPER_COMES[keeper]); } } set(Flag::LetterRegretted);";
    for (area, before, passing, comes) in [
        ("Area::Haven, 17, 13", "", "oona()", "OonaComes"),
        (
            "Area::Brightholm, 22, 15",
            "",
            "orsola_in_the_square()",
            "OrsolaComes",
        ),
        (
            "Area::Oster, 8, 19",
            "",
            "grell_at_the_furnace()",
            "GrellComes",
        ),
        (
            "Area::LowHarbour, 33, 13",
            "",
            "madam_at_the_wall()",
            "HarbourComes",
        ),
        (
            "Area::Castle, 14, 7",
            "",
            "king_and_the_way_north()",
            "AldricComes",
        ),
        ("Area::Mountains, 16, 21", "", "halvard()", "HalvardComes"),
        (
            "Area::Hearthrow, 18, 24",
            all_six,
            "vail_at_the_brazier()",
            "VailComes",
        ),
    ] {
        let script = format!("{before} {passing}; log(is(Flag::{comes}) as i32);");
        assert_eq!(told(area, &script, Button::B), 0, "{comes}");
        assert_eq!(told(area, &script, Button::A), 1, "{comes}");
    }
}

/// To whoever is at home on a floor it opens by itself, and nobody holds too many.
#[test]
fn each_floor_has_somebody_who_is_at_home_there() {
    let script = "let mut free = 0;
        for floor in 0..TOWER_FLOORS { if can_stay(FITS[floor]) { free += 1; } stays[floor] = FITS[floor] as i16 + 1; }
        for floor in 0..TOWER_FLOORS { if floor_is_lit(floor) && !can_stay(FITS[floor]) { free += 10; } }
        log(free as i32);";
    assert_eq!(told("Area::Hearthrow, 18, 24", script, Button::A), 66);
}
