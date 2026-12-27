//! Plays the game from the dice to its last picture, as a sensible player would:
//! nobody gives the party levels, gold or flags. What it says about each part is the measure
//! for the balance; `--nocapture` shows it.
//!
//! In fights, shops and the menu `player.rv` decides, and this file where to go. It opens the
//! chests that it can reach, talks to whoever stands about, follows the aims of the notebook,
//! and trains only where it was beaten.

use std::collections::BTreeMap;

use rivet_machine::Button;
use rivet_project::{Target, Unsaved};

use super::bot::{self, Area, Bot, Place, flag};
use super::story::Port;
use super::{ROOT, built, main_file};

/// Frames of the longest run; it would take a person ten hours without reading.
const LIMIT: u32 = 3_000_000;
/// What a person reads: 200 words.
const LETTERS_A_MINUTE: i32 = 1120;
/// How often the player tries a boss again at once, before going away to train.
const TRIES: u32 = 2;

/// Everybody that is not talked to in passing: who gambles, sails, or belongs to the story.
const LEFT_ALONE: [&str; 9] = [
    "gambler",
    "camp_gambler",
    "gambler_in_the_dark",
    "old_tam",
    "before_the_gate",
    "none",
    "captain_at_court",
    "chief",
    "bridge_watch",
];

/// Where the boat is boarded, to its right.
const PIERS: [(Place, Port); 4] = [
    (bot::PIER, Port::Emberfall),
    (bot::FROZEN_PIER, Port::Frostmark),
    (Place(Area::GlassRoad, 16, 27), Port::Brightholm),
    (Place(Area::SlagRoad, 16, 23), Port::Oster),
];

/// The party at the end of a part of the story.
struct Mark {
    name: &'static str,
    frames: u32,
    letters: i32,
    level: i32,
    experience: i32,
    gold: i32,
    embers: i32,
    fights: u32,
    losses: usize,
    kit: (i32, i32),
    weakest: i32,
}

pub struct Run {
    pub bot: Bot,
    marks: Vec<Mark>,
    /// Where the boat lies once the story lets the player choose.
    pub moored: Port,
    /// Whether it says no when Finn asks to come along.
    pub refuses_finn: bool,
    /// Frames in each area.
    areas: BTreeMap<String, u32>,
}

fn source(name: &str) -> String {
    std::fs::read_to_string(format!("{ROOT}/src/{name}")).expect("a file of the game")
}

/// A file of the game with one line replaced, which has to be there.
fn changed(name: &str, from: &str, to: &str) -> (String, Vec<u8>) {
    let text = source(name);
    assert!(text.contains(from), "{name} has no {from}");
    (
        format!("src/{name}"),
        text.replacen(from, to, 1).into_bytes(),
    )
}

impl Run {
    /// Before the title.
    pub fn new() -> Run {
        let main = main_file()
            + include_str!("probe.rv")
            + include_str!("balance.rv")
            + include_str!("player.rv");
        let unsaved = Unsaved::from([
            ("src/main.rv".to_owned(), main.into_bytes()),
            changed(
                "orders.rv",
                "fn give_orders() {",
                "fn give_orders_by_hand() {",
            ),
            changed(
                "shop.rv",
                "fn shop(which: Shop) {",
                "fn shop_by_hand(which: Shop) {",
            ),
            changed(
                "ui.rv",
                "fn type_letter(code: u8) {",
                "fn type_letter(code: u8) { if !pen.fast { letters_read += 1; }",
            ),
        ]);
        Run::with(Bot::new(built(Target::Pc, unsaved), LIMIT))
    }

    /// For somebody who has not begun yet.
    pub fn with(bot: Bot) -> Run {
        Run {
            bot,
            marks: Vec::new(),
            moored: Port::Frostmark,
            refuses_finn: false,
            areas: BTreeMap::new(),
        }
    }

    /// All of it, from the dice to the end, with a city first.
    pub fn play(&mut self, oster_first: bool) {
        self.trust();
        self.flame();
        self.saltmere();
        if oster_first {
            self.oster();
            self.brightholm();
        } else {
            self.brightholm();
            self.oster();
        }
        self.low_harbour();
        self.hearthrow();
        self.night();
        self.gift();
    }

    // ---- What it notes ----

    /// Calls `what`, and counts its frames for the area where it began.
    pub fn timed(&mut self, what: impl FnOnce(&mut Bot)) {
        let area = format!("{:?}", self.bot.state.area);
        let before = self.bot.frames();
        what(&mut self.bot);
        *self.areas.entry(area).or_default() += self.bot.frames() - before;
    }

    pub fn mark(&mut self, name: &'static str) {
        let told = self.bot.told;
        self.marks.push(Mark {
            name,
            frames: self.bot.frames(),
            letters: told.letters,
            level: told.level,
            experience: told.experience,
            gold: told.gold,
            embers: told.embers,
            fights: self.bot.fights,
            losses: self.bot.losses.len(),
            kit: told.kit,
            weakest: self.bot.state.weakest,
        });
    }

    // ---- What it does ----

    pub fn act(&mut self, place: Place, towards: Button) {
        self.timed(|bot| bot.act_at(place, towards));
    }

    pub fn visit(&mut self, place: Place) {
        self.timed(|bot| bot.visit(place));
    }

    pub fn go_on(&mut self) {
        self.timed(Bot::go_on);
    }

    /// Goes to an area, to where it is entered, and looks around there.
    pub fn look_around_in(&mut self, area: Area, map: &str, (x, y): (i32, i32)) {
        self.visit(Place(area, x, y));
        self.look_around(area, map);
    }

    /// From wherever the boat is, to a harbour.
    pub fn sail(&mut self, to: Port) {
        let (pier, from) = PIERS
            .into_iter()
            .find(|(_, from)| *from == self.moored)
            .expect("a pier");
        // The harbour where the boat lies is not in the list.
        let line = to as usize - usize::from(to as usize > from as usize);
        let area = self.bot.state.area;
        self.act_there(pier, line);
        assert_ne!(self.bot.state.area, area, "the boat stays");
        self.moored = to;
    }

    fn act_there(&mut self, pier: Place, line: usize) {
        self.visit(pier);
        self.timed(|bot| {
            bot.tap(Button::Right);
            bot.tap(Button::A);
            bot.wait(60);
            for _ in 0..line {
                bot.tap(Button::Down);
            }
            bot.tap(Button::A);
            bot.wait(120);
            bot.go_on();
        });
    }

    /// Opens the chests of an area and talks to who stands there, as far as it can get to them.
    pub fn look_around(&mut self, area: Area, map: &str) {
        let text = std::fs::read_to_string(format!("{ROOT}/maps/{map}.map")).expect("a map");
        for thing in text.lines().filter_map(Thing::read) {
            if thing.wants_visit(&self.bot) {
                self.go_to(area, &thing);
            }
        }
    }

    fn go_to(&mut self, area: Area, thing: &Thing) {
        if self.bot.state.area != area {
            // A fight was lost, and it is far.
            return;
        }
        let (x, y) = thing.cell;
        let sides = [
            ((x, y + 1), Button::Up),
            ((x - 1, y), Button::Right),
            ((x + 1, y), Button::Left),
            ((x, y - 1), Button::Down),
        ];
        let here = self.bot.cell();
        let side = sides.into_iter().find(|(cell, _)| {
            *cell == here
                || self.bot.ground(cell.0, cell.1) == 1 && self.bot.can_reach(cell.0, cell.1)
        });
        if let Some(((x, y), towards)) = side {
            self.act(Place(area, x, y), towards);
        }
    }

    /// Goes back to somebody, or something, until a flag is set. Whoever is beaten twice trains
    /// for a level before the next time.
    pub fn until(&mut self, name: &str, place: Place, towards: Button, training: Option<Training>) {
        let done = flag(name);
        let mut tries = 0;
        while !self.bot.has(done) {
            self.bot.retries = TRIES;
            let before = self.bot.losses.len();
            self.act(place, towards);
            if !self.bot.has(done) && self.bot.losses.len() > before + TRIES as usize {
                training.into_iter().for_each(|where_| self.train(where_));
            }
            tries += 1;
            assert!(
                tries < 60,
                "{name} is never set: {:?} {:?}",
                self.bot.state,
                self.bot.told
            );
        }
        self.bot.retries = 0;
    }

    /// Buys what heals, fights between two places until the leader has a level more, and rests.
    fn train(&mut self, Training { ground, bed, shop }: Training) {
        if let Some(shop) = shop {
            self.act(shop, Button::Up);
        }
        let wanted = self.bot.told.level + 1;
        while let Some(ground) = ground.filter(|_| self.bot.told.level < wanted) {
            for place in ground {
                self.visit(place);
            }
            if self.bot.state.weakest < 60 {
                self.act(bed, Button::Up);
            }
        }
        self.act(bed, Button::Up);
    }
}

/// Where a beaten party goes, if there is such a place.
#[derive(Clone, Copy)]
pub struct Training {
    /// Between which places something attacks.
    pub ground: Option<[Place; 2]>,
    pub bed: Place,
    /// Who sells what heals.
    pub shop: Option<Place>,
}

/// A line of a map that places a chest, or somebody.
struct Thing {
    cell: (i32, i32),
    /// The chest's flag.
    flag: Option<usize>,
    after: Option<usize>,
    until: Option<usize>,
}

impl Thing {
    fn read(line: &str) -> Option<Thing> {
        let mut words = line.strip_prefix("thing ")?.split_whitespace();
        let kind = words.next()?;
        let mut pixel = || words.next()?.parse::<i32>().ok();
        let cell = (pixel()? / 16, pixel()? / 16);
        let value = |name: &str| {
            words
                .clone()
                .find_map(|word| word.strip_prefix(name)?.strip_prefix('='))
        };
        let flag_of = |name: &str| value(name)?.strip_prefix("Flag::").map(flag);
        let wanted =
            kind == "treasure" || kind == "someone" && !LEFT_ALONE.contains(&value("says")?);
        (wanted && value("home").is_none()).then(|| Thing {
            cell,
            flag: flag_of("flag"),
            after: flag_of("after"),
            until: flag_of("until"),
        })
    }

    fn wants_visit(&self, bot: &Bot) -> bool {
        self.after.is_none_or(|flag| bot.has(flag))
            && ![self.flag, self.until]
                .into_iter()
                .flatten()
                .any(|flag| bot.has(flag))
    }
}

/// One run with a city first. Somebody who waits before the title has other dice.
fn play(oster_first: bool, waits: u32) -> Run {
    let mut run = Run::new();
    run.bot.wait(waits);
    run.play(oster_first);
    run
}

/// How many runs there are for each city. `EMBERFALL_RUNS` asks for more, to measure.
fn runs() -> u32 {
    let wanted = std::env::var("EMBERFALL_RUNS").ok();
    wanted.and_then(|runs| runs.parse().ok()).unwrap_or(1)
}

/// The level that `design/gameplay.md` counts with before a boss; one below it is enough.
const LEVELS: [(&str, i32); 6] = [
    ("1 before Marn", 3),
    ("2 before the wyrm", 5),
    ("Brightholm before the boss", 7),
    ("Oster before the boss", 7),
    ("6 before the boss", 9),
    ("7 before the boss", 10),
];
/// More defeats than this are a wall, and not a challenge.
const MOST_LOSSES: usize = 40;

fn play_all(oster_first: bool) {
    let runs: Vec<Run> = (0..runs()).map(|i| play(oster_first, i * 7)).collect();
    tell(&runs);
    for run in &runs {
        for (name, level) in LEVELS {
            let mark = run.marks.iter().find(|mark| mark.name == name);
            let mark = mark.expect("a part of the story");
            assert!(mark.level >= level - 1, "level {} {name}", mark.level);
        }
        let losses = &run.bot.losses;
        assert!(losses.len() <= MOST_LOSSES, "fell before {losses:?}");
    }
}

/// The middle one of some numbers, between the least and the most.
fn spread(numbers: impl Iterator<Item = i32>) -> String {
    let mut numbers: Vec<i32> = numbers.collect();
    numbers.sort_unstable();
    let (first, last) = (numbers[0], numbers[numbers.len() - 1]);
    format!("{first}..{}..{last}", numbers[numbers.len() / 2])
}

/// What was noted in all runs, as a table, and before whom they fell how often.
fn tell(runs: &[Run]) {
    println!(
        "{:28}{:>16}{:>14}{:>10}{:>16}{:>18}{:>10}{:>12}{:>10}",
        "", "minutes", "reading", "level", "left", "gold", "embers", "fights", "losses"
    );
    for (i, mark) in runs[0].marks.iter().enumerate() {
        let all = |number: fn(&Mark) -> i32| spread(runs.iter().map(|run| number(&run.marks[i])));
        println!(
            "{:28}{:>16}{:>14}{:>10}{:>16}{:>18}{:>10}{:>12}{:>10}",
            mark.name,
            all(|mark| mark.frames as i32 / 3600),
            all(|mark| mark.letters / LETTERS_A_MINUTE),
            all(|mark| mark.level),
            all(|mark| mark.experience),
            all(|mark| mark.gold),
            all(|mark| mark.embers),
            all(|mark| mark.fights as i32),
            all(|mark| mark.losses as i32),
        );
    }
    for run in runs {
        let kits = run
            .marks
            .iter()
            .map(|mark| format!("{}%{}/{:08}", mark.weakest, mark.kit.0, mark.kit.1));
        println!("{}", kits.collect::<Vec<_>>().join(" "));
        println!("fell before {:?}", run.bot.losses);
    }
    for (area, frames) in &runs[0].areas {
        println!("{area:28}{frames:>8}");
    }
}

#[test]
fn the_story_can_be_played_with_brightholm_first() {
    play_all(false);
}

#[test]
fn the_story_can_be_played_with_oster_first() {
    play_all(true);
}
