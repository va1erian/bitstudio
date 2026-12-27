//! The picture of a 3D project: as yet, letters over black.

use rivet_mir::Target;
use rivet_mir::assets::Glyphs;

use crate::video::rgba;

const WIDTH: usize = Target::Pc3d.screen().0 as usize;
const HEIGHT: usize = Target::Pc3d.screen().1 as usize;
/// The side of a letter in pixels.
const SIDE: i32 = 8;
/// The bytes of a letter.
const LETTER_BYTES: usize = 32;

/// A letter of the frame.
#[derive(Clone, Copy)]
struct Placed {
    /// Its number among the glyphs.
    letter: usize,
    x: i32,
    y: i32,
}

pub(crate) struct Scene {
    glyphs: Glyphs,
    letters: Vec<Placed>,
    rgba: Vec<u8>,
}

impl Scene {
    pub(crate) fn new(glyphs: &Glyphs) -> Scene {
        let mut scene = Scene {
            glyphs: glyphs.clone(),
            letters: Vec::new(),
            rgba: vec![0; WIDTH * HEIGHT * 4],
        };
        scene.render();
        scene
    }

    pub(crate) fn picture(&self) -> &[u8] {
        &self.rgba
    }

    /// Adds a letter to the frame. Codes without a letter show nothing.
    pub(crate) fn add_letter(&mut self, code: u8, x: i32, y: i32) {
        let letter = usize::from(code).checked_sub(usize::from(b' '));
        let there = |letter: &usize| (letter + 1) * LETTER_BYTES <= self.glyphs.pictures.len();
        let on_screen = |at: i32, size: usize| (1 - SIDE..size as i32).contains(&at);
        if let Some(letter) = letter.filter(there)
            && on_screen(x, WIDTH)
            && on_screen(y, HEIGHT)
        {
            self.letters.push(Placed { letter, x, y });
        }
    }

    /// Begins an empty frame, without drawing the one that ended.
    pub(crate) fn clear(&mut self) {
        self.letters.clear();
    }

    /// Draws the frame that ended, and begins an empty one.
    pub(crate) fn render(&mut self) {
        let pixels = self.rgba.as_chunks_mut::<4>().0;
        pixels.fill([0, 0, 0, 255]);
        for Placed { letter, x, y } in self.letters.drain(..) {
            let picture = &self.glyphs.pictures[letter * LETTER_BYTES..][..LETTER_BYTES];
            for at in 0..SIDE * SIDE {
                let (px, py) = (x + at % SIDE, y + at / SIDE);
                let entry = picture[at as usize / 2] >> (at % 2 * 4) & 15;
                let inside = (0..WIDTH as i32).contains(&px) && (0..HEIGHT as i32).contains(&py);
                if entry != 0 && inside {
                    let color = self.glyphs.palette[usize::from(entry)];
                    pixels[py as usize * WIDTH + px as usize] = rgba(color, 15);
                }
            }
        }
    }
}
