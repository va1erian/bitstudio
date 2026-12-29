//! A console that tells the bot what the probe tells it on the PC. It reads all of that in the
//! memory of the game that is shipped, so the console has nothing to do for it.

use std::sync::{Arc, Mutex};

use rivet_machine::{Inside, Machine, MachineError, Pad};
use rivet_project::{Target, Unsaved};

use super::memory::{Build, Memory};
use super::world::Area;
use super::{ROOT, built, main_file};

/// What `probe.rv` says at the end of a map, and `player.rv` at the end of all.
const END_OF_MAP: i32 = -1000;
const END_OF_ALL: i32 = -3000;
const EXPLORE: i32 = 1;
const ATLAS: i32 = 3;
const SEATS: usize = 3;

/// The members of an enum of the game, in their order.
pub fn members(file: &str, name: &str) -> Vec<String> {
    let text = std::fs::read_to_string(format!("{ROOT}/src/{file}")).expect("a source");
    let list = text.split_once(&format!("\nenum {name} {{")).expect("it").1;
    let list = list.split_once('}').expect("its end").0;
    let lines = list
        .lines()
        .filter(|line| !line.trim().starts_with("//"))
        .flat_map(|line| line.split(','));
    let names = lines
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned);
    names.collect()
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub kind: i32,
    pub power: i32,
    pub price: i32,
    /// Whether it can be used in a fight.
    pub fights: bool,
}

/// How many cells wide an area is, and which kind of ground is in each: 0 closed, 1 open, 3 ice.
struct Ground {
    wide: usize,
    cells: Vec<i32>,
}

/// What the game has in its tables, as the PC tells it.
pub struct Tables {
    pub items: Vec<Item>,
    /// What all shops sell, and where each begins.
    pub wares: Vec<usize>,
    pub wares_first: Vec<usize>,
    pub spell_cost: Vec<i32>,
    /// The defence of each foe, and whether it is a boss.
    pub foes: Vec<(i32, bool)>,
    grounds: Vec<Ground>,
    /// The same of what is behind each door, by the number of the house.
    rooms: Vec<Ground>,
}

impl Tables {
    pub fn read() -> Tables {
        let main = main_file().replace("fn opening() {", "fn usual_opening() {")
            + include_str!("tables.rv");
        let mut pc = built(
            Target::Pc,
            Unsaved::from([("src/main.rv".to_owned(), main.into_bytes())]),
        );
        let mut told = Vec::new();
        while told.last() != Some(&-1) {
            pc.step_unseen([Pad(0); 2]).expect("it runs");
            let lines = pc.take_log();
            told.extend(lines.iter().map(|line| line.parse::<i32>().expect("it")));
        }
        Tables::sorted(&mut told.into_iter())
    }

    fn sorted(told: &mut impl Iterator<Item = i32>) -> Tables {
        let mut next = || told.next().expect("a number");
        let items = (0..members("items.rv", "Item").len()).map(|_| Item {
            kind: next(),
            power: next(),
            price: next(),
            fights: next() != 0,
        });
        let items = items.collect();
        let shops = members("shop.rv", "Shop").len();
        // Each shop has as many as there are until the next one.
        let source = std::fs::read_to_string(format!("{ROOT}/src/shop.rv")).expect("a source");
        let length = source
            .split_once("let WARES: [Item; ")
            .expect("the wares")
            .1;
        let length: usize = length.split_once(']').unwrap().0.parse().expect("a length");
        let wares = (0..length).map(|_| next() as usize).collect();
        let mut wares_first: Vec<_> = (0..shops).map(|_| next() as usize).collect();
        wares_first.push(length);
        let spells = members("spells.rv", "Spell").len();
        let spell_cost = (0..spells).map(|_| next()).collect();
        let foes = (0..members("foes.rv", "Foe").len()).map(|_| (next(), next() != 0));
        let foes = foes.collect();
        let mut ground = |_| {
            let wide = next() as usize;
            let high = next() as usize;
            let cells = (0..wide * high).map(|_| next()).collect();
            Ground { wide, cells }
        };
        let areas = members("world.rv", "Area").len();
        let grounds = (0..areas).map(&mut ground).collect();
        Tables {
            grounds,
            rooms: (0..super::maps::rooms().len()).map(&mut ground).collect(),
            items,
            wares,
            wares_first,
            spell_cost,
            foes,
        }
    }
}

/// Everything that is not the machine itself, and does not change while it runs.
#[derive(Clone)]
pub struct Shipped {
    pub build: Arc<Build>,
    pub tables: Arc<Tables>,
}

impl Shipped {
    pub fn new(target: Target) -> Shipped {
        Shipped {
            build: Arc::new(Build::new(target)),
            tables: Arc::new(Tables::read()),
        }
    }
}

/// What a console is seen to do, for whoever wants to look at it.
pub type Watcher = Box<dyn FnMut(&Memory, &[u8]) + Send>;

pub struct Console {
    machine: Box<dyn Machine>,
    tables: Arc<Tables>,
    /// Shared with the hands of the player, who see more than what is told.
    memory: Arc<Mutex<Memory>>,
    told: Vec<String>,
    /// The area, the house, who stands about and the flags at the last map.
    mapped: Option<(i32, i32, i32, Vec<i32>)>,
    watcher: Watcher,
}

impl Console {
    pub fn new(shipped: &Shipped, watcher: Watcher) -> Console {
        Console {
            machine: shipped.build.machine(),
            tables: shipped.tables.clone(),
            memory: Arc::new(Mutex::new(Memory::new(shipped.build.clone()))),
            told: Vec::new(),
            mapped: None,
            watcher,
        }
    }

    pub fn memory(&self) -> Arc<Mutex<Memory>> {
        self.memory.clone()
    }

    fn tell(&mut self) {
        let memory = self.memory.lock().expect("nobody else fails with it");
        let mut numbers = Vec::new();
        let flags = flag_words(&memory);
        if memory.get("view") == EXPLORE && memory.get("__scripted") == 0 {
            let standing = standing(&memory);
            let (here, house) = (memory.get("here"), memory.get("house"));
            let now = Some((here, house, standing, flags.clone()));
            if self.mapped != now {
                let ground = match Area::logged(here, house) {
                    Area::House(_) | Area::Parlour(_) | Area::Cabin(_) => {
                        &self.tables.rooms[house as usize]
                    }
                    _ => &self.tables.grounds[here as usize],
                };
                tell_map(&memory, ground, &mut numbers);
                self.mapped = now;
            }
        }
        numbers.extend(&flags);
        numbers.push(flags.len() as i32);
        tell_state(&memory, &mut numbers);
        tell_more(&memory, &self.tables, &mut numbers);
        self.told = numbers.iter().map(i32::to_string).collect();
    }
}

impl Machine for Console {
    fn size(&self) -> (u32, u32) {
        self.machine.size()
    }

    fn step(&mut self, pads: [Pad; 2]) -> Result<(), MachineError> {
        self.machine.step(pads)?;
        let mut memory = self.memory.lock().expect("nobody else fails with it");
        let waits = memory.look(self.machine.as_mut());
        (self.watcher)(&memory, self.machine.picture());
        drop(memory);
        if waits {
            self.tell();
        }
        Ok(())
    }

    fn picture(&self) -> &[u8] {
        self.machine.picture()
    }

    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        self.machine.take_audio(out);
    }

    fn take_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.told)
    }

    fn reset(&mut self) {
        self.machine.reset();
        self.told.clear();
        self.mapped = None;
    }

    fn insert_save(&mut self, bytes: &[u8]) {
        self.machine.insert_save(bytes);
        self.told.clear();
        self.mapped = None;
    }

    fn take_save(&mut self) -> Option<Vec<u8>> {
        self.machine.take_save()
    }

    fn look_inside(&mut self) -> Option<Inside> {
        self.machine.look_inside()
    }
}

// ---- What `probe.rv` tells ----

fn flag_words(memory: &Memory) -> Vec<i32> {
    let flags: Vec<i32> = (0..memory.len("flags"))
        .map(|flag| memory.at("flags", flag))
        .collect();
    let word = |bits: &[i32]| (0..).zip(bits).map(|(i, bit)| bit << i).sum();
    flags.chunks(30).map(word).collect()
}

/// Who and what stands in the way, but does not walk about.
fn standing(memory: &Memory) -> i32 {
    let there = solid(memory).map(|(x, y)| 1009 + x * 64 + y * 4099);
    there.sum()
}

fn solid(memory: &Memory) -> impl Iterator<Item = (i32, i32)> {
    let there = memory.entities(&["At", "Solid"]);
    let there = there.filter(|entity| !memory.has(*entity, "Wander"));
    there.map(|entity| cell(memory, entity))
}

fn cell(memory: &Memory, entity: usize) -> (i32, i32) {
    (memory.at("At.column", entity), memory.at("At.row", entity))
}

/// Twelve cells to a number, as the probe does it: 0 is closed, 1 open, 2 open with a script on
/// it, and 3 ice.
fn tell_map(memory: &Memory, ground: &Ground, numbers: &mut Vec<i32>) {
    let mut cells = ground.cells.clone();
    let mut put = |(x, y): (i32, i32), what: &dyn Fn(i32) -> i32| {
        if (0..ground.wide as i32).contains(&x) && y >= 0 {
            let at = y as usize * ground.wide + x as usize;
            if let Some(cell) = cells.get_mut(at) {
                *cell = what(*cell);
            }
        }
    };
    for entity in memory.entities(&["At", "Tread"]) {
        let (left, top) = cell(memory, entity);
        for y in 0..memory.at("Tread.high", entity) {
            for x in 0..memory.at("Tread.wide", entity) {
                put((left + x, top + y), &|was| if was == 1 { 2 } else { was });
            }
        }
    }
    for there in solid(memory) {
        put(there, &|_| 0);
    }
    let dozens = ground.wide.div_ceil(12);
    for row in cells.chunks(ground.wide) {
        for dozen in 0..dozens {
            let cell = |i: usize| row.get(dozen * 12 + i).copied().unwrap_or(0);
            numbers.push((0..12).fold(0, |sum, i| sum * 4 + cell(i)));
        }
    }
    numbers.push(dozens as i32 * 12);
    numbers.push(END_OF_MAP);
}

fn tell_state(memory: &Memory, numbers: &mut Vec<i32>) {
    let leader = memory.get("leader") as usize;
    let is_there = |component| leader < 64 && memory.has(leader, component);
    let (x, y) = if is_there("At") {
        cell(memory, leader)
    } else {
        (0, 0)
    };
    let left = if is_there("Walk") {
        memory.at("Walk.left", leader) + memory.get("stepping")
    } else {
        0
    };
    let size = memory.get("party.size");
    let party = 0..size as usize;
    let health = |who: usize| memory.at("hero.hp", who);
    let share = |who| health(who) * 100 / memory.at("hero.most_hp", who).max(1);
    let level = |who| memory.at("hero.level", who);
    let richest = party.clone().rev().find(|who| can_rise(memory, *who));
    let fallen = size > 0 && party.clone().all(|who| health(who) <= 0);
    numbers.extend([
        memory.get("view"),
        memory.get("__scripted"),
        memory.get("here"),
        memory.get("house"),
        x,
        y,
        left,
        size,
        party.clone().map(share).min().unwrap_or(100),
        party.map(level).min().unwrap_or(99),
        richest.map_or(-1, |who| who as i32),
        i32::from(fallen),
        memory.get("strait.x"),
        memory.get("strait.y"),
        if memory.get("view") == ATLAS {
            memory.get("chart.hand")
        } else {
            -1
        },
    ]);
}

pub fn can_rise(memory: &Memory, who: usize) -> bool {
    let level = memory.at("hero.level", who);
    let price = 4 * level * level * level + 11;
    !is_guest(memory, who) && memory.at("hero.xp", who) >= price
}

pub fn is_guest(memory: &Memory, who: usize) -> bool {
    let seat = if memory.get("siege.on") != 0 { 1 } else { 2 };
    memory.get("guest_here") != 0 && who == seat
}

/// What `player.rv` tells after that. Nobody counts the letters here.
fn tell_more(memory: &Memory, tables: &Tables, numbers: &mut Vec<i32>) {
    let worn = |list, who| tables.items[memory.at(list, who) as usize].power;
    let kit = |who| worn("hero.weapon", who) * 100 + worn("hero.armor", who);
    const TONIC: usize = 13;
    numbers.extend([
        0,
        memory.get("party.gold"),
        memory.at("hero.xp", 0),
        memory.at("hero.level", 0),
        memory.get("embers.next"),
        memory.at("foes.kind", 0),
        memory.at("bag", TONIC) * 10000 + kit(0),
        (1..SEATS).fold(0, |sum, who| sum * 10000 + kit(who)),
        END_OF_ALL,
    ]);
}
