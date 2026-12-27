//! What the party does in a round, as `think` in `balance.rv` and `player.rv` decide it.

use super::console::Tables;
use super::hands::{FLAME, MEND, spells_of};
use super::memory::Memory;

const TONIC: usize = 13;
const STAFF: i32 = 6;
/// Places in `Stat`.
const MIGHT: usize = 0;
const MIND: usize = 3;
const STATS: usize = 5;
/// The number of the Lender in `Foe`.
const LENDER: i32 = 28;
const MARN: i32 = 11;
/// `POOL_LEAST` in embers.rv.
const POOL_LEAST: i32 = -3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Fight,
    Magic(usize),
    Item(usize),
    Guard,
    /// To the Lender, the light of a keeper.
    Give(usize),
}

#[derive(Clone, Debug)]
pub struct Order {
    pub who: usize,
    pub what: What,
    /// A foe, or a hero.
    pub target: usize,
    pub hot: bool,
}

/// The orders of all who stand, in their order.
pub fn plan(memory: &Memory, tables: &Tables) -> Vec<Order> {
    let party = 0..memory.get("party.size") as usize;
    let who = party.filter(|who| memory.at("hero.hp", *who) > 0);
    if memory.get("gift.found") != 0 && memory.at("foes.kind", 0) == LENDER {
        return give(memory, who.collect());
    }
    let mut round = Round {
        memory,
        tables,
        foe: aim(memory),
        orders: Vec::new(),
    };
    for who in who {
        let order = round.order_of(who);
        round.orders.push(order);
    }
    round.finish()
}

/// One light goes after the other, and the others stand guard.
fn give(memory: &Memory, who: Vec<usize>) -> Vec<Order> {
    let next = (0..7).find(|i| memory.at("gift.given", *i) == 0);
    let order = |(place, who): (usize, usize)| Order {
        who,
        what: match next {
            Some(keeper) if place == 0 => What::Give(keeper),
            _ => What::Guard,
        },
        target: 0,
        hot: false,
    };
    who.into_iter().enumerate().map(order).collect()
}

/// The first foe that stands, and is not only a reflection.
fn aim(memory: &Memory) -> usize {
    let foes = 0..memory.get("foes.size") as usize;
    let mut real =
        foes.filter(|i| memory.at("foes.hp", *i) > 0 && memory.at("foes.glass", *i) == 0);
    real.next().unwrap_or(0)
}

struct Round<'a> {
    memory: &'a Memory,
    tables: &'a Tables,
    foe: usize,
    orders: Vec<Order>,
}

impl Round<'_> {
    fn order_of(&self, who: usize) -> Order {
        let order = |what, target| Order {
            who,
            what,
            target,
            hot: false,
        };
        if let Some((what, friend)) = self.helps(who) {
            return order(what, friend);
        }
        let magic = self.memory.at("hero.mp", who);
        let casts = spells_of(self.memory, who).contains(&FLAME)
            && magic >= self.tables.spell_cost[FLAME]
            // Magic is kept for those who need it.
            && (self.is_boss() || magic * 2 >= self.memory.at("hero.most_mp", who))
            && !self.is_dark();
        order(
            if casts {
                What::Magic(FLAME)
            } else {
                What::Fight
            },
            self.foe,
        )
    }

    fn is_boss(&self) -> bool {
        self.tables.foes[self.memory.at("foes.kind", 0) as usize].1
    }

    fn is_dark(&self) -> bool {
        self.memory.is("FiresOut") && !self.memory.is("Relit")
    }

    /// Heals somebody whom nobody before this hero heals in this round.
    fn helps(&self, who: usize) -> Option<(What, usize)> {
        let memory = self.memory;
        let is_hurt = |friend: &usize| {
            memory.at("hero.hp", *friend) * 100 < memory.at("hero.most_hp", *friend) * 45
        };
        let is_cared_for = |friend: usize| {
            let heals = |order: &Order| {
                matches!(order.what, What::Item(_) | What::Magic(MEND)) && order.target == friend
            };
            self.orders.iter().any(heals)
        };
        let party = 0..memory.get("party.size") as usize;
        let friend = party.filter(is_hurt).find(|f| !is_cared_for(*f))?;
        let mends = spells_of(memory, who).contains(&MEND)
            && memory.at("hero.mp", who) >= self.tables.spell_cost[MEND]
            && memory.at("hero.hp", friend) > 0;
        let tonics = self.orders.iter().filter(|o| o.what == What::Item(TONIC));
        if mends {
            Some((What::Magic(MEND), friend))
        } else if memory.at("bag", TONIC) > tonics.count() as i32 {
            Some((What::Item(TONIC), friend))
        } else {
            None
        }
    }

    /// What an order does on average.
    fn worth(&self, order: &Order) -> i32 {
        let memory = self.memory;
        let who = order.who;
        let stat = |which| memory.at("hero.stats", who * STATS + which);
        let level = memory.at("hero.level", who);
        let weapon = memory.at("hero.weapon", who);
        match order.what {
            What::Magic(FLAME) => {
                let magic = stat(MIND) + if weapon == STAFF { 4 } else { 0 };
                9 + magic / 2 + level * 2
            }
            What::Fight => {
                let attack = stat(MIGHT) + self.tables.items[weapon as usize].power + level;
                let kind = memory.at("foes.kind", self.foe);
                // Red Marn is open after a blow that was broken.
                let is_open = kind == MARN && memory.at("foes.mood", self.foe) == 2;
                let defence = if is_open {
                    0
                } else {
                    self.tables.foes[kind as usize].0
                };
                (attack - defence) / 2 + 3
            }
            _ => 0,
        }
    }

    /// Stokes as many orders as it takes to break what is announced. Whoever cannot stop it
    /// stands guard.
    fn finish(mut self) -> Vec<Order> {
        let memory = self.memory;
        let foes = 0..memory.get("foes.size") as usize;
        let real = foes.filter(|i| memory.at("foes.glass", *i) == 0);
        let threat = real.map(|i| memory.at("foes.threat", i)).max();
        let threat = threat.unwrap_or(0);
        let worth: Vec<i32> = self.orders.iter().map(|order| self.worth(order)).collect();
        let plain: i32 = worth.iter().sum();
        let mut pool = memory.get("embers.pool");
        if threat > 0 {
            let mut dealt = plain;
            let mut needed = 0;
            for worth in worth.iter().filter(|worth| **worth > 0) {
                if dealt < threat + 6 {
                    dealt += worth;
                    needed += 1;
                }
            }
            if pool - needed >= POOL_LEAST {
                for (order, worth) in self.orders.iter_mut().zip(&worth) {
                    if needed > 0 && *worth > 0 {
                        order.hot = true;
                        needed -= 1;
                        pool -= 1;
                    }
                }
            }
        }
        if let Some(first) = self.orders.first_mut()
            && threat > plain
            && first.what == What::Fight
            && !first.hot
        {
            first.what = What::Guard;
        }
        if !self.is_boss() {
            for order in &mut self.orders {
                if order.what == What::Fight && !order.hot && pool > 1 {
                    order.hot = true;
                    pool -= 1;
                }
            }
        }
        self.orders
    }
}
