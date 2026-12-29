//! Super Nintendo cartridges with a processor of their own.

use rivet_machine::{Machine, script::Script};
use rivet_project::{Chip, Project, Target};

/// An example on the Super Nintendo, on a cartridge with `chip`.
fn started(example: &str, chip: Option<Chip>) -> Box<dyn Machine> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/");
    let mut project = Project::open(format!("{root}{example}")).expect("a manifest");
    project.manifest.snes_chip = chip;
    let game = project.build(Target::Snes).expect("it builds");
    game.machine().expect("it loads")
}

/// The picture of `example` in some frames, with these pads.
fn pictures(example: &str, chip: Option<Chip>, pads: &str, at: &[u32]) -> Vec<Vec<u8>> {
    let pads = Script::parse(pads).expect("a script");
    let mut machine = started(example, chip);
    let mut seen = Vec::new();
    for frame in 0..=at[at.len() - 1] {
        machine.step(pads.pads(frame)).expect("it runs");
        if at.contains(&frame) {
            seen.push(machine.picture().to_vec());
        }
    }
    seen
}

/// Pictures that fill the screen are loaded by one processor for the other, and the text
/// below them shows by HDMA from the ROM.
#[test]
fn pictures_that_fill_the_screen_are_the_same_on_an_sa1() {
    let pads = "250 1 a\n255 1 none\n500 1 a\n505 1 none\n750 1 a\n755 1 none";
    let at = [240, 490, 740, 990];
    let plain = pictures("lake", None, pads, &at);
    let chip = pictures("lake", Some(Chip::Sa1), pads, &at);
    let changes = plain.windows(2).all(|two| two[0] != two[1]);
    assert!(changes, "the pages are turned");
    for (i, (a, b)) in plain.iter().zip(&chip).enumerate() {
        assert!(a == b, "picture {i} differs");
    }
}

/// What is wrong with an example on a cartridge with an SA-1.
fn refused(example: &str) -> String {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/");
    let mut project = Project::open(format!("{root}{example}")).expect("a manifest");
    project.manifest.snes_chip = Some(Chip::Sa1);
    let problems = project.build(Target::Snes).expect_err("it is refused");
    assert!(
        project.build(Target::MegaDrive).is_ok(),
        "others do not care"
    );
    problems[0].message.clone()
}

/// What the SA-1 cannot do yet is an error, not a game that goes wrong.
#[test]
fn what_an_sa1_has_not_yet_is_refused() {
    for (example, what) in [
        ("tether", "saved games"),
        ("copper", "values for single lines"),
        ("rally", "streamed sprites"),
    ] {
        let message = refused(example);
        assert!(message.contains(what), "{example}: {message}");
    }
}
