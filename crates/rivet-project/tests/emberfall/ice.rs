//! The frozen lake: whoever steps on it slides until something is in the way.

use std::collections::{HashMap, VecDeque};

use rivet_machine::Button;

use super::bot::{self, Bot};
use super::chapter;

type Cell = (i32, i32);

const STEPS: [(i32, i32, Button); 4] = [
    (0, -1, Button::Up),
    (0, 1, Button::Down),
    (-1, 0, Button::Left),
    (1, 0, Button::Right),
];

/// Where a step from a cell ends, if the way is free.
fn slide(bot: &Bot, (x, y): Cell, (dx, dy): Cell) -> Option<Cell> {
    let free = |x, y| matches!(bot.ground(x, y), 1 | 3);
    let (mut x, mut y) = (x + dx, y + dy);
    if !free(x, y) {
        return None;
    }
    while bot.ground(x, y) == 3 && free(x + dx, y + dy) {
        (x, y) = (x + dx, y + dy);
    }
    Some((x, y))
}

/// Every cell where one can stop, coming from `start`, with the steps to it.
fn stops(bot: &Bot, start: Cell) -> HashMap<Cell, Vec<Button>> {
    let mut found = HashMap::from([(start, Vec::new())]);
    let mut next = VecDeque::from([start]);
    while let Some(cell) = next.pop_front() {
        for (dx, dy, button) in STEPS {
            let to = slide(bot, cell, (dx, dy)).filter(|to| !found.contains_key(to));
            if let Some(to) = to {
                let steps = [&found[&cell][..], &[button]].concat();
                found.insert(to, steps);
                next.push_back(to);
            }
        }
    }
    found
}

fn on_the_shore() -> Bot {
    let mut bot = chapter("set(Flag::SeenFrostmark); enter_area(Area::Lake, 14, 14, Dir::Down);");
    bot.go_on();
    assert!(bot.is_at(bot::SHORE));
    bot
}

#[test]
fn the_chest_on_the_ice_can_be_reached() {
    let mut bot = on_the_shore();
    let (x, y) = bot::LAKE_CHEST;
    let stops = stops(&bot, bot.cell());
    let beside = STEPS.iter().filter_map(|(dx, dy, towards)| {
        let steps = stops.get(&(x - dx, y - dy))?;
        Some((steps, *towards))
    });
    let (steps, towards) = beside.min_by_key(|(steps, _)| steps.len()).expect("a way");
    for step in steps {
        bot.tap(*step);
        bot.go_on();
    }
    bot.tap(towards);
    bot.tap(Button::A);
    bot.go_on();
    assert!(
        bot.has(bot::flag("ChestCoast2")),
        "the chest is closed at {:?}",
        bot.cell()
    );
}

/// Nobody is caught on the ice: from every stop one gets back to the shore.
#[test]
fn every_stop_on_the_ice_leads_back() {
    let bot = on_the_shore();
    for cell in stops(&bot, bot.cell()).into_keys() {
        assert!(
            stops(&bot, cell).contains_key(&bot.cell()),
            "caught at {cell:?}"
        );
    }
}
