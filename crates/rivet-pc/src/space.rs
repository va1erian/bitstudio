//! The picture of a 3D project: meshes, and letters over them.

use rivet_mir::Target;
use rivet_mir::space::{LETTER_WORDS, Space};
use rivet_raster::Picture;

use crate::video::rgba;

const WIDTH: u16 = Target::Pc3d.screen().0;
const HEIGHT: u16 = Target::Pc3d.screen().1;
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
    space: Space,
    /// Set by the operations about meshes.
    pub meshes: rivet_raster::Scene,
    letters: Vec<Placed>,
    drawn: Picture,
    rgba: Vec<u8>,
    /// Whether the picture lacks something for which there was no room.
    left_out: bool,
}

impl Scene {
    /// An empty one for a program that has `space`.
    pub(crate) fn new(space: &Space) -> Scene {
        let mut scene = Scene {
            space: space.clone(),
            meshes: rivet_raster::Scene::new(WIDTH, HEIGHT),
            letters: Vec::new(),
            drawn: Picture::new(WIDTH, HEIGHT),
            rgba: vec![0; usize::from(WIDTH) * usize::from(HEIGHT) * 4],
            left_out: false,
        };
        scene.render();
        scene
    }

    pub(crate) fn picture(&self) -> &[u8] {
        &self.rgba
    }

    pub(crate) fn left_out(&self) -> bool {
        self.left_out
    }

    /// Adds a mesh to the frame, or returns `false` if there is none with this number.
    pub(crate) fn add_mesh(&mut self, number: usize, tint: u16, behind: u16) -> bool {
        let mesh = self.space.meshes.get(number);
        mesh.map(|mesh| self.meshes.mesh(mesh, tint, behind))
            .is_some()
    }

    /// Adds a letter to the frame. Codes without a letter show nothing.
    pub(crate) fn add_letter(&mut self, code: u8, x: i32, y: i32) {
        let letter = usize::from(code).checked_sub(usize::from(b' '));
        let pictures = self.space.glyphs.pictures.len();
        let there = |letter: &usize| (letter + 1) * LETTER_BYTES <= pictures;
        let on_screen = |at: i32, size: u16| (1 - SIDE..size.into()).contains(&at);
        if let Some(letter) = letter.filter(there)
            && on_screen(x, WIDTH)
            && on_screen(y, HEIGHT)
            && self.meshes.take(LETTER_WORDS)
        {
            self.letters.push(Placed { letter, x, y });
        }
    }

    /// Begins an empty frame, without drawing the one that ended.
    pub(crate) fn clear(&mut self) {
        self.letters.clear();
        self.meshes.clear();
    }

    /// Draws the frame that ended, and begins an empty one.
    pub(crate) fn render(&mut self) {
        self.meshes.draw(&self.space.textures, &mut self.drawn);
        for letter in &self.letters {
            draw_letter(&self.space, *letter, &mut self.drawn);
        }
        let pixels = self.rgba.as_chunks_mut::<4>().0;
        for (pixel, color) in pixels.iter_mut().zip(self.drawn.pixels()) {
            *pixel = rgba(*color, 15);
        }
        self.left_out = self.meshes.overflowed();
        self.clear();
    }
}

fn draw_letter(space: &Space, Placed { letter, x, y }: Placed, picture: &mut Picture) {
    let pixels = &space.glyphs.pictures[letter * LETTER_BYTES..][..LETTER_BYTES];
    for at in 0..SIDE * SIDE {
        let entry = pixels[at as usize / 2] >> (at % 2 * 4) & 15;
        if entry != 0 {
            let color = space.glyphs.palette[usize::from(entry)];
            picture.set(x + at % SIDE, y + at / SIDE, color);
        }
    }
}
