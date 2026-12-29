//! Goes to everybody there is, at each stage of the story, and says yes and no to them: every
//! side story is begun before its chapter ends, after that, and as late as it can be.
//!
//! What the stories make of it is told as the stages at which each flag can still be set.

use std::collections::{BTreeMap, BTreeSet};

use rivet_machine::{Button, Pad};
use rivet_project::Target;

use super::bot::{bell, flag_names};
use super::console::members;
use super::monkey::{Luck, OPENS, asked_for};
use super::opens_with;
use super::stages::{arrivals, stages};

/// How many frames a talk, or a fight, may take at most.
const PATIENCE: usize = 40_000;
/// What `monkey.rv` tells first: whether numbers are odd, and whether the leader stands well.
const ODD_NUMBERS: usize = 6;
/// Then come the flags, twenty in a number, the place, and how long nobody has talked.
const FLAGS: std::ops::Range<usize> = 8..18;
const PLACE: usize = 18;
const IDLE: usize = 19;
/// Where the boat is before Saltmere.
const BOAT: usize = 22;
const TOLD: usize = 24;
/// Which debts are open and which are paid, a bit for each.
const OPEN: usize = 20;
const PAID: usize = 21;
const VIEW: usize = 0;
const STRAIT: i32 = 4;

/// The numbers of the houses that are behind one map, by the one that `OPENS` names.
fn houses(one: i32) -> std::ops::Range<i32> {
    match one {
        0 => 0..1,
        1 => 0..8,
        8 => 8..16,
        16 => 16..23,
        24 => 23..30,
        _ => 30..33,
    }
}

/// One of the two orders of the cities, a stage in it, and whether all debts have been made.
type Moment = (bool, usize, bool);

/// The opening at a stage, a script that leads from place to place, and how many there are.
fn round((oster_first, at, owing): Moment) -> (String, String, usize) {
    let stages = stages(oster_first);
    let is_open = |stage: &str| stages[..=at].iter().any(|(name, _)| *name == stage);
    let places: Vec<String> = OPENS
        .iter()
        .filter(|(stage, ..)| is_open(stage))
        .flat_map(|(_, area, house, map)| {
            let (x, y) = arrivals(map)[0];
            houses(*house).map(move |house| format!("set_down(Area::{area}, {house}, {x}, {y});"))
        })
        .collect();
    let count = places.len();
    let arms: String = places
        .iter()
        .enumerate()
        .map(|(i, place)| format!("{i} => {{ {place} }}\n"))
        .collect();
    let declarations = format!(
        "{}{}
        fn next_place() {{ match round_place % {count} {{ {arms} _ => {{}} }} }}",
        include_str!("monkey.rv"),
        include_str!("gossip.rv")
    );
    let story: String = stages[..=at].iter().map(|(_, script)| *script).collect();
    let debts = if owing {
        "for debt in Debt { owed[debt] = Owed::Open; }"
    } else {
        ""
    };
    let opening = format!(
        "party.gold = 900; for i in 0..3 {{ hero.level[i] = 12; hero.most_hp[i] = 400; hero.hp[i] = 400; }}
        {story} {debts} set_down(Area::Village, 0, 21, 31);"
    );
    (opening, declarations, count)
}

/// Before Saltmere a bell draws the boat to its side, and only one way leads in.
fn ring(boat: &[i32], frame: usize) -> Pad {
    let mut pad = Pad(0);
    if frame % 8 < 3 {
        pad.set(bell(boat[0], boat[1]), true);
    }
    pad
}

/// Mostly yes, sometimes no, and now and then another line.
fn answer(luck: &mut Luck, frame: usize, pad: &mut Pad) {
    match frame % 8 {
        0 => {
            let button = match luck.below(20) {
                0..=13 => Button::A,
                14..=16 => Button::B,
                17 => Button::Down,
                18 => Button::Right,
                _ => Button::Up,
            };
            *pad = Pad(0);
            pad.set(button, true);
        }
        3 => *pad = Pad(0),
        _ => {}
    }
}

/// The flags that are set when everybody has been talked to, and what became of the debts, by their
/// names; or what went wrong.
fn gossip(moment: Moment, seed: u64, rounds: usize) -> Result<BTreeSet<String>, String> {
    let (opening, declarations, places) = round(moment);
    let mut machine = opens_with(Target::Pc, &opening, &declarations);
    let mut luck = Luck(seed * 7919 + 1);
    let mut pad = Pad(0);
    let mut told = vec![0; TOLD];
    let mut busy = 0;
    let (mut first, mut frame) = (None, 0);
    // Many a story goes on only after one was elsewhere.
    while told[PLACE] < (places * rounds) as i32 {
        frame += 1;
        if told[VIEW] == STRAIT {
            pad = ring(&told[BOAT..], frame);
        } else {
            answer(&mut luck, frame, &mut pad);
        }
        let wrong = |what: &str, told: &[i32]| {
            Err(format!(
                "{moment:?}, seed {seed}, frame {frame}: {what}, {told:?}"
            ))
        };
        if let Err(error) = machine.step_unseen([pad, Pad(0)]) {
            return wrong(&error.to_string(), &told);
        }
        let lines = machine.take_log();
        if lines.len() < TOLD {
            continue;
        }
        told = lines[lines.len() - TOLD..]
            .iter()
            .map(|line| line.parse().expect("a number"))
            .collect();
        if told[PLACE] < 0 {
            // The opening may still be on its way.
            first = Some(told[FLAGS].to_vec());
        }
        if told[ODD_NUMBERS] != 0 {
            return wrong("a number is out of bounds", &told);
        }
        busy = if told[IDLE] > 0 { 0 } else { busy + 1 };
        if busy > PATIENCE {
            return wrong("it does not end", &told);
        }
    }
    let is_set = |words: &[i32], flag: usize| words[flag / 20] >> (flag % 20) & 1 != 0;
    let first = first.expect("it began");
    let new = flag_names()
        .enumerate()
        .filter(|(i, _)| is_set(&told[FLAGS], *i) && !is_set(&first, *i))
        .map(|(_, name)| name.to_owned());
    let debts = members("notebook.rv", "Debt");
    let debts = debts.iter().enumerate().flat_map(|(i, debt)| {
        let is = |bits: i32, what| (bits >> i & 1 != 0).then(|| format!("{what} {debt}"));
        [is(told[OPEN], "open"), is(told[PAID], "paid")]
    });
    Ok(new.chain(debts.flatten()).collect())
}

/// One stage of each chapter from the second on, late in it.
const LATE: [&str; 9] = [
    "the flame is back",
    "the boy is ashore",
    "the coat is off",
    "Oster is done",
    "the book",
    "the brooms",
    "the lantern",
    "three cities",
    "the walk home",
];

/// Whatever is answered, each talk has an end, and leaves the party whole.
#[test]
fn everybody_can_be_talked_to_at_any_time() {
    if let Some(wanted) = asked_for("gossip") {
        all_stages(wanted);
        return;
    }
    for (at, (name, _)) in stages(true).iter().enumerate() {
        if LATE.contains(name) {
            gossip((true, at, false), 1, 1).unwrap_or_else(|error| panic!("{name}: {error}"));
        }
    }
}

/// `EMBERFALL_CHANCE=gossip:0:4` goes three times to everybody at every stage, with four seeds,
/// and tells at which stages each side story still goes on.
fn all_stages(seeds: std::ops::Range<usize>) {
    for oster_first in [false, true] {
        let mut all: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        for (at, (name, _)) in stages(oster_first).iter().enumerate() {
            println!("{at} {name}");
            // Every other one goes on with what was begun long ago.
            for seed in seeds.clone() {
                let moment = (oster_first, at, seed % 2 == 1);
                let set = gossip(moment, seed as u64, 3)
                    .unwrap_or_else(|error| panic!("{name}: {error}"));
                for flag in set {
                    let flag = if moment.2 {
                        format!("{flag}, owed before")
                    } else {
                        flag
                    };
                    all.entry(flag).or_default().insert(at);
                }
            }
        }
        for (flag, at) in all {
            println!("{flag} {at:?}");
        }
    }
}
