//! Chapter 7 can be played to its end: over the sea to Hearthrow, up the tower in the dark, past
//! Mister Vail, and to who waits behind his door.

use std::collections::{HashSet, VecDeque};

use rivet_machine::{Button, Pad};
use rivet_project::Target;

use super::bot::{Area, Bot, Place, RUDDER, flag};
use super::{chapter, is_dark, opens_with};

pub const PLANK: Place = Place(Area::LowHarbour, 13, 4);
pub const TACE: Place = Place(Area::Hearthrow, 30, 19);
const GATE: Place = Place(Area::Hearthrow, 21, 8);
pub const TABLE: Place = Place(Area::Hearthrow, 15, 21);
const FOOT_OF_THE_ICE: Place = Place(Area::Tower, 15, 78);
const HEAD_OF_THE_ICE: (i32, i32) = (4, 67);
pub const MIRROR: Place = Place(Area::Tower, 7, 57);
pub const WINCH_BELOW: Place = Place(Area::Tower, 16, 46);
pub const TO_THE_BEDS: Place = Place(Area::Tower, 4, 31);
const BEFORE_THE_HALL: Place = Place(Area::Tower, 15, 19);
pub const VAIL: Place = Place(Area::TowerGallery, 9, 5);

const EIRA: Place = Place(Area::TowerTop, 4, 10);

const STEPS: [(i32, i32, Button); 4] = [
    (0, -1, Button::Up),
    (0, 1, Button::Down),
    (-1, 0, Button::Left),
    (1, 0, Button::Right),
];

/// A party after chapter 6, without the flags of later chapters, as strong as the bot needs it: it only strikes, and never heals.
fn in_chapter(opening: &str) -> Bot {
    chapter(&format!(
        "for i in 0..3 {{ hero.xp[i] = 20000; hero.weapon[i] = Item::OldIce; hero.armor[i] = Item::WhiteCoat; }}
        for flag in Flag {{ flags[flag] = flag as i16 < Flag::HearthSeen as i16; }}
        flags[Flag::Never] = false; flags[Flag::TalkedOfPage] = false; flags[Flag::ReceiptsTorn] = false;
        for n in Flag::FiresOut as i16..Flag::LowSeen as i16 {{ flags[Flag.at(n, Flag::Never)] = false; }}
        chapter = 6; {opening}"
    ))
}

/// Where a step from a cell of the ice ends.
fn slide(bot: &Bot, (mut x, mut y): (i32, i32), (dx, dy): (i32, i32)) -> Option<(i32, i32)> {
    let free = |x, y| matches!(bot.ground(x, y), 1 | 3);
    if !free(x + dx, y + dy) {
        return None;
    }
    loop {
        (x, y) = (x + dx, y + dy);
        if bot.ground(x, y) != 3 || !free(x + dx, y + dy) {
            return Some((x, y));
        }
    }
}

/// The shortest way over the ice from one cell to another.
fn ice_way(bot: &Bot, from: (i32, i32), to: (i32, i32)) -> Option<Vec<Button>> {
    let mut seen = HashSet::from([from]);
    let mut next = VecDeque::from([(from, Vec::new())]);
    while let Some((cell, way)) = next.pop_front() {
        if cell == to {
            return Some(way);
        }
        for (dx, dy, button) in STEPS {
            let Some(end) = slide(bot, cell, (dx, dy)) else {
                continue;
            };
            if seen.insert(end) {
                next.push_back((end, [&way[..], &[button]].concat()));
            }
        }
    }
    None
}

/// Over the ice, and up the stairs behind it.
pub fn cross_the_ice(bot: &mut Bot) {
    bot.visit(FOOT_OF_THE_ICE);
    let way = ice_way(bot, bot.cell(), HEAD_OF_THE_ICE).expect("a way over the ice");
    for step in way {
        bot.tap(step);
        bot.go_on();
    }
    assert_eq!(bot.cell(), HEAD_OF_THE_ICE);
}

/// Up through the last hall: Finn waits until all brooms are in the middle, and goes past them.
pub fn cross_the_hall(bot: &mut Bot) {
    bot.visit(BEFORE_THE_HALL);
    bot.visit(Place(Area::Tower, 15, 16));
    bot.visit(Place(Area::Tower, 15, 15));
    bot.wait(200);
    bot.visit(Place(Area::Tower, 14, 3));
    bot.visit(Place(Area::TowerGallery, 9, 13));
    assert!(bot.has(flag("BroomHeard")), "nobody was sneaking");
}

/// Beats Mister Vail and goes through his door, to where chapter 8 begins.
fn go_to_the_top(bot: &mut Bot) {
    while !bot.has(flag("VailBeaten")) {
        bot.train();
        bot.act_at(VAIL, Button::Up);
    }
    bot.visit(Place(Area::TowerGallery, 9, 3));
    bot.tap(Button::Up);
    give_her_the_book(bot);
}

/// Goes to Eira, looks at what is in her room while she reads, and goes to her once more.
pub fn give_her_the_book(bot: &mut Bot) {
    while !bot.is_at(Place(Area::TowerTop, 9, 15)) {
        bot.wait(30);
        bot.go_on();
    }
    // She is not in a hurry, and says so.
    for _ in 0..2 {
        bot.act_at(EIRA, Button::Up);
    }
    for (x, y) in [(6, 12), (10, 9), (9, 3)] {
        assert!(!bot.has(flag("FiresOut")), "she has not read it all");
        bot.act_at(Place(Area::TowerTop, x, y), Button::Up);
    }
    bot.act_at(EIRA, Button::Up);
    while !bot.has(flag("FiresOut")) {
        bot.wait(30);
        bot.go_on();
    }
}

#[test]
fn a_party_can_climb_the_tower() {
    let mut bot = in_chapter(
        "owe(Debt::LightForOona); owe(Debt::Apple); warp(Area::LowHarbour, 13, 4, Dir::Down);",
    );
    bot.go_on();
    bot.train();
    bot.tap(Button::Up);
    bot.tap(Button::A);
    bot.wait(60);
    // The north is the last goal of the map.
    bot.tap(Button::Up);
    bot.go_on();
    assert!(!bot.is_at(PLANK), "the boat stays");
    bot.act_at(RUDDER, Button::Left);
    assert!(bot.has(flag("HearthSeen")), "she still pulls to the left");

    bot.act_at(TACE, Button::Down);
    assert!(bot.has(flag("TaceSpoke")), "Tace said nothing");
    // Nobody goes by the table without a look at it.
    bot.act_at(GATE, Button::Up);
    assert!(!bot.has(flag("TowerSeen")), "nobody has read the letter");
    bot.act_at(TABLE, Button::Right);
    assert!(bot.has(flag("RegretsRead")), "nobody has read the letter");
    cross_the_ice(&mut bot);
    bot.act_at(MIRROR, Button::Right);
    assert!(bot.has(flag("MirrorLit")), "the mirror is dark");
    bot.act_at(WINCH_BELOW, Button::Up);
    assert_eq!(bot.cell(), (14, 38), "the lift is still below");
    bot.visit(TO_THE_BEDS);
    assert!(bot.has(flag("BedsSeen")), "nobody saw the beds");
    cross_the_hall(&mut bot);
    assert!(bot.has(flag("GallerySeen")), "the gallery is dark");
}

#[test]
fn who_waits_at_the_top_puts_out_every_fire() {
    let mut bot = in_chapter(
        "for n in Flag::HearthSeen as i16..Flag::VailBeaten as i16 { flags[Flag.at(n, Flag::Never)] = true; }
        owe(Debt::LightForOona); owe(Debt::Apple); warp(Area::TowerGallery, 9, 13, Dir::Up);",
    );
    go_to_the_top(&mut bot);
    bot.wait(60);
    bot.go_on();
    assert!(
        bot.is_at(Place(Area::Landing, 15, 18)),
        "chapter 8 does not begin"
    );
}

/// How many frames a walk through Hearthrow takes a console.
fn walk_takes(target: Target, before: &str) -> usize {
    let opening = format!(
        "party.size = 3; ready(2); set(Flag::HearthSeen); glow = 5;
        enter_area(Area::Hearthrow, 4, 35, Dir::Right);
        for (e: Entity, Prowler) {{ e.despawn(); }}
        {before} wait(20); lights_on(); walk_on(); dark_here.on = false; draw_area(); wait(2);
        fade_out(); wait(30000);"
    );
    // A step, one behind the other.
    let walk = "fn lead_on(dir: Dir) {
            step_party(dir);
            while leader[Walk].left > 0 { wait(1); }
        }
        fn walk_on() {
            for i in 0..36 { lead_on(Dir::Right); }
            for i in 0..8 { lead_on(Dir::Up); }
        }";
    let mut machine = opens_with(target, &opening, walk);
    let mut lit = Vec::new();
    for _ in 0..1200 {
        machine.step([Pad(0); 2]).expect("it runs");
        lit.push(!is_dark(machine.as_ref()));
    }
    let first = lit.iter().position(|lit| *lit).expect("light");
    let last = lit.iter().rposition(|lit| *lit).expect("light");
    assert!(last < 1199, "the walk has not ended");
    last - first
}

/// The light goes along with whoever carries it, and that hardly slows them down.
#[test]
fn the_consoles_keep_up_with_the_light() {
    for target in [Target::MegaDrive, Target::Snes] {
        let by_day = walk_takes(target, "dark_here.on = false; draw_area();");
        let in_the_dark = walk_takes(target, "");
        println!("{}: {in_the_dark} frames, {by_day} by day", target.title());
        assert!(in_the_dark * 10 <= by_day * 11, "{}", target.title());
    }
}
