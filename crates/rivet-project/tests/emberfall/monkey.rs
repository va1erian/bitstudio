//! Presses anything, from many places and stages of the story, and always the same for a seed.
//! Whatever comes of it, the game goes on, its numbers stay in bounds, and nobody walks in walls.

use std::hash::{DefaultHasher, Hash, Hasher};

use rivet_machine::{Button, Machine, Pad};
use rivet_project::Target;

use super::opens_with;
use super::stages::{arrivals, stages};

/// Xorshift: the same numbers for a seed on every computer.
pub struct Luck(pub u64);

impl Luck {
    pub fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % limit
    }
}

const WAYS: [Button; 4] = [Button::Up, Button::Down, Button::Left, Button::Right];
const ALL: [Button; 8] = [
    Button::Up,
    Button::Down,
    Button::Left,
    Button::Right,
    Button::A,
    Button::B,
    Button::C,
    Button::Start,
];

/// A pad in the hands of somebody who does not know what it is for.
#[derive(Default)]
struct Hand {
    pad: Pad,
    frames: usize,
}

impl Hand {
    /// Mostly it walks some way or presses on, as pure chance would only tremble on the spot.
    fn next(&mut self, luck: &mut Luck) -> Pad {
        if self.frames == 0 {
            let held = self.pad != Pad(0);
            self.pad = Pad(0);
            self.frames = 1 + luck.below(4);
            match luck.below(if held { 2 } else { 20 }) {
                0 => {}
                1..=8 => {
                    self.pad.set(WAYS[luck.below(4)], true);
                    self.frames = 1 + luck.below(90);
                }
                9..=14 => self.pad.set(Button::A, true),
                15..=17 => self.pad.set(Button::B, true),
                _ => {
                    self.pad.set(ALL[luck.below(8)], true);
                    self.pad.set(ALL[luck.below(8)], luck.below(4) == 0);
                }
            }
        }
        self.frames -= 1;
        self.pad
    }
}

/// From which stage of the story on the party can be in an area, by its map and one house of it.
pub const OPENS: [(&str, &str, i32, &str); 28] = [
    ("the start", "Village", 0, "village"),
    ("the start", "House", 1, "house"),
    ("the start", "GateRoad", 0, "gate_road"),
    ("the start", "Mountains", 0, "mountains"),
    ("the start", "EastRoad", 0, "east_road"),
    ("the start", "OldShrine", 0, "old_shrine"),
    ("the captain opens the castle", "Castle", 0, "castle"),
    ("the king asks for the flame", "Cave", 0, "cave"),
    ("past the toll", "TollBridge", 0, "toll_bridge"),
    ("the king lends his boat", "Landing", 0, "landing"),
    ("across the sea", "FrozenPier", 0, "frozen_pier"),
    ("across the sea", "Haven", 0, "haven"),
    ("across the sea", "House", 8, "house"),
    ("across the sea", "Lake", 0, "lake"),
    ("across the sea", "Watchtower", 0, "watchtower"),
    ("the Glass Road", "GlassRoad", 0, "glass_road"),
    ("the Glass Road", "Brightholm", 0, "brightholm"),
    ("the Glass Road", "Parlour", 16, "parlour"),
    ("the lamp, first floor", "LampHouse", 0, "lamp_house"),
    ("the Slag Road", "SlagRoad", 0, "slag_road"),
    ("the Slag Road", "Oster", 0, "oster"),
    ("the Slag Road", "House", 24, "house"),
    ("Marn rides along", "Mine", 0, "mine"),
    ("Low Harbour", "LowHarbour", 0, "low_harbour"),
    ("Low Harbour", "Cabin", 30, "cabin"),
    ("Hearthrow", "Hearthrow", 0, "hearthrow"),
    ("the tower", "Tower", 0, "tower"),
    ("the tower is shut", "Tower", 0, "tower"),
];

/// Scenes that nobody comes into by walking about for a while, and after which stage each is.
const SCENES: [(&str, &str); 13] = [
    (
        "the ball",
        "begin_ball(); travel_to(Area::Saloon, 14, 22, Dir::Up); run(evening_begins);",
    ),
    (
        "the safe is open",
        "travel_to(Area::Saloon, 4, 4, Dir::Right); run(madam_comes_in);",
    ),
    ("Marn rides along", "run(rides_and_arrives);"),
    (
        "the king lends his boat",
        "voyage_with_deck(Harbour::Frostmark as i16);",
    ),
    ("across the sea", "run(rings_him_in);"),
    ("the ranger has joined", "run(plays_with_rook);"),
    (
        "the lift",
        "alone = Job::Ranger as i16; travel_to(Area::Tower, 15, 14, Dir::Up);",
    ),
    (
        "the brooms",
        "travel_to(Area::TowerGallery, 9, 5, Dir::Up);",
    ),
    (
        "Vail is beaten",
        "travel_to(Area::TowerTop, 9, 15, Dir::Up);",
    ),
    ("the bench", "run(under_the_paint);"),
    ("all six", "run(they_stand_at_the_table);"),
    ("Vail goes along", "travel_to(Area::Tower, 9, 94, Dir::Up);"),
    ("the walk home", "run(the_walk_begins);"),
];

/// The opening that leads to a scene, at the end of its stage.
fn before_scene(oster_first: bool, (after, scene): (&str, &str)) -> String {
    let stages = stages(oster_first);
    let at = stages
        .iter()
        .position(|(name, _)| *name == after)
        .expect("a stage");
    let story: String = stages[..=at].iter().map(|(_, script)| *script).collect();
    format!("party.gold = 90; {story} {scene}")
}

fn some_scene(luck: &mut Luck) -> (String, String) {
    let oster_first = luck.below(2) == 1;
    let (after, scene) = SCENES[luck.below(SCENES.len())];
    let name = format!("{after}, {scene}");
    (before_scene(oster_first, (after, scene)), name)
}

/// The script that leads to a stage and puts the party somewhere, and what to call that.
fn somewhere(luck: &mut Luck) -> (String, String) {
    let stages = stages(luck.below(2) == 1);
    let at = luck.below(stages.len());
    let is_open = |stage: &str| stages[..=at].iter().any(|(name, _)| *name == stage);
    let open: Vec<_> = OPENS.iter().filter(|(stage, ..)| is_open(stage)).collect();
    let (_, area, house, map) = open[luck.below(open.len())];
    let cells = arrivals(map);
    let (x, y) = cells[luck.below(cells.len())];
    let story: String = stages[..=at].iter().map(|(_, script)| *script).collect();
    // Every fifth time they lose a fight there first, and wake up somewhere.
    let falls = if luck.below(5) == 0 {
        "run(everybody_falls);"
    } else {
        ""
    };
    let name = format!("{}, {area} {house} at {x} {y} {falls}", stages[at].0);
    let opening =
        format!("party.gold = 90; {story} set_down(Area::{area}, {house}, {x}, {y}); {falls}");
    (opening, name)
}

/// How long nothing at all may change while somebody presses buttons.
const PATIENCE: usize = 3000;

/// What the watch logs in a frame, and what in it says that something is wrong.
const WATCHED: usize = 8;
const ODD_NUMBERS: usize = 6;
const STANDS_WELL: usize = 7;

fn digest(what: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    what.hash(&mut hasher);
    hasher.finish()
}

/// Looks at a game that somebody plays by chance. Consoles have only their picture to show.
#[derive(Default)]
struct Watch {
    before: u64,
    still: usize,
    odd: usize,
    told: Vec<String>,
}

impl Watch {
    fn look(&mut self, machine: &mut dyn Machine, frame: usize) -> Result<(), String> {
        let lines = machine.take_log();
        if lines.len() >= WATCHED {
            self.told = lines[lines.len() - WATCHED..].to_vec();
            if self.told[ODD_NUMBERS] != "0" {
                return Err(self.says("a number is out of bounds"));
            }
            // The system that moves people may come before or after the watch, for one frame.
            self.odd = if self.told[STANDS_WELL] == "1" {
                0
            } else {
                self.odd + 1
            };
            if self.odd > 2 {
                return Err(self.says("somebody is inside something"));
            }
        }
        // Pictures are dear, so they are compared only now and then.
        if frame.is_multiple_of(50) {
            let now = digest((&self.told, machine.picture()));
            self.still = if now == self.before {
                self.still + 50
            } else {
                0
            };
            self.before = now;
        }
        if self.still > PATIENCE {
            Err(self.says("nothing goes on"))
        } else {
            Ok(())
        }
    }

    fn says(&self, what: &str) -> String {
        format!("{what}, with {:?}", self.told)
    }
}

/// Plays with both pads for some frames, and says what went wrong.
fn plays_by_chance(target: Target, seed: u64, frames: usize) -> Result<(), String> {
    // Neighbouring seeds begin with neighbouring numbers, which this mixes.
    let mut luck = Luck(digest(seed) | 1);
    for _ in 0..8 {
        luck.below(2);
    }
    let (opening, name) = if luck.below(3) == 0 {
        some_scene(&mut luck)
    } else {
        somewhere(&mut luck)
    };
    let mut machine = opens_with(target, &opening, include_str!("monkey.rv"));
    let mut hands = [Hand::default(), Hand::default()];
    let mut watch = Watch::default();
    for frame in 0..frames {
        let pads = [hands[0].next(&mut luck), hands[1].next(&mut luck)];
        let drawn = frame % 50 == 0;
        let run = if drawn {
            machine.step(pads)
        } else {
            machine.step_unseen(pads)
        };
        let well = run.map_err(|error| error.to_string());
        well.and_then(|()| watch.look(machine.as_mut(), frame))
            .map_err(|error| format!("{target:?}, seed {seed}, {name}, frame {frame}: {error}"))?;
    }
    Ok(())
}

/// What somebody wants to have played by hand, as `EMBERFALL_CHANCE=what:from:count`: the number
/// of the first, and how many.
pub fn asked_for(what: &str) -> Option<std::ops::Range<usize>> {
    let wanted = std::env::var("EMBERFALL_CHANCE").ok()?;
    let parts: Vec<&str> = wanted.split(':').collect();
    let [asked, from, count] = parts[..] else {
        panic!("{wanted} is not a test, a number and a count");
    };
    let from = from.parse::<usize>().expect("a number");
    let count = count.parse::<usize>().expect("a count");
    (asked == what).then(|| from..from + count)
}

/// `EMBERFALL_CHANCE=snes:200:40` plays 40 times on the Super Nintendo, with the seeds from 200
/// on, and ten times as long; `md` and `pc` do so elsewhere.
fn plays_asked_for() -> impl Iterator<Item = (Target, u64, usize)> {
    const LONG: usize = 9000;
    let machines = [
        ("pc", Target::Pc),
        ("md", Target::MegaDrive),
        ("snes", Target::Snes),
    ];
    machines.into_iter().flat_map(|(name, target)| {
        let seeds = asked_for(name).into_iter().flatten();
        seeds.map(move |seed| (target, seed as u64, LONG))
    })
}

/// The seeds that are always played come to few of the scenes, so that one of them could name
/// something that the game no longer has.
#[test]
fn chance_can_come_to_every_scene() {
    for scene in SCENES {
        let opening = before_scene(true, scene);
        let mut machine = opens_with(Target::Pc, &opening, include_str!("monkey.rv"));
        for _ in 0..60 {
            machine
                .step_unseen([Pad(0), Pad(0)])
                .unwrap_or_else(|error| panic!("{scene:?}: {error}"));
        }
    }
}

#[test]
fn whoever_presses_anything_breaks_nothing() {
    let pc = (0..16).map(|seed| (Target::Pc, seed, 3000));
    let consoles = [(Target::MegaDrive, 100, 900), (Target::Snes, 101, 900)];
    for (target, seed, frames) in pc.chain(consoles).chain(plays_asked_for()) {
        println!("{target:?}, seed {seed}");
        plays_by_chance(target, seed, frames).unwrap_or_else(|error| panic!("{error}"));
    }
}
