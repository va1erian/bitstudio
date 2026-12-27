//! What the hands of a player do between fights: they buy, spend experience, put on what is
//! better, and heal whoever is hurt.

use rivet_machine::Button;

use super::bot::{Area, Bot};
use super::console::{Tables, can_rise, is_guest};
use super::hands::{
    CAMP_Y, DEW, HERB, Hands, List, MAGE, MEND, PATIENCE, TONIC, bag, has_left, press, spells_of,
};
use super::memory::Memory;

const WEAPON: i32 = 1;
const ARMOR: i32 = 2;

impl Hands {
    // ---- Shops ----

    pub fn buy(&mut self, bot: &mut Bot) {
        if !self.runs("pick_in_columns") {
            bot.wait(1);
            return;
        }
        let shop = shop_here(bot);
        let from = self.tables.wares_first[shop];
        let wares = self.tables.wares[from..self.tables.wares_first[shop + 1]].to_vec();
        match self.see(|memory| self.wanted(memory, &wares)) {
            None => press(bot, Button::B),
            Some(ware) => {
                let gold = self.see(|memory| memory.get("party.gold"));
                let list = List::column(1, 1, wares.len());
                self.choose(bot, list, (ware, Button::A), |memory| memory.runs("ask"));
                while self.runs("ask") {
                    press(bot, Button::A);
                }
                let left = self.see(|memory| memory.get("party.gold"));
                assert!(left < gold, "nothing was sold: {}", self.trace());
            }
        }
    }

    /// The line of what to buy next: a little that heals, then what makes a hero stronger, the
    /// leader first, and then more that heals.
    fn wanted(&self, memory: &Memory, wares: &[usize]) -> Option<usize> {
        let items = &self.tables.items;
        let gold = memory.get("party.gold");
        let heals = |most: i32| {
            wares.iter().position(|ware| {
                [HERB, DEW, TONIC].contains(ware)
                    && memory.at("bag", *ware) < most
                    && gold >= items[*ware].price * 2
            })
        };
        let mut bag: Vec<i32> = (0..items.len()).map(|i| memory.at("bag", i)).collect();
        let stronger = || {
            for kind in [WEAPON, ARMOR] {
                for who in 0..memory.get("party.size") as usize {
                    let mut worn = worn(memory, kind, who);
                    // What is in the bag is put on later.
                    let better = |i: usize, worn: usize| {
                        items[i].kind == kind
                            && items[i].power > items[worn].power
                            && wants(memory, items[i].kind, who)
                    };
                    for (i, count) in bag.iter().enumerate() {
                        if *count > 0 && better(i, worn) {
                            worn = i;
                        }
                    }
                    bag[worn] -= 1;
                    let can_be = wares
                        .iter()
                        .enumerate()
                        .filter(|(_, ware)| better(**ware, worn) && items[**ware].price <= gold);
                    let best = can_be.max_by_key(|(_, ware)| items[**ware].power);
                    if let Some((line, _)) = best {
                        return Some(line);
                    }
                }
            }
            None
        };
        heals(2).or_else(stronger).or_else(|| heals(6))
    }

    // ---- The menu ----

    /// At ease: spends experience, puts on what is better, and heals whoever is hurt.
    pub fn look_after_the_party(&mut self, bot: &mut Bot) {
        while let Some(task) = self.see(|memory| next_task(memory, &self.tables)) {
            // Somebody may be in the way of the button: a fight, or a talk.
            if !bot.is_free() {
                return;
            }
            press(bot, Button::Start);
            if !self.wait_for(bot, "open_menu") {
                return;
            }
            self.carry_out(bot, task);
            for _ in 0..PATIENCE {
                if bot.is_free() {
                    break;
                }
                press(bot, Button::B);
            }
        }
    }

    fn carry_out(&mut self, bot: &mut Bot, task: Task) {
        match task {
            Task::Rise(who, stat) => {
                self.choose_page(bot, 4);
                self.choose_hero(bot, who);
                let stats = List {
                    x: 2,
                    y: CAMP_Y + 3,
                    count: 5,
                    lines: 3,
                    wide: 9,
                    step: 2,
                };
                self.choose(bot, stats, (stat, Button::A), has_left("pick_in_columns"));
                bot.wait(30);
            }
            Task::Wear(who, item) => {
                let part = usize::from(self.tables.items[item].kind == ARMOR);
                self.choose_page(bot, 2);
                self.choose_hero(bot, who);
                let parts = List::column(1, CAMP_Y + 1, 2);
                self.choose(bot, parts, (part, Button::A), |memory| {
                    memory.runs("pick_from_pages")
                });
                let kind = self.tables.items[item].kind;
                let bag = self.see(|memory| bag(memory, |i| self.tables.items[i].kind == kind));
                self.choose_from_bag(bot, &bag, item);
                bot.wait(10);
            }
            Task::Mend(healer, target) => {
                self.choose_page(bot, 1);
                self.choose_hero(bot, healer);
                assert!(self.wait_for(bot, "pick_spell"), "{}", self.trace());
                let spells = List {
                    x: 1,
                    y: CAMP_Y + 1,
                    count: self.see(|memory| spells_of(memory, healer)).len(),
                    lines: 3,
                    wide: 10,
                    step: 2,
                };
                self.choose(bot, spells, (0, Button::A), has_left("pick_spell"));
                self.choose_hero(bot, target);
                bot.wait(40);
            }
            Task::Take(item, target) => {
                self.choose_page(bot, 0);
                assert!(self.wait_for(bot, "pick_from_pages"), "{}", self.trace());
                let bag = self.see(|memory| bag(memory, |_| true));
                self.choose_from_bag(bot, &bag, item);
                for _ in 0..PATIENCE {
                    if self.runs("pick_hero") {
                        break;
                    }
                    press(bot, Button::A);
                }
                self.choose_hero(bot, target);
                bot.wait(40);
            }
        }
    }

    /// A line of the menu, after which something else is to be chosen.
    fn choose_page(&mut self, bot: &mut Bot, line: usize) {
        self.choose(bot, List::column(1, 1, 5), (line, Button::A), |memory| {
            memory.runs("pick_hero") || memory.runs("pick_from_pages")
        });
    }

    /// Whom `pick_hero` points at.
    fn choose_hero(&mut self, bot: &mut Bot, who: usize) {
        assert!(self.wait_for(bot, "pick_hero"), "{}", self.trace());
        let list = List {
            step: 4,
            ..List::column(11, 1, bot.state.party as usize)
        };
        self.choose(bot, list, (who, Button::A), has_left("pick_hero"));
    }
}

/// The place in `Shop` of who sells here.
fn shop_here(bot: &Bot) -> usize {
    match bot.state.area {
        Area::House(2) => 0,
        Area::House(5) => 1,
        Area::House(9) => 2,
        Area::Parlour(18) => 3,
        Area::House(28) => 4,
        Area::Cabin(31) => 5,
        other => panic!("nobody sells in {other:?}"),
    }
}

/// What there is to do in the menu.
#[derive(Clone, Copy, Debug)]
enum Task {
    /// Who, and which stat grows.
    Rise(usize, usize),
    Wear(usize, usize),
    /// Who heals whom.
    Mend(usize, usize),
    Take(usize, usize),
}

fn next_task(memory: &Memory, tables: &Tables) -> Option<Task> {
    if memory.get("siege.on") != 0 {
        return None;
    }
    let party = 0..memory.get("party.size") as usize;
    party.clone().find_map(|who| {
        let is_mage = memory.at("hero.job", who) == MAGE;
        if can_rise(memory, who) {
            // Might and body in turns, or mind.
            let stat = match memory.at("hero.level", who) % 2 {
                _ if is_mage => 3,
                1 => 0,
                _ => 2,
            };
            return Some(Task::Rise(who, stat));
        }
        if !is_guest(memory, who) {
            let better = (0..tables.items.len()).find(|&i| {
                let item = tables.items[i];
                let is_worn = item.kind == WEAPON || item.kind == ARMOR;
                is_worn
                    && memory.at("bag", i) > 0
                    && wants(memory, item.kind, who)
                    && item.power > tables.items[worn(memory, item.kind, who)].power
            });
            if let Some(item) = better {
                return Some(Task::Wear(who, item));
            }
        }
        let health = memory.at("hero.hp", who);
        if health <= 0 || health * 8 >= memory.at("hero.most_hp", who) * 7 {
            return None;
        }
        let cost = tables.spell_cost[MEND];
        let healer = party.clone().find(|&healer| {
            memory.at("hero.hp", healer) > 0
                && spells_of(memory, healer).contains(&MEND)
                && memory.at("hero.mp", healer) >= cost * 2
        });
        match healer {
            Some(healer) => Some(Task::Mend(healer, who)),
            None if memory.at("bag", HERB) > 0 => Some(Task::Take(HERB, who)),
            None if memory.at("bag", TONIC) > 3 => Some(Task::Take(TONIC, who)),
            None => None,
        }
    })
}

fn worn(memory: &Memory, kind: i32, who: usize) -> usize {
    let list = if kind == WEAPON {
        "hero.weapon"
    } else {
        "hero.armor"
    };
    memory.at(list, who) as usize
}

/// A mage keeps the staff, and a guest what she has.
fn wants(memory: &Memory, kind: i32, who: usize) -> bool {
    !is_guest(memory, who) && (kind != WEAPON || memory.at("hero.job", who) != MAGE)
}
