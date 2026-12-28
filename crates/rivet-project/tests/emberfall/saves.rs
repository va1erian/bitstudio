//! What Emberfall saves comes back, and a save that makes no sense does no harm.

use rivet_machine::{Button, Machine, Pad};
use rivet_project::Target;

use super::bot::Bot;
use super::{game, main_file, probed};

const MIX: &str = include_str!("saves.rv");
const MACHINES: [Target; 3] = [Target::Pc, Target::MegaDrive, Target::Snes];

/// A slot has two copies of this size, each with a head and then the data.
pub const COPY: usize = 1360;
pub const HEAD: usize = 8;
/// What Emberfall saves. When this changes, `SAVE_VERSION` has to, too, unless what is new comes
/// last and does without: see `record_options`.
pub const DATA: usize = 324;

/// The game with only this for an opening.
fn opening(script: &str) -> String {
    let opening = format!("fn opening() {{ {script} }} fn first_opening() {{");
    main_file().replace("fn opening() {", &opening) + MIX
}

fn step(machine: &mut dyn Machine, frames: u32) {
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
    }
}

/// What the game logs in its first frames on the PC.
fn told(script: &str) -> Vec<i32> {
    let mut pc = game(Target::Pc, opening(script));
    step(pc.as_mut(), 10);
    let lines = pc.take_log();
    lines.iter().map(|line| line.parse().unwrap()).collect()
}

#[test]
fn everything_that_is_saved_comes_back() {
    let wanted = told("mix(7); tell_all();");
    let new = told("mix(0); tell_all();");
    assert_eq!(wanted.len(), 437);
    let found = told(
        "mix(7); log(keep(1, 4) as i32); mix(0); log(recall(1) as i32); log(crystal as i32); tell_all();",
    );
    assert_eq!(found[..3], [1, 1, 4]);
    assert_eq!(found[3..], wanted);
    // The two states differ in all but the flags that are not set in either.
    let same = wanted.iter().zip(&new).filter(|(a, b)| a == b).count();
    assert_eq!(same, 200 - 68);
    // Without a saved game nothing changes.
    let empty = told("mix(7); log(recall(0) as i32); tell_all();");
    assert_eq!(empty[0], 0);
    assert_eq!(empty[1..], wanted);
}

/// Crystals do not heal: whoever fell before the party ran away stays down.
#[test]
fn a_fallen_hero_stays_fallen() {
    let found = told(
        "mix(7); hero.hp[1] = 0; keep(1, 4); log(hero.hp[1] as i32);
        hero.hp[1] = 5; recall(1); log(hero.hp[1] as i32); log(hero.hp[0] as i32);",
    );
    assert_eq!(found, [0, 0, 207]);
}

/// One run saves, and the next loads that and saves it again in another slot.
#[test]
fn every_machine_saves_and_loads_the_same() {
    let script = "if recall(0) { keep(1, crystal); } else { mix(7); keep(0, 4); } wait(30000);";
    let slots = MACHINES.map(|target| {
        let name = target.title();
        let mut machine = game(target, opening(script));
        step(machine.as_mut(), 120);
        machine.reset();
        machine.take_save().expect("it saved");
        step(machine.as_mut(), 120);
        machine.reset();
        let saved = machine.take_save().expect("it saved again");
        let data = |slot: usize| saved[slot * 2 * COPY + HEAD..][..DATA].to_vec();
        assert!(
            data(0).iter().any(|byte| *byte != 0 && *byte != 255),
            "{name}"
        );
        // What memory holds after the data is not ours, so its length comes first.
        let length = |slot: usize| {
            let at = slot * 2 * COPY + 6;
            usize::from(u16::from_le_bytes([saved[at], saved[at + 1]]))
        };
        let (first, second) = (length(0), length(1));
        assert_eq!(first, second, "{name}");
        assert_eq!(first, DATA, "{name}");
        assert_eq!(data(0), data(1), "{name}");
        data(0)
    });
    assert_eq!(slots[0], slots[1], "the Mega Drive");
    assert_eq!(slots[0], slots[2], "the Super Nintendo");
}

#[test]
fn whatever_can_be_worn_can_be_saved() {
    let found = told(
        "for item in Item {
            if ITEM_KIND[item] == Kind::Weapon { log(weapon_of(item as u8) as i32 - item as i32); }
            if ITEM_KIND[item] == Kind::Armor { log(armor_of(item as u8) as i32 - item as i32); }
        }",
    );
    assert_eq!(found, [0; 16]);
}

/// Bytes that a save may be full of: all 0, all 1, and the ends of an `i16`, on both
/// of its places; and a save that ends too early.
const NONSENSE: [&str; 7] = [
    "0, 0, 1000",
    "255, 255, 1000",
    "255, 127, 1000",
    "127, 255, 1000",
    "0, 128, 1000",
    "128, 0, 1000",
    "255, 255, 3",
];

#[test]
fn nonsense_is_brought_within_bounds() {
    for bytes in NONSENSE {
        let found = told(&format!(
            "nonsense({bytes}); log(recall(0) as i32); tell_bounds();"
        ));
        assert_eq!(found, [1, 1], "{bytes}");
    }
}

/// Looks at every page of the menu, for each hero, and leaves it.
fn read_menu(bot: &mut Bot) {
    for page in 0..6 {
        bot.tap(Button::Start);
        for _ in 0..page {
            bot.tap(Button::Down);
        }
        for button in [Button::A, Button::A, Button::Down, Button::A] {
            bot.tap(button);
        }
        for _ in 0..8 {
            bot.tap(Button::B);
        }
        bot.go_on();
    }
}

/// The PC fails on a wrong index.
#[test]
fn a_journey_of_nonsense_can_be_walked() {
    for bytes in NONSENSE {
        let script = format!("nonsense({bytes}); recall(0); lights_on(); go_on();");
        let mut bot = probed(opening(&script));
        bot.go_on();
        let before = bot.cell();
        // Below every crystal's side there is room.
        bot.tap(Button::Down);
        bot.go_on();
        assert_ne!(bot.cell(), before, "{bytes}: nobody walks");
        read_menu(&mut bot);
    }
}

#[test]
fn a_party_of_nonsense_can_fight() {
    for bytes in NONSENSE {
        let script = format!(
            "nonsense({bytes}); recall(0); lights_on();
            enter_area(Area::GateRoad, 25, 18, Dir::Down); battle(Group::Meadow);"
        );
        let mut bot = probed(opening(&script));
        bot.go_on();
    }
}

/// An older version of the game and a torn save are no journeys, and leave the others alone.
#[test]
fn only_whole_journeys_of_this_version_are_offered() {
    let script = "if save.found(0, SAVE_VERSION) {
            for slot in 0..SLOT_LINES { log(is_used(slot) as i32); log(recall(slot as u8) as i32); log(crystal as i32); }
            log(first_slot(true) as i32); log(first_slot(false) as i32);
        } else {
            mix(7); keep(0, 4); keep(2, 6);
            save.begin(1, SAVE_VERSION - 1); record(); save.end();
        }
        wait(30000);";
    for target in MACHINES {
        let mut machine = game(target, opening(script));
        step(machine.as_mut(), 200);
        let mut saved = machine.take_save().expect("it saved");
        for copy in [4, 5] {
            saved[copy * COPY + HEAD + 40] ^= 0x55;
        }
        machine.insert_save(&saved);
        machine.reset();
        machine.take_log();
        step(machine.as_mut(), 200);
        // The consoles say nothing: it is enough that they go on.
        if target == Target::Pc {
            let lines = machine.take_log();
            assert_eq!(
                lines,
                ["1", "1", "4", "0", "0", "4", "0", "0", "4", "0", "1"]
            );
        }
    }
}
