//! The picture of a 3D project: meshes, and letters and flat pictures over them.

use rivet_machine::Lacks;
use rivet_mir::Target;
use rivet_mir::space::{LETTER_WORDS, Lack, Mix, PAINT_WORDS, PICTURE_WORDS, Space};
use rivet_raster::{Look, Part, Picture};

use crate::video::rgba;

const WIDTH: u16 = Target::Pc3d.screen().0;
const HEIGHT: u16 = Target::Pc3d.screen().1;
/// The side of a letter in pixels.
const SIDE: i32 = 8;
/// The bytes of a letter.
const LETTER_BYTES: usize = 32;

/// Something that lies over the meshes of the frame, with its corner at a pixel.
#[derive(Clone, Copy)]
struct Placed {
    what: Flat,
    at: [i32; 2],
}

#[derive(Clone, Copy)]
enum Flat {
    /// By its number among the glyphs.
    Letter(usize),
    /// A part of a texture by its number, what it is tinted with and how it is mixed.
    Picture(usize, Part, u16, Option<Mix>),
    /// The frame in a column and a row for a texture that moves, by its number. It is not
    /// seen, but comes after all that is drawn before it, as on the console.
    Paint(usize, [u16; 2]),
}

pub(crate) struct Scene {
    space: Space,
    /// The meshes and textures that are there in the stage.
    there: There,
    /// Set by the operations about meshes.
    pub meshes: rivet_raster::Scene,
    /// What lies over them, from the lowest on.
    over: Vec<Placed>,
    drawn: Picture,
    rgba: Vec<u8>,
    /// What the program does without in the frame, as far as it said so.
    lacking: Lacks,
    /// What the picture lacks.
    lacks: Lacks,
}

/// What a stage has: for each mesh and for each texture whether it is there.
struct There {
    stage: usize,
    meshes: Vec<bool>,
    textures: Vec<bool>,
}

impl There {
    fn new(space: &Space, stage: usize) -> There {
        let meshes = space.there_in(stage);
        let textures = space.textures_there(&meshes);
        There {
            stage,
            meshes,
            textures,
        }
    }
}

impl Scene {
    /// An empty one for a program that has `space`, drawn with this look.
    pub(crate) fn new(space: &Space, look: Look) -> Scene {
        let mut scene = Scene {
            space: space.clone(),
            there: There::new(space, 0),
            meshes: rivet_raster::Scene::with(WIDTH, HEIGHT, look),
            over: Vec::new(),
            drawn: Picture::new(WIDTH, HEIGHT),
            rgba: vec![0; usize::from(WIDTH) * usize::from(HEIGHT) * 4],
            lacking: Lacks::default(),
            lacks: Lacks::default(),
        };
        scene.render();
        scene
    }

    /// Has the meshes and textures of a stage from now on, and an empty frame.
    pub(crate) fn load_stage(&mut self, number: usize) {
        self.clear();
        // The console reads nothing then.
        if self.there.stage == number {
            return;
        }
        self.there = There::new(&self.space, number);
        // Those that the disc brings begin with the first frame again.
        let stays = self.space.textures_there(&self.space.always_there());
        for number in 0..self.space.moving.len() {
            if !stays[usize::from(self.space.moving[number].texture)] {
                paint(&mut self.space, number, [0, 0]);
            }
        }
    }

    pub(crate) fn picture(&self) -> &[u8] {
        &self.rgba
    }

    pub(crate) fn lacks(&self) -> Lacks {
        self.lacks
    }

    /// The program does without something in this frame.
    pub(crate) fn lack(&mut self, what: Lack) {
        match what {
            Lack::Lamp => self.lacking.lamps = true,
            Lack::Movement => self.lacking.movement = true,
        }
    }

    /// Adds a mesh to the frame if the stage has it, or returns `false` if there is none
    /// with this number.
    pub(crate) fn add_mesh(
        &mut self,
        number: usize,
        tint: u16,
        behind: u16,
        mirrored: bool,
    ) -> bool {
        let mesh = self.space.meshes.get(number);
        if let Some(mesh) = mesh.filter(|_| self.there.meshes[number]) {
            self.meshes.mesh(mesh, tint, behind, mirrored);
        }
        mesh.is_some()
    }

    /// Lays a part of a texture over the frame if the stage has it, or returns `false` if
    /// the program has no such part.
    pub(crate) fn add_picture(
        &mut self,
        number: usize,
        part: Part,
        at: [i32; 2],
        tint: u16,
        mix: Option<Mix>,
    ) -> bool {
        let texture = self.space.textures.get(number);
        let is_there = texture.is_some_and(|texture| part.is_on(texture));
        if is_there && self.there.textures[number] {
            let size = part.size.map(|side| side as i32);
            self.lay(
                Flat::Picture(number, part, tint, mix),
                at,
                size,
                PICTURE_WORDS,
            );
        }
        is_there
    }

    /// Puts a frame on a texture that moves after the frame is drawn, if the stage has it, or
    /// returns `false` if the program has no such frame.
    pub(crate) fn paint(&mut self, number: usize, frame: [u16; 2]) -> bool {
        let Some(moving) = self.space.moving.get(number) else {
            return false;
        };
        let grid = moving.grid(&self.space.textures).unwrap_or_default();
        let is_one = (0..2).all(|axis| frame[axis] < grid[axis]);
        let is_there = self.there.textures[usize::from(moving.texture)];
        if is_one && is_there && self.meshes.take(PAINT_WORDS) {
            let what = Flat::Paint(number, frame);
            self.over.push(Placed { what, at: [0; 2] });
        }
        is_one
    }

    /// Adds a letter to the frame. Codes without a letter show nothing.
    pub(crate) fn add_letter(&mut self, code: u8, x: i32, y: i32) {
        let letter = usize::from(code).checked_sub(usize::from(b' '));
        let pictures = self.space.glyphs.pictures.len();
        let there = |letter: &usize| (letter + 1) * LETTER_BYTES <= pictures;
        if let Some(letter) = letter.filter(there) {
            self.lay(Flat::Letter(letter), [x, y], [SIDE; 2], LETTER_WORDS);
        }
    }

    /// Adds something of a size that takes so many words, if it is on the screen and there
    /// is room.
    fn lay(&mut self, what: Flat, at: [i32; 2], size: [i32; 2], words: usize) {
        let screen = [WIDTH, HEIGHT].map(i32::from);
        let on_screen = (0..2).all(|axis| (1 - size[axis]..screen[axis]).contains(&at[axis]));
        if on_screen && self.meshes.take(words) {
            self.over.push(Placed { what, at });
        }
    }

    /// Begins an empty frame, without drawing the one that ended.
    pub(crate) fn clear(&mut self) {
        self.over.clear();
        self.meshes.clear();
        self.lacking = Lacks::default();
    }

    /// Draws the frame that ended, and begins an empty one.
    pub(crate) fn render(&mut self) {
        self.meshes.draw(&self.space.textures, &mut self.drawn);
        for Placed { what, at } in std::mem::take(&mut self.over) {
            match what {
                Flat::Letter(letter) => draw_letter(&self.space, letter, at, &mut self.drawn),
                Flat::Picture(number, part, tint, mix) => {
                    let texture = &self.space.textures[number];
                    self.drawn.lay(texture, part, at, tint, mix);
                }
                Flat::Paint(number, frame) => paint(&mut self.space, number, frame),
            }
        }
        let pixels = self.rgba.as_chunks_mut::<4>().0;
        for (pixel, color) in pixels.iter_mut().zip(self.drawn.pixels()) {
            *pixel = rgba(*color, 15);
        }
        self.lacks = Lacks {
            faces: self.meshes.overflowed(),
            ..self.lacking
        };
        self.clear();
    }
}

/// Puts the frame in a column and a row on a texture that moves.
fn paint(space: &mut Space, number: usize, [column, row]: [u16; 2]) {
    let moving = space.moving[number];
    let [shown, all] = [moving.texture, moving.frames].map(usize::from);
    let size = [space.textures[shown].width, space.textures[shown].height];
    space.textures[shown] = space.textures[all].part([column * size[0], row * size[1]], size);
}

fn draw_letter(space: &Space, letter: usize, [x, y]: [i32; 2], picture: &mut Picture) {
    let pixels = &space.glyphs.pictures[letter * LETTER_BYTES..][..LETTER_BYTES];
    for at in 0..SIDE * SIDE {
        let entry = pixels[at as usize / 2] >> (at % 2 * 4) & 15;
        if entry != 0 {
            let color = space.glyphs.palette[usize::from(entry)];
            picture.set(x + at % SIDE, y + at / SIDE, color);
        }
    }
}
