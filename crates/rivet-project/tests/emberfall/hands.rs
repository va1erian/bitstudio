//! The hands of a player at a console: what `player.rv` does by itself on the PC, they do with
//! the buttons, in the windows of fights, shops and the menu.

use std::sync::{Arc, Mutex};

use rivet_machine::Button;

use super::bot::Bot;
use super::console::Tables;
use super::memory::Memory;
use super::orders::{Order, What, plan};

pub const HERB: usize = 1;
pub const DEW: usize = 2;
const FIREPOT: usize = 3;
pub const TONIC: usize = 13;
const BOMB: usize = 14;
pub const MAGE: i32 = 1;
/// How many frames, or taps, it waits for a window at most.
pub const PATIENCE: u32 = 600;

// Places of windows in cells of the screen: `PANEL_Y` in panel.rv, `CAMP_Y` in camp.rv.
const PANEL_Y: i32 = 19;
pub const CAMP_Y: i32 = 14;

/// Lines among which a cursor goes up and down, as `pick_in_columns` has them.
#[derive(Clone, Copy, Debug)]
pub struct List {
    pub x: i32,
    pub y: i32,
    pub count: usize,
    pub lines: usize,
    pub wide: i32,
    /// How far below each other the lines are.
    pub step: i32,
}

impl List {
    /// One column of lines, as `pick` has it.
    pub fn column(x: i32, y: i32, count: usize) -> List {
        List {
            x,
            y,
            count,
            lines: count,
            wide: 0,
            step: 2,
        }
    }

    fn cell(&self, line: usize) -> (i32, i32) {
        let (column, row) = (line / self.lines, line % self.lines);
        (
            self.x + column as i32 * self.wide,
            self.y + row as i32 * self.step,
        )
    }
}

pub struct Hands {
    pub memory: Arc<Mutex<Memory>>,
    pub tables: Arc<Tables>,
    /// How the cursor looks, once it has been seen where it has to be.
    cursor: Option<i32>,
    /// The fight and its round that the orders are for.
    round: (u32, i32),
    orders: Vec<Order>,
}

impl Hands {
    pub fn new(memory: Arc<Mutex<Memory>>, tables: Arc<Tables>) -> Hands {
        Hands {
            memory,
            tables,
            cursor: None,
            round: (0, -1),
            orders: Vec::new(),
        }
    }

    pub fn see<T>(&self, what: impl FnOnce(&Memory) -> T) -> T {
        what(&self.memory.lock().expect("nobody fails with it"))
    }

    pub fn runs(&self, function: &str) -> bool {
        self.see(|memory| memory.runs(function))
    }

    /// What runs now, for whoever has to find out why it does not go on.
    pub fn trace(&self) -> String {
        self.see(|memory| memory.trace().join(" < "))
    }

    /// Whether something waits for a choice from one of the windows here.
    pub fn is_asked(&mut self) -> bool {
        self.learn();
        self.see(|memory| {
            let trace = memory.trace();
            let runs = |function| trace.contains(&function);
            runs("order_hero") || runs("shop") && !runs("buy") && !runs("talk")
        })
    }

    /// Answers what `is_asked` has found.
    pub fn answer(&mut self, bot: &mut Bot) {
        if self.runs("shop") {
            self.buy(bot);
        } else {
            self.order(bot);
        }
    }

    pub fn turns_a_mirror(&self) -> bool {
        self.runs("turn_mirror")
    }

    /// How the mirror in a cell of the first four floors of the Lamp House leans (`FLOOR_TOP` and
    /// `cell_at` in mirrors.rv).
    pub fn mirror(&self, x: i32, y: i32) -> i32 {
        const TOPS: [i32; 4] = [59, 47, 35, 23];
        const CELLS: i32 = 176;
        let floor = TOPS.iter().position(|top| *top <= y).expect("a floor");
        let cell = floor as i32 * CELLS + (y - TOPS[floor]) * 16 + x;
        self.see(|memory| memory.at("glass", cell as usize))
    }

    // ---- Lists ----

    /// Learns the look of the cursor where it is sure to be: at the first line of the first list
    /// on the title, or of the first question.
    fn learn(&mut self) {
        if self.cursor.is_some() || !self.runs("pick_in_columns") {
            return;
        }
        let first = [("choose_journey", (10, 23)), ("yes_or_no", (25, 14))];
        let place = first.into_iter().find(|(function, _)| self.runs(function));
        self.cursor = place.map(|(_, (x, y))| self.see(|memory| memory.on_screen(x, y)));
    }

    /// Whether a list waits: `pick_hero` has a loop of its own.
    fn is_picking(&self) -> bool {
        self.runs("pick_in_columns") || self.runs("pick_hero")
    }

    fn find(&self, list: &List) -> Option<usize> {
        let cursor = self.cursor.expect("no question has shown it");
        self.see(|memory| {
            let is_there = |line: &usize| {
                let (x, y) = list.cell(*line);
                memory.on_screen(x, y) == cursor
            };
            (0..list.count).find(is_there)
        })
    }

    /// Waits until a function runs, and says whether it does.
    pub fn wait_for(&self, bot: &mut Bot, function: &str) -> bool {
        for _ in 0..PATIENCE {
            if self.runs(function) {
                return true;
            }
            bot.wait(1);
        }
        false
    }

    /// Moves the cursor of a list to a line and presses a button there, until that is seen to be
    /// taken.
    pub fn choose(
        &mut self,
        bot: &mut Bot,
        list: List,
        (line, button): (usize, Button),
        is_taken: impl Fn(&Memory) -> bool,
    ) {
        assert!(line < list.count, "{line} of {list:?}");
        let mut pressed = false;
        for _ in 0..PATIENCE {
            let at = self.find(&list).filter(|_| self.is_picking());
            match at {
                // A list may take longer to go than the press.
                None if pressed && self.see(&is_taken) => return,
                None => bot.wait(1),
                Some(at) if at == line => {
                    press(bot, button);
                    pressed = true;
                    if self.see(&is_taken) {
                        return;
                    }
                }
                Some(at) => {
                    let down = (line + list.count - at) % list.count;
                    let is_near = down * 2 <= list.count;
                    press(bot, if is_near { Button::Down } else { Button::Up });
                }
            }
        }
        panic!("no cursor in {list:?}: {}", self.trace());
    }

    // ---- Fights ----

    fn order(&mut self, bot: &mut Bot) {
        // A button that was pressed twice may have led further than it should.
        let inside = [
            "pick_spell",
            "pick_from_pages",
            "pick_keeper",
            "point_at_foe",
            "aim_at_hero",
        ];
        if inside.iter().any(|function| self.runs(function)) {
            press(bot, Button::B);
            return;
        }
        // The words before a fight and its windows come first.
        if !self.runs("pick_order") {
            bot.wait(1);
            return;
        }
        let round = (bot.fights, self.see(|memory| memory.get("fight_now.round")));
        // Whose turn it is steps forward.
        let who = self.see(|memory| (0..3).find(|who| memory.at("stances.hero_dx", *who) != 0));
        let Some(who) = who else {
            bot.wait(1);
            return;
        };
        if self.round != round {
            self.round = round;
            self.orders = self.see(|memory| plan(memory, &self.tables));
        }
        let order = self.orders.iter_mut().find(|order| order.who == who);
        let given = order.expect("they stand");
        let order = given.clone();
        // If nobody lends another ember, they are asked again.
        given.hot = false;
        let line = match order.what {
            What::Fight | What::Give(_) => 0,
            What::Magic(_) => 1,
            What::Item(_) => 2,
            What::Guard => 3,
        };
        let panel = List {
            x: 1,
            y: PANEL_Y + 1,
            count: 5,
            lines: 3,
            wide: 5,
            step: 2,
        };
        let button = if order.hot { Button::C } else { Button::A };
        self.choose(bot, panel, (line, button), |memory| {
            !memory.runs("pick_order") || memory.at("stances.hero_dx", who) == 0
        });
        let words = List {
            lines: 3,
            wide: 10,
            ..panel
        };
        match order.what {
            What::Guard => {}
            What::Fight => self.point_at_foe(bot, &order),
            What::Magic(spell) => {
                let spells = self.see(|memory| spells_of(memory, order.who));
                let line = spells.iter().position(|known| *known == spell);
                self.wait_for(bot, "pick_spell");
                let count = spells.len();
                let list = List { count, ..words };
                self.choose(
                    bot,
                    list,
                    (line.unwrap(), Button::A),
                    has_left("pick_spell"),
                );
                if spell == FLAME {
                    self.point_at_foe(bot, &order);
                } else {
                    self.point_at_hero(bot, &order);
                }
            }
            What::Item(item) => {
                self.wait_for(bot, "pick_from_pages");
                let bag = self.see(|memory| {
                    let is_dark = memory.is("FiresOut") && !memory.is("Relit");
                    let burns = |i| i == FIREPOT || i == BOMB;
                    bag(memory, |i| {
                        self.tables.items[i].fights && !(is_dark && burns(i))
                    })
                });
                self.choose_from_bag(bot, &bag, item);
                self.point_at_hero(bot, &order);
            }
            What::Give(keeper) => {
                let left = self.see(|memory| {
                    let is_left = |i: &usize| memory.at("gift.given", *i) == 0;
                    (0..7).filter(is_left).collect::<Vec<_>>()
                });
                self.wait_for(bot, "pick_keeper");
                let line = left.iter().position(|other| *other == keeper);
                let count = left.len();
                let list = List { count, ..words };
                self.choose(
                    bot,
                    list,
                    (line.unwrap(), Button::A),
                    has_left("pick_keeper"),
                );
            }
        }
    }

    /// The hand begins at whom the hero struck last, or at the next one who stands.
    fn point_at_foe(&mut self, bot: &mut Bot, order: &Order) {
        let (health, first) = self.see(|memory| {
            let size = memory.get("foes.size") as usize;
            let health: Vec<i32> = (0..size).map(|i| memory.at("foes.hp", i)).collect();
            (health, memory.at("orders.foe", order.who) as usize)
        });
        let stand = health.iter().filter(|health| **health > 0).count();
        if stand < 2 {
            return;
        }
        assert!(self.wait_for(bot, "point_at_foe"), "{}", self.trace());
        let next = |mut at: usize| {
            while health[at] <= 0 {
                at = (at + 1) % health.len();
            }
            at
        };
        let mut at = next(first);
        bot.wait(4);
        while at != order.target {
            press(bot, Button::Down);
            at = next((at + 1) % health.len());
        }
        self.agree(bot, "point_at_foe");
    }

    /// Presses the button until the function has seen it.
    fn agree(&mut self, bot: &mut Bot, function: &str) {
        for _ in 0..PATIENCE {
            press(bot, Button::A);
            if !self.runs(function) {
                return;
            }
        }
        panic!("it does not end: {}", self.trace());
    }

    fn point_at_hero(&mut self, bot: &mut Bot, order: &Order) {
        assert!(self.wait_for(bot, "aim_at_hero"), "{}", self.trace());
        bot.wait(4);
        let size = bot.state.party as usize;
        let first = self.see(|memory| first_pointed_at(memory, order));
        for _ in 0..(order.target + size - first) % size {
            press(bot, Button::Down);
        }
        self.agree(bot, "aim_at_hero");
    }

    // ---- The bag ----

    /// Chooses an item from the pages of `pick_from_pages`.
    pub fn choose_from_bag(&mut self, bot: &mut Bot, bag: &[usize], item: usize) {
        const PLACES: usize = 12;
        let place = bag.iter().position(|other| *other == item).expect("it");
        let page = if bag.len() > PLACES {
            PLACES - 1
        } else {
            PLACES
        };
        let list = |shown| List {
            x: 1,
            y: CAMP_Y + 1,
            count: shown,
            lines: 6,
            wide: 15,
            step: 2,
        };
        for _ in 0..place / page {
            let names = |memory: &Memory| -> Vec<i32> {
                (3..12).map(|x| memory.on_screen(x, CAMP_Y + 1)).collect()
            };
            let before = self.see(names);
            let turned = |memory: &Memory| names(memory) != before;
            self.choose(bot, list(PLACES), (PLACES - 1, Button::A), turned);
            bot.wait(20);
        }
        let shown = page.min(bag.len() - place / page * page);
        let shown = shown + usize::from(bag.len() > PLACES);
        let chosen = (place % page, Button::A);
        self.choose(bot, list(shown), chosen, has_left("pick_from_pages"));
    }
}

pub fn has_left(function: &str) -> impl Fn(&Memory) -> bool {
    move |memory| !memory.runs(function)
}

/// Presses a button for longer than the bot does it elsewhere: a fight with many large foes shows
/// not every picture, and a cursor that is moved twice, or not at all, points at something else.
pub fn press(bot: &mut Bot, button: Button) {
    bot.hold(button, 5);
    bot.wait(7);
}

/// Whom the hand is at when it comes to heal: `most_hurt` in party.rv, and for an item
/// `first_for_item` in items.rv.
fn first_pointed_at(memory: &Memory, order: &Order) -> usize {
    let party = 0..memory.get("party.size") as usize;
    let health = |who: usize| memory.at("hero.hp", who);
    let fallen = party.clone().find(|who| health(*who) <= 0);
    if let (What::Item(_), Some(fallen)) = (&order.what, fallen) {
        return fallen;
    }
    let most = |who: usize| memory.at("hero.most_hp", who);
    let hurt = party.filter(|who| (1..most(*who)).contains(&health(*who)));
    hurt.min_by_key(|who| health(*who) * 1000 / most(*who))
        .unwrap_or(order.who)
}

pub const MEND: usize = 0;
pub const FLAME: usize = 1;

/// What the bag holds of what is asked for, in the order of its pages.
pub fn bag(memory: &Memory, asked: impl Fn(usize) -> bool) -> Vec<usize> {
    let all = 1..memory.len("bag");
    all.filter(|i| memory.at("bag", *i) > 0 && asked(*i))
        .collect()
}

/// The spells of a hero in the order of the list: `knows` in spells.rv.
pub fn spells_of(memory: &Memory, who: usize) -> Vec<usize> {
    let needs = |spell| if spell == 2 { 3 } else { 1 };
    let job = memory.at("hero.job", who);
    let of_job = |spell| match job {
        0 => false,
        MAGE => true,
        _ => ![1, 2, 4].contains(&spell),
    };
    let known = |spell: &usize| {
        memory.at("taught", *spell) != 0
            && memory.at("hero.level", who) >= needs(*spell)
            && of_job(*spell)
    };
    (0..memory.len("taught")).filter(known).collect()
}
