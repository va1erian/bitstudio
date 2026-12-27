//! At every crystal, at every stage of the story: whoever saves, switches off and goes on finds
//! everything as it was: who stands where, what is shut, song, light and night.

use rivet_machine::{Button, Machine, Pad};
use rivet_project::Target;

use super::opens_with;
use super::stages::{Stage, stages};

/// From which stage on the party comes to each crystal, in the order of their numbers.
const FROM: [&str; 15] = [
    "the start",
    "across the sea",
    "the start",
    "the start",
    "the captain opens the castle",
    "the gate in the cave is open",
    "across the sea",
    "the start",
    "the Glass Road",
    "the lamp, fourth floor",
    "the Slag Road",
    "the valve",
    "Low Harbour",
    "Hearthrow",
    "Vail is beaten",
];
/// The first stage without any fire, and the one after the last; which crystals are open then.
const DARK: (&str, &str) = ("all fires are out", "the brazier is lit again");
const OPEN_IN_THE_DARK: [(&str, &str, &[usize]); 5] = [
    (
        "all fires are out",
        "at the gate, for the first time",
        &[0, 2],
    ),
    ("the gate has held", "Lyra turns a page", &[4]),
    ("Lyra turns a page", "Finn follows the trail", &[4]),
    ("Finn follows the trail", "the bench", &[3]),
    ("the lantern", "the brazier is lit again", &[2, 7]),
];

const DECLARATIONS: [&str; 2] = [include_str!("saves.rv"), include_str!("continues.rv")];
const END_OF_ONE: i32 = -1000;
const END_OF_ALL: i32 = -2000;

fn position(stages: &[Stage], name: &str) -> usize {
    let found = stages.iter().position(|(other, _)| *other == name);
    found.unwrap_or_else(|| panic!("no stage is called {name}"))
}

/// The crystals at which somebody can save at a stage.
fn open_at(stages: &[Stage], at: usize) -> Vec<usize> {
    let from = |name: &str| position(stages, name);
    if (from(DARK.0)..from(DARK.1)).contains(&at) {
        let mut spans = OPEN_IN_THE_DARK.iter();
        let span = spans.find(|(first, end, _)| (from(first)..from(end)).contains(&at));
        return span.map_or(Vec::new(), |(.., crystals)| crystals.to_vec());
    }
    (0..FROM.len())
        .filter(|crystal| from(FROM[*crystal]) <= at)
        .collect()
}

/// Runs until the game has said all, and reads on meanwhile. Gives what it told, and each save.
fn hears(machine: &mut dyn Machine, end: i32) -> Vec<(Vec<i32>, Option<Vec<u8>>)> {
    let mut parts = Vec::new();
    let mut part = Vec::new();
    let mut save = None;
    for frame in 0..40_000 {
        let mut pad = Pad(0);
        pad.set(Button::A, frame % 8 < 2);
        machine.step_unseen([pad, Pad(0)]).expect("it runs");
        save = machine.take_save().or(save);
        for line in machine.take_log() {
            match line.parse().expect("a number") {
                END_OF_ALL => return parts,
                END_OF_ONE => {
                    parts.push((std::mem::take(&mut part), save.clone()));
                    if end == END_OF_ONE {
                        return parts;
                    }
                }
                number => part.push(number),
            }
        }
    }
    panic!("it does not get there: {part:?}");
}

/// Saves at each crystal that is open at one stage, and goes on from each.
fn goes_on_as_before(stages: &[Stage], at: usize) -> Vec<String> {
    let crystals = open_at(stages, at);
    if crystals.is_empty() {
        return Vec::new();
    }
    let story: String = stages[..=at].iter().map(|(_, script)| *script).collect();
    let declarations = format!(
        "{} let SEEN_CRYSTALS: [i16; {}] = {crystals:?};",
        DECLARATIONS.concat(),
        crystals.len()
    );
    let opening = format!("if recall(0) {{ go_on_and_tell(); return; }} {story} visit_next();");
    let mut machine = opens_with(Target::Pc, &opening, &declarations);
    let before = hears(machine.as_mut(), END_OF_ALL);
    let mut wrong = Vec::new();
    for (crystal, (told, save)) in crystals.iter().zip(before) {
        machine.insert_save(&save.expect("a save"));
        machine.reset();
        let after = hears(machine.as_mut(), END_OF_ONE).remove(0).0;
        let other = |(at, (a, b)): (usize, (&i32, &i32))| (a != b).then_some((at, *a, *b));
        let other: Vec<_> = told
            .iter()
            .zip(&after)
            .enumerate()
            .skip(1)
            .filter_map(other)
            .collect();
        if !other.is_empty() {
            wrong.push(format!("{}, crystal {crystal}: {other:?}", stages[at].0));
        }
    }
    wrong
}

#[test]
fn whoever_goes_on_finds_everything_as_it_was() {
    let mut wrong = Vec::new();
    // Each takes a compiler and many ways, so each order of the cities has a fifth of them.
    for (oster_first, first) in [(false, 0), (true, 2)] {
        let stages = stages(oster_first);
        for at in (first..stages.len()).step_by(5) {
            wrong.extend(goes_on_as_before(&stages, at));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
