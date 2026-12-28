//! The game with more files in it, and the way to its sections.

use std::fs;
use std::path::{Path, PathBuf};

use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Project, Target};

use super::seen::wait_for;

pub const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/tether");
/// Opens any section from the title.
const PROBE: &str = include_str!("probe.rv");
const FOLDERS: [&str; 6] = ["src", "gfx", "maps", "maps/rooms", "maps/dusk", "samples"];

/// A copy of the game with the probe and more files in it, gone when dropped.
pub struct Copy(PathBuf);

impl Copy {
    pub fn new(name: &str, more: &[(&str, &str)]) -> Copy {
        let folder = format!("rivet-tether-{name}-{}", std::process::id());
        let to = std::env::temp_dir().join(folder);
        let _ = fs::remove_dir_all(&to);
        for folder in FOLDERS {
            fs::create_dir_all(to.join(folder)).expect("a folder");
            for file in fs::read_dir(Path::new(ROOT).join(folder)).expect("a folder") {
                let file = file.expect("a file");
                if file.path().is_dir() {
                    continue;
                }
                fs::copy(file.path(), to.join(folder).join(file.file_name())).expect("a copy");
            }
        }
        fs::copy(Path::new(ROOT).join("rivet.toml"), to.join("rivet.toml")).expect("a copy");
        for (name, source) in [("probe.rv", PROBE)].iter().chain(more) {
            fs::write(to.join("src").join(name), source).expect("a file");
        }
        Copy(to)
    }

    pub fn load(&self, target: Target) -> Box<dyn Machine> {
        load(&self.0, target)
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn load(root: &Path, target: Target) -> Box<dyn Machine> {
    let project = Project::open(root).expect("a manifest");
    let game = project.build(target).expect("it builds");
    game.machine().expect("it loads")
}

pub fn press(machine: &mut dyn Machine, button: Button) {
    let mut pad = Pad(0);
    pad.set(button, true);
    for frame in 0..6 {
        let now = if frame < 3 { Pad(0) } else { pad };
        machine.step([now, Pad(0)]).expect("it runs");
    }
}

/// From power on to the title.
pub fn see_title(machine: &mut dyn Machine) {
    wait_for(machine, true);
    wait_for(machine, false);
    for _ in 0..20 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
}

/// From power on into a section, counting from 0, at its right end if `back`. The next frame
/// is the first after the one in which it is seen.
pub fn open_section(machine: &mut dyn Machine, section: usize, back: bool) {
    see_title(machine);
    for _ in 0..section {
        press(machine, Button::Right);
    }
    if back {
        press(machine, Button::Left);
    }
    press(machine, Button::Down);
    wait_for(machine, true);
    wait_for(machine, false);
}
