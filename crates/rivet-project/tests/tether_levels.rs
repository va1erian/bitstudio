//! The sections of `examples/tether` can be gone through in both directions on every machine,
//! on time, and what Hitch says in them can be read.

#[path = "tether/copy.rs"]
mod copy;
#[path = "tether/seen.rs"]
mod seen;

use std::fs;
use std::path::Path;

use copy::{Copy, ROOT, load, open_section, press, see_title};
use rivet_machine::script::Script;
use rivet_machine::{Button, Machine, Pad};
use rivet_project::Target;
use seen::wait_for;

/// Buttons for each section, from the first frame in which it is seen to its other end: from
/// the left, and from the right.
const WAYS: [[&str; 2]; 9] = [
    [
        include_str!("tether/ways/1a.keys"),
        include_str!("tether/ways/1a-back.keys"),
    ],
    [
        include_str!("tether/ways/1b.keys"),
        include_str!("tether/ways/1b-back.keys"),
    ],
    [
        include_str!("tether/ways/1c.keys"),
        include_str!("tether/ways/1c-back.keys"),
    ],
    [
        include_str!("tether/ways/2a.keys"),
        include_str!("tether/ways/2a-back.keys"),
    ],
    [
        include_str!("tether/ways/2b.keys"),
        include_str!("tether/ways/2b-back.keys"),
    ],
    [
        include_str!("tether/ways/2c.keys"),
        include_str!("tether/ways/2c-back.keys"),
    ],
    [
        include_str!("tether/ways/3a.keys"),
        include_str!("tether/ways/3a-back.keys"),
    ],
    [
        include_str!("tether/ways/3b.keys"),
        include_str!("tether/ways/3b-back.keys"),
    ],
    [
        include_str!("tether/ways/3c.keys"),
        include_str!("tether/ways/3c-back.keys"),
    ],
];
const NAMES: [&str; 9] = ["1a", "1b", "1c", "2a", "2b", "2c", "3a", "3b", "3c"];
/// The section with the machine, and the frames until its last words are written.
const MACHINE: usize = 8;
const ENDING: u32 = 160;
/// Until an emulator has written what a game saves.
const SAVING: u32 = 120;
/// As in `src/calls.rv`.
const MOST_CALLS: usize = 6;
const LONGEST: usize = 24;
/// Until the robot gets to the second beacon of the first section, and for how long it then waits.
const AT_BEACON: u32 = 200;
const READ: u32 = 200;

/// Presses the buttons of a list until its last entry.
fn play(machine: &mut dyn Machine, keys: &str) {
    let script = Script::parse(keys).expect("a script");
    let last = keys.lines().last().and_then(|line| line.split(' ').next());
    let end: u32 = last.and_then(|frame| frame.parse().ok()).expect("a frame");
    for frame in 0..end {
        machine.step(script.pads(frame)).expect("it runs");
    }
}

fn does_sections(target: Target, back: bool) {
    let game = Copy::new(&format!("ways-{}-{back}", target.title()), &[]);
    for (section, ways) in WAYS.iter().enumerate() {
        println!("{}, {}, {back}", target.title(), NAMES[section]);
        let mut machine = game.load(target);
        let machine = machine.as_mut();
        open_section(machine, section, back);
        play(machine, ways[usize::from(back)]);
        if section == MACHINE && !back {
            // The last words stand until somebody has read them.
            for _ in 0..ENDING {
                machine.step([Pad(0); 2]).expect("it runs");
            }
            press(machine, Button::Start);
        }
        next_picture(machine);
    }
}

#[test]
fn every_section_can_be_done_on_the_pc() {
    does_sections(Target::Pc, false);
}

#[test]
fn every_section_can_be_done_on_the_mega_drive() {
    does_sections(Target::MegaDrive, false);
}

#[test]
fn every_section_can_be_done_on_the_super_nintendo() {
    does_sections(Target::Snes, false);
}

#[test]
fn every_section_can_be_done_backwards_on_the_pc() {
    does_sections(Target::Pc, true);
}

#[test]
fn every_section_can_be_done_backwards_on_the_mega_drive() {
    does_sections(Target::MegaDrive, true);
}

#[test]
fn every_section_can_be_done_backwards_on_the_super_nintendo() {
    does_sections(Target::Snes, true);
}

/// Waits for the next picture, which comes after a dark one.
fn next_picture(machine: &mut dyn Machine) {
    wait_for(machine, true);
    wait_for(machine, false);
}

/// From power on through the first level: a new game goes to the first roof at once. Its time
/// and the level that comes next are there after the machine was off.
fn does_a_level(target: Target) {
    let mut machine = load(Path::new(ROOT), target);
    let first = machine.as_mut();
    see_title(first);
    press(first, Button::Start);
    next_picture(first);
    press(first, Button::Start);
    for ways in &WAYS[..3] {
        next_picture(first);
        play(first, ways[0]);
    }
    next_picture(first);
    if target == Target::Pc {
        let said = first.take_log();
        let time = said.first().and_then(|time| time.parse().ok());
        let time: u32 = time.expect("a time");
        assert_eq!(said.len(), 1, "{said:?}");
        assert!((1500..6000).contains(&time), "{time} frames");
    }
    // An emulator hands it over a little later.
    for _ in 0..SAVING {
        first.step([Pad(0); 2]).expect("it runs");
    }
    let saved = first.take_save().expect("it is saved");

    let mut machine = load(Path::new(ROOT), target);
    let again = machine.as_mut();
    let new = slots(again);
    let mut machine = load(Path::new(ROOT), target);
    let again = machine.as_mut();
    again.insert_save(&saved);
    let old = slots(again);
    assert!(old != new, "{}: the slot looks empty", target.title());
    // To the map, and to the second level, which is chosen there.
    press(again, Button::Start);
    next_picture(again);
    press(again, Button::A);
    next_picture(again);
    play(again, WAYS[3][0]);
    next_picture(again);
}

/// The picture of the slots, without what moves.
fn slots(machine: &mut dyn Machine) -> Vec<u8> {
    see_title(machine);
    press(machine, Button::Start);
    next_picture(machine);
    let row = machine.size().0 as usize * 4;
    machine.picture()[row * 90..row * 112].to_vec()
}

#[test]
fn a_level_is_kept_on_the_pc() {
    does_a_level(Target::Pc);
}

#[test]
fn a_level_is_kept_on_the_mega_drive() {
    does_a_level(Target::MegaDrive);
}

#[test]
fn a_level_is_kept_on_the_super_nintendo() {
    does_a_level(Target::Snes);
}

/// Whoever turns the machine off while the names go by has done the last level all the same.
#[test]
fn the_last_level_is_kept_before_the_scene_after_it() {
    let game = Copy::new("scene", &[]);
    let mut machine = game.load(Target::Pc);
    let first = machine.as_mut();
    open_section(first, MACHINE, false);
    play(first, WAYS[MACHINE][0]);
    for _ in 0..ENDING {
        first.step([Pad(0); 2]).expect("it runs");
    }
    press(first, Button::Start);
    next_picture(first);
    let saved = first.take_save().expect("it is saved");
    let new = slots(game.load(Target::Pc).as_mut());
    let mut machine = game.load(Target::Pc);
    machine.insert_save(&saved);
    assert!(slots(machine.as_mut()) != new, "the slot looks empty");
}

/// White pixels where Hitch and the pause write, but for the right side, where cells turn.
fn said(machine: &dyn Machine) -> usize {
    let width = machine.size().0 as usize;
    let rows = machine.picture().chunks(width * 4).skip(40).take(70);
    rows.flat_map(|row| row[..width / 3 * 8].chunks(4))
        .filter(|pixel| pixel[..3].iter().all(|part| *part > 240))
        .count()
}

/// The letters that Hitch has written, and the level, are as they were after a pause.
fn a_pause_leaves_nothing_behind(target: Target) {
    let game = Copy::new(&format!("pause-{}", target.title()), &[]);
    let mut machine = game.load(target);
    let machine = machine.as_mut();
    open_section(machine, 0, false);
    // To the second beacon, and until all is said.
    let script = Script::parse(WAYS[0][0]).expect("a script");
    for frame in 0..AT_BEACON + READ {
        let pads = if frame < AT_BEACON {
            script.pads(frame)
        } else {
            [Pad(0); 2]
        };
        machine.step(pads).expect("it runs");
    }
    let before = said(machine);
    assert!(before > 200, "{before} white pixels");
    press(machine, Button::Start);
    let paused = said(machine);
    assert!(paused != before, "no pause");
    press(machine, Button::Start);
    machine.step([Pad(0); 2]).expect("it runs");
    assert_eq!(said(machine), before, "{}", target.title());
}

#[test]
fn a_pause_leaves_nothing_behind_on_the_pc() {
    a_pause_leaves_nothing_behind(Target::Pc);
}

#[test]
fn a_pause_leaves_nothing_behind_on_the_mega_drive() {
    a_pause_leaves_nothing_behind(Target::MegaDrive);
}

#[test]
fn a_pause_leaves_nothing_behind_on_the_super_nintendo() {
    a_pause_leaves_nothing_behind(Target::Snes);
}

/// The levels may lose cells after somebody has found them all.
#[test]
fn a_saved_game_with_too_many_cells_opens_the_map() {
    let game = Copy::new("older", &[("older.rv", include_str!("tether/older.rv"))]);
    let mut machine = game.load(Target::Pc);
    see_title(machine.as_mut());
    press(machine.as_mut(), Button::Up);
    next_picture(machine.as_mut());
}

fn source(name: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join("src").join(name)).expect("a source")
}

/// The number that a constant is given in a source.
fn constant(source: &str, name: &str) -> usize {
    let line = source
        .lines()
        .find(|line| line.starts_with(&format!("let {name}:")));
    let value = line.and_then(|line| line.split("= ").nth(1));
    let value = value.and_then(|value| value.trim_end_matches(';').parse().ok());
    value.unwrap_or_else(|| panic!("no {name}"))
}

/// What is written in quotes.
fn quoted(source: &str) -> Vec<&str> {
    let code = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"));
    code.flat_map(|line| line.split('"').skip(1).step_by(2))
        .collect()
}

/// The rows of a map, and the column and row of the ground below each beacon, by its number.
fn section(name: &str) -> (Vec<Vec<bool>>, Vec<(usize, usize)>) {
    let path = format!("{ROOT}/maps/dusk/{name}.map");
    let text = fs::read_to_string(path).expect("a map");
    let lines = text
        .lines()
        .skip_while(|line| !line.starts_with("map "))
        .skip(1);
    let rows = lines
        .take(16)
        .map(|line| line.split_whitespace().map(|cell| cell != ".").collect());
    let mut beacons = Vec::new();
    for line in text
        .lines()
        .filter(|line| line.starts_with("thing beacon "))
    {
        let numbers = line.split([' ', '=']).filter_map(|part| part.parse().ok());
        let numbers: Vec<usize> = numbers.collect();
        beacons.push((numbers[2], (numbers[0], numbers[1])));
    }
    beacons.sort_unstable();
    let count = beacons.len();
    assert!(
        beacons.iter().map(|(number, _)| *number).eq(1..=count),
        "{name}"
    );
    (
        rows.collect(),
        beacons.into_iter().map(|(_, place)| place).collect(),
    )
}

/// The letters take the place of what the level has there, and nothing else is to be lost.
#[test]
fn what_hitch_says_stands_in_the_air() {
    let calls = source("calls.rv");
    let above = constant(&calls, "ABOVE");
    let aside = constant(&calls, "ASIDE");
    let words = quoted(&calls);
    assert_eq!(words.len(), NAMES.len() * MOST_CALLS * 2);
    for (name, words) in NAMES.iter().zip(words.chunks(MOST_CALLS * 2)) {
        let (rows, beacons) = section(name);
        assert!(beacons.len() <= MOST_CALLS, "{name}");
        for (number, two) in words.chunks(2).enumerate() {
            for (line, words) in two
                .iter()
                .enumerate()
                .filter(|(_, words)| !words.is_empty())
            {
                let (x, y) = beacons[number];
                assert!(words.len() <= LONGEST, "{words}");
                let row = (y / 8 - above + line * 2) / 2;
                for letter in 0..words.len() {
                    let column = (x / 8 - aside + letter) / 2;
                    assert!(!rows[row][column], "{name}, beacon {}: {words}", number + 1);
                }
            }
        }
    }
}

/// What the lamp on the moon says, letter by letter.
#[test]
fn the_lamp_on_the_moon_can_be_read() {
    const CODE: [(&str, char); 6] = [
        (".-..", 'L'),
        (".", 'E'),
        ("-", 'T'),
        ("--.", 'G'),
        ("---", 'O'),
        ("...", 'S'),
    ];
    let sky = source("sky.rv");
    let list = sky
        .split("let BLINKS")
        .nth(1)
        .and_then(|rest| rest.split(']').nth(1));
    let numbers = list.expect("a list").split(|c: char| !c.is_ascii_digit());
    let units: Vec<u32> = numbers.filter_map(|unit| unit.parse().ok()).collect();
    let mut said = String::new();
    let mut marks = String::new();
    for pair in units.chunks(2) {
        marks.push(if pair[0] == 3 { '-' } else { '.' });
        if pair[1] >= 3 {
            let letter = CODE
                .iter()
                .find(|(code, _)| *code == marks)
                .expect("a letter");
            said.push(letter.1);
            marks.clear();
        }
        if pair[1] >= 7 {
            said.push(' ');
        }
    }
    assert_eq!(said, "LET GO ");
}

/// Nobody else says it before the end of the game.
#[test]
fn nobody_says_it_aloud() {
    for file in fs::read_dir(Path::new(ROOT).join("src")).expect("a folder") {
        let name = file
            .expect("a file")
            .file_name()
            .into_string()
            .expect("a name");
        for words in quoted(&source(&name)) {
            assert!(!words.contains("LET GO"), "{name}: {words}");
        }
    }
}
