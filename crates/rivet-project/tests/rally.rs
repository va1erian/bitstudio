//! Clay Rally: the scenery drawn while a car drives, the speed, the best laps, and who wins. The
//! rules of a race, items and rivals have tests in Rivet, in `examples/rally/tests`.

#[path = "rally/laps.rs"]
mod laps;
#[path = "rally/lying.rs"]
mod lying;
#[path = "rally/people.rs"]
mod people;
#[path = "rally/rest.rs"]
mod rest;
#[path = "rally/scenery.rs"]
mod scenery;
#[path = "rally/slides.rs"]
mod slides;

use rivet_machine::script::Script;
use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Project, Target};
use std::path::{Path, PathBuf};

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/rally");
/// From the first picture of the cars at the start until all of them move the world by a
/// pixel in each frame.
const STARTING: u32 = 240;
/// More than once along the road.
const LAP: u32 = 2700;

fn start(project: &Path, target: Target) -> Box<dyn Machine> {
    let project = Project::open(project).expect("a manifest");
    let game = project.build(target).expect("it builds");
    game.machine().expect("it loads")
}

fn step(machine: &mut dyn Machine, pad: Pad) {
    machine.step([pad, Pad(0)]).expect("it runs");
}

/// The pixels of a picture.
fn pixels(picture: &[u8]) -> std::slice::Iter<'_, [u8; 4]> {
    picture.as_chunks().0.iter()
}

fn is_dark(machine: &dyn Machine) -> bool {
    pixels(machine.picture()).all(|pixel| pixel[..3].iter().all(|&level| level < 8))
}

/// The first picture of the race that begins when nobody touches the title.
fn demonstration(copy: &Path, target: Target) -> Box<dyn Machine> {
    until_the_race(start(copy, target), Pad(0))
}

/// Takes the luck out of a copy: all days are alike, Diego slides in every corner, and what
/// is in a lump hangs on the time of the race.
/// `random` hangs on the time since the machine was turned on, and they load at their own pace.
fn without_luck(copy: &Path) {
    replace(copy, "tempers.rv", "DAYS: u16 = 3;", "DAYS: u16 = 0;");
    replace(
        copy,
        "tempers.rv",
        "MISTAKES: u16 = 8;",
        "MISTAKES: u16 = 1;",
    );
    replace(copy, "items.rv", "random(8)", "(frames & 7)");
}

/// The same for somebody who holds these buttons at the title.
fn until_the_race(mut machine: Box<dyn Machine>, pad: Pad) -> Box<dyn Machine> {
    for (dark, held) in [(true, Pad(0)), (false, pad), (true, Pad(0))] {
        while is_dark(&*machine) == dark {
            step(&mut *machine, held);
        }
    }
    machine
}

/// Chooses the track that the title shows first.
fn choose_track(copy: &Path, number: u16) {
    let chosen = format!("number: u16 = {number}");
    replace(copy, "places.rv", "number: u16 = 0", &chosen);
}

/// Whether two pixels are the same, as far as machines with other levels can show it.
fn alike(a: &[u8], b: &[u8]) -> bool {
    a[..3].iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 24)
}

/// A copy of the game with a system that logs, in a folder of this name.
fn with_spy(name: &str, spy: &str) -> PathBuf {
    let copy = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    // One from an older test run may have files that the game has no more.
    if copy.exists() {
        std::fs::remove_dir_all(&copy).expect("an empty place");
    }
    for folder in ["", "gfx", "maps", "samples", "src"] {
        let to = copy.join(folder);
        std::fs::create_dir_all(&to).expect("a folder");
        for file in std::fs::read_dir(Path::new(GAME).join(folder)).expect("the game") {
            let file = file.expect("a file");
            if file.file_type().expect("its type").is_file() {
                std::fs::copy(file.path(), to.join(file.file_name())).expect("a copy");
            }
        }
    }
    // Systems run in the order of their files.
    std::fs::write(copy.join("src/zz_spy.rv"), spy).expect("the spy");
    copy
}

fn logged(machine: &mut dyn Machine) -> Vec<i32> {
    let log = machine.take_log();
    let last_word = |line: &String| line.split_whitespace().last().map(str::parse);
    log.iter()
        .map(|line| last_word(line).expect("a word").expect("a number"))
        .collect()
}

/// Replaces something that a source of a copied game has once.
fn replace(copy: &Path, file: &str, old: &str, new: &str) {
    let file = copy.join("src").join(file);
    let source = std::fs::read_to_string(&file).expect("a source");
    assert_eq!(source.matches(old).count(), 1, "{old}");
    std::fs::write(&file, source.replace(old, new)).expect("a copy");
}
