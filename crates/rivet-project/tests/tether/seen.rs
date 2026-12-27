//! What a test can see of the game, which is the same on every machine.

use rivet_machine::{Machine, Pad};

fn is_dark(machine: &dyn Machine) -> bool {
    let mut parts = machine.picture().iter().enumerate();
    parts.all(|(i, &part)| i % 4 == 3 || part < 8)
}

/// Steps until the picture is dark, or no longer is.
pub fn wait_for(machine: &mut dyn Machine, dark: bool) {
    for _ in 0..600 {
        machine.step([Pad(0); 2]).expect("it runs");
        if is_dark(machine) == dark {
            return;
        }
    }
    panic!("the picture stays as it is");
}

/// White pixels where the last words stand: rows 11 to 15 of the cells.
pub fn letters(machine: &dyn Machine) -> usize {
    let row = machine.size().0 as usize * 4;
    let words = &machine.picture()[row * 80..row * 136];
    let pixels = words.chunks(4);
    pixels
        .filter(|p| p[..3].iter().all(|part| *part > 240))
        .count()
}
