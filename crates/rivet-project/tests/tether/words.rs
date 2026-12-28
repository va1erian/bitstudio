//! Words that a test sees on the screen.

use rivet_machine::Machine;

/// White pixels where the last words stand: rows 11 to 15 of the cells.
pub fn letters(machine: &dyn Machine) -> usize {
    let row = machine.size().0 as usize * 4;
    let words = &machine.picture()[row * 80..row * 136];
    let pixels = words.chunks(4);
    pixels
        .filter(|p| p[..3].iter().all(|part| *part > 240))
        .count()
}
