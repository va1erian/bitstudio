//! Helpers shared by the console tests.

use rivet_machine::{Machine, Pad};

/// The colour in the middle of the picture.
pub fn centre(machine: &dyn Machine) -> [u8; 3] {
    let (width, height) = machine.size();
    let at = ((height / 2 * width + width / 2) * 4) as usize;
    let pixel = &machine.picture()[at..at + 3];
    [pixel[0], pixel[1], pixel[2]]
}

/// Runs `frames` frames with player one holding `pad`.
pub fn run(machine: &mut dyn Machine, pad: Pad, frames: u32) {
    for _ in 0..frames {
        machine.step([pad, Pad::default()]).expect("the frame runs");
    }
}

/// Whether the colour is plainly red.
pub fn is_red([r, g, b]: [u8; 3]) -> bool {
    r > 200 && g < 50 && b < 50
}

/// Whether the colour is plainly green.
pub fn is_green([r, g, b]: [u8; 3]) -> bool {
    r < 50 && g > 200 && b < 50
}

/// Whether every pixel is the centre one: the frame covers the whole picture.
pub fn is_uniform(machine: &dyn Machine) -> bool {
    let centre = centre(machine);
    let pixels = machine.picture().as_chunks::<4>().0;
    pixels.iter().all(|pixel| pixel[..3] == centre)
}
