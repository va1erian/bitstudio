//! The robot of `examples/tether` gets through its level, on time.

use std::fs;
use std::path::{Path, PathBuf};

use rivet_machine::record::Recorder;
use rivet_machine::script::Script;
use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Project, Target};

/// Buttons from the first frame in which the level is seen, up to the hook in the
/// machine at its end. It only gets there if no frame comes late: the robot would then
/// be elsewhere when a button is pressed.
const RUN: &str = include_str!("tether/run.keys");
/// Until the machine is broken and the words are written.
const ENDING: u32 = 120;
const NONE: [Pad; 2] = [Pad(0); 2];
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/tether");
/// Logs -1 for each bend of the cable that no solid holds.
const CHECK: &str = include_str!("tether/check.rv");
/// Makes small mistakes, and logs which are forgiven.
const FORGIVES: &str = include_str!("tether/forgives.rv");

/// A copy of the game with one more file in it, gone when dropped.
struct Checked(PathBuf);

impl Checked {
    fn new(name: &str, source: &str) -> Checked {
        let folder = format!("rivet-tether-{name}-{}", std::process::id());
        let to = std::env::temp_dir().join(folder);
        let _ = fs::remove_dir_all(&to);
        for folder in ["src", "gfx", "maps", "samples"] {
            fs::create_dir_all(to.join(folder)).expect("a folder");
            for file in fs::read_dir(Path::new(ROOT).join(folder)).expect("a folder") {
                let file = file.expect("a file");
                fs::copy(file.path(), to.join(folder).join(file.file_name())).expect("a copy");
            }
        }
        fs::copy(Path::new(ROOT).join("rivet.toml"), to.join("rivet.toml")).expect("a copy");
        fs::write(to.join("src").join(name), source).expect("a file");
        Checked(to)
    }
}

impl Drop for Checked {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn load(root: &Path, target: Target) -> Box<dyn Machine> {
    let project = Project::open(root).expect("a manifest");
    let game = project.build(target).expect("it builds");
    game.machine().expect("it loads")
}

fn is_dark(machine: &dyn Machine) -> bool {
    let mut parts = machine.picture().iter().enumerate();
    parts.all(|(i, &part)| i % 4 == 3 || part < 8)
}

/// Steps until the picture is dark, or no longer is.
fn wait_for(machine: &mut dyn Machine, dark: bool) {
    for _ in 0..600 {
        machine.step(NONE).expect("it runs");
        if is_dark(machine) == dark {
            return;
        }
    }
    panic!("the picture stays as it is");
}

/// From power on to the first picture of the level.
fn begin(machine: &mut dyn Machine) {
    wait_for(machine, true);
    wait_for(machine, false);
    let mut start = Pad(0);
    start.set(Button::Start, true);
    for frame in 0..30 {
        let pad = if frame < 20 { Pad(0) } else { start };
        machine.step([pad, Pad(0)]).expect("it runs");
    }
    wait_for(machine, true);
    wait_for(machine, false);
}

/// White pixels where the last words stand: rows 11 to 15 of the cells.
fn letters(machine: &dyn Machine) -> usize {
    let row = machine.size().0 as usize * 4;
    let words = &machine.picture()[row * 80..row * 136];
    let pixels = words.chunks(4);
    pixels
        .filter(|p| p[..3].iter().all(|part| *part > 240))
        .count()
}

fn saves_the_world(machine: &mut dyn Machine, target: Target) {
    begin(machine);
    let script = Script::parse(RUN).expect("a script");
    let last = RUN.lines().last().expect("an entry");
    let end = last.split(' ').next().and_then(|frame| frame.parse().ok());
    let end: u32 = end.expect("a frame");
    for frame in 0..end {
        machine.step(script.pads(frame)).expect("it runs");
    }
    let before = letters(machine);
    for _ in 0..ENDING {
        machine.step(NONE).expect("it runs");
    }
    let after = letters(machine);
    assert!(
        after > before + 600,
        "{}: {before} white pixels, then {after}",
        target.title()
    );
}

#[test]
fn it_ends_on_the_pc() {
    let mut machine = load(Path::new(ROOT), Target::Pc);
    saves_the_world(machine.as_mut(), Target::Pc);
}

#[test]
fn it_ends_on_the_mega_drive() {
    let mut machine = load(Path::new(ROOT), Target::MegaDrive);
    saves_the_world(machine.as_mut(), Target::MegaDrive);
}

#[test]
fn it_ends_on_the_super_nintendo() {
    let mut machine = load(Path::new(ROOT), Target::Snes);
    saves_the_world(machine.as_mut(), Target::Snes);
}

/// The whole way through the level, written down from power on, ends as it did when it
/// is played again, and has the time in it that the game took.
#[test]
fn a_recorded_run_can_be_played_again() {
    let path = std::env::temp_dir().join(format!("rivet-tether-{}.keys", std::process::id()));
    let _ = fs::remove_file(&path);
    let played = load(Path::new(ROOT), Target::Pc);
    let mut played = Recorder::new(played, &path);
    saves_the_world(&mut played, Target::Pc);
    let said = played.take_log();
    let picture = played.picture().to_vec();
    played.reset();

    let list = fs::read_to_string(&path).expect("a list");
    fs::remove_file(&path).expect("the list is there");
    let last = list.lines().last().expect("an entry");
    let frames = last.split(' ').nth(1).and_then(|frame| frame.parse().ok());
    let script = Script::parse(&list).expect("a script");
    let mut machine = load(Path::new(ROOT), Target::Pc);
    for frame in 0..frames.expect("the length") {
        machine.step(script.pads(frame)).expect("it runs");
    }
    assert!(machine.picture() == picture, "another picture");
    assert_eq!(machine.take_log(), said);
    assert_eq!(said.len(), 1, "the frames under way");
    assert!(list.contains(&format!(": {}\n", said[0])), "{list}");
}

/// Minutes of buttons without a plan break no rule that the virtual machine checks, and
/// the cable lets go of a corner when it swings back.
#[test]
fn any_buttons_are_fine() {
    let folder = Checked::new("check.rv", CHECK);
    let mut machine = load(&folder.0, Target::Pc);
    begin(machine.as_mut());
    let mut chance: u32 = 0x2545_F491;
    let mut pad = Pad(0);
    for frame in 0..14_400 {
        if frame % 12 == 0 {
            chance ^= chance << 13;
            chance ^= chance >> 17;
            chance ^= chance << 5;
            // Mostly to the right, and mostly with the hook out.
            pad.set(Button::Right, chance & 3 != 0);
            pad.set(Button::Left, chance & 3 == 0);
            pad.set(Button::B, chance >> 4 & 3 != 0);
            pad.set(Button::A, chance >> 8 & 3 == 0);
            pad.set(Button::Up, chance >> 12 & 3 == 0);
            pad.set(Button::Down, chance >> 16 & 7 == 0);
        }
        machine.step([pad, Pad(0)]).expect("it runs");
        let said = machine.take_log();
        let bent = said.iter().find(|line| *line == "-1");
        assert_eq!(bent, None, "in frame {frame}");
    }
}

/// The robot gets around corners that it just misses, and buttons may come a few frames
/// early or late.
#[test]
fn small_mistakes_are_forgiven() {
    let folder = Checked::new("forgives.rv", FORGIVES);
    let mut machine = load(&folder.0, Target::Pc);
    begin(machine.as_mut());
    assert_eq!(machine.take_log(), ["1", "2", "1", "2", "1", "2", "1", "2"]);

    let mut pad = Pad(0);
    pad.set(Button::Down, true);
    machine.step([pad, Pad(0)]).expect("it runs");
    pad = Pad(0);
    pad.set(Button::B, true);
    for _ in 0..10 {
        machine.step([pad, Pad(0)]).expect("it runs");
    }
    assert!(!machine.take_log().is_empty(), "the hook is not thrown");
}
