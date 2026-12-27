//! What a frame of a 3D project shows.

use rivet_mir::space::{DEPTH, DEPTHS, FRAME_WORDS, Face, MOST_WORDS, Mesh, Texture};

use crate::Picture;
use crate::light::{Light, Shine};
use crate::triangle::{self, Corner};
use crate::view::{Seen, View};

/// A face on the screen.
struct Placed {
    corners: [Corner; 4],
    is_quad: bool,
    texture: Option<u16>,
}

/// The faces of a frame, sorted by their depth. The methods are the operations of the
/// same names (`rivet_mir::HalOp`), and what they set stays for the next frames.
pub struct Scene {
    view: View,
    light: Light,
    /// Faces and how deep they are, in the order they came.
    faces: Vec<(usize, Placed)>,
    /// The words that are left of [`FRAME_WORDS`].
    room: usize,
    /// The points of the mesh that was drawn last, kept for their memory.
    seen: Vec<Seen>,
}

impl Scene {
    /// An empty one for a picture of this size.
    pub fn new(width: u16, height: u16) -> Scene {
        Scene {
            view: View::new([width, height].map(|side| i32::from(side / 2))),
            light: Light::NONE,
            faces: Vec::new(),
            room: FRAME_WORDS,
            seen: Vec::new(),
        }
    }

    /// Sets the turn and the place of the meshes that follow.
    pub fn transform(&mut self, turn: [[i16; 3]; 3], place: [i32; 3]) {
        self.view.turn = turn;
        self.view.set_place(place);
    }

    /// Sets how far away the picture is.
    pub fn lens(&mut self, distance: u16) {
        self.view.set_lens(distance);
    }

    /// Sets where light comes from, its colour and that of the shade.
    pub fn light(&mut self, from: [i16; 3], color: u16, shade: u16) {
        self.light = Light::new(from, color, shade);
    }

    /// Takes room of the frame for something else that is drawn, if there is some.
    pub fn take(&mut self, words: usize) -> bool {
        let fits = self.room >= MOST_WORDS;
        if fits {
            self.room -= words;
        }
        fits
    }

    /// Adds a mesh.
    pub fn mesh(&mut self, mesh: &Mesh, tint: u16) {
        let mut seen = std::mem::take(&mut self.seen);
        seen.clear();
        seen.extend(mesh.points.iter().map(|point| self.view.see(*point)));
        let shine = self.light.on(&self.view.turn, tint);
        for face in &mesh.faces {
            if let Some((depth, placed)) = place(face, &seen, &shine)
                && self.take(face.words())
            {
                self.faces.push((depth, placed));
            }
        }
        self.seen = seen;
    }

    /// Draws the frame over what is in the picture.
    pub fn draw(&mut self, textures: &[Texture], picture: &mut Picture) {
        // The last one of a depth is drawn first.
        self.faces.reverse();
        self.faces
            .sort_by_key(|(depth, _)| std::cmp::Reverse(*depth));
        for (_, face) in &self.faces {
            let texture = face.texture.and_then(|n| textures.get(usize::from(n)));
            let [a, b, c, d] = face.corners;
            triangle::draw(picture, [a, b, c], texture);
            if face.is_quad {
                triangle::draw(picture, [b, c, d], texture);
            }
        }
    }

    /// Begins an empty frame.
    pub fn clear(&mut self) {
        self.faces.clear();
        self.room = FRAME_WORDS;
    }
}

/// A face on the screen and its depth, if it is seen.
fn place(face: &Face, seen: &[Seen], shine: &Shine) -> Option<(usize, Placed)> {
    let corner = |n: usize| {
        let corner = face.corners.get(n)?;
        let Seen { x, y, depth } = *seen.get(usize::from(corner.point))?;
        let place = Corner {
            x,
            y,
            color: shine.color(face.normal, corner.color),
            place: corner.place,
        };
        Some((place, depth?))
    };
    let (a, b, c) = (corner(0)?, corner(1)?, corner(2)?);
    // The chip wants the corners of a quad in the order of a Z.
    let (corners, depth) = match face.corners.len() {
        4 => {
            let d = corner(3)?;
            ([a.0, b.0, d.0, c.0], mean(a.1 + b.1 + c.1 + d.1, 4))
        }
        _ => ([a.0, b.0, c.0, c.0], mean(a.1 + b.1 + c.1, 3)),
    };
    if !looks_here(corners[0], corners[1], corners[2]) {
        return None;
    }
    let placed = Placed {
        corners,
        is_quad: face.corners.len() == 4,
        texture: face.texture,
    };
    Some((depth, placed))
}

/// `NCLIP` of the GTE: whether three corners go clockwise.
fn looks_here(a: Corner, b: Corner, c: Corner) -> bool {
    (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y) > 0
}

/// `AVSZ3` and `AVSZ4` of the GTE: which of the [`DEPTHS`] a sum of depths is, with the
/// factor for its count rounded down to 12 bits.
fn mean(sum: i32, count: i32) -> usize {
    let factor = 0x1000 / (count * DEPTH);
    ((factor * sum) >> 12).clamp(0, DEPTHS as i32 - 1) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mir::space;

    const WHITE: u16 = 0x7FFF;

    /// A square of two units, upright, whose middle is the place of the mesh.
    fn square(color: [u8; 3]) -> Mesh {
        let corner = |point| space::Corner {
            point,
            color,
            place: [0; 2],
        };
        Mesh {
            points: vec![
                [-256, 256, 0],
                [256, 256, 0],
                [256, -256, 0],
                [-256, -256, 0],
            ],
            faces: vec![Face {
                corners: (0..4).map(corner).collect(),
                normal: [0, 0, -4096],
                texture: None,
            }],
        }
    }

    /// `y` of a mesh goes up, that of the camera down.
    const UPRIGHT: [[i16; 3]; 3] = [[4096, 0, 0], [0, -4096, 0], [0, 0, 4096]];

    fn at(z: i32) -> [i32; 3] {
        [0, 0, z << 16]
    }

    fn drawn(scene: &mut Scene) -> Picture {
        let mut picture = Picture::new(320, 240);
        scene.draw(&[], &mut picture);
        scene.clear();
        picture
    }

    fn middle(picture: &Picture) -> u16 {
        picture.pixels()[120 * 320 + 160]
    }

    #[test]
    fn a_square_is_where_it_should_be() {
        let mut scene = Scene::new(320, 240);
        scene.transform(UPRIGHT, at(4));
        scene.mesh(&square([255; 3]), WHITE);
        let picture = drawn(&mut scene);
        let lit = picture.pixels().iter().filter(|pixel| **pixel != 0);
        assert_eq!(lit.count(), 128 * 128);
        for (x, y, color) in [(96, 56, WHITE), (223, 183, WHITE), (224, 184, 0)] {
            assert_eq!(picture.pixels()[y * 320 + x], color, "{x}, {y}");
        }
        // Nothing is left for the next frame.
        assert_eq!(middle(&drawn(&mut scene)), 0);
    }

    #[test]
    fn what_looks_away_is_not_drawn() {
        let mut scene = Scene::new(320, 240);
        scene.transform([[-4096, 0, 0], [0, -4096, 0], [0, 0, -4096]], at(4));
        scene.mesh(&square([255; 3]), WHITE);
        assert_eq!(middle(&drawn(&mut scene)), 0);
    }

    #[test]
    fn what_is_near_covers_what_is_far() {
        for order in [[3, 9], [9, 3]] {
            let mut scene = Scene::new(320, 240);
            for z in order {
                scene.transform(UPRIGHT, at(z));
                let red = if z == 3 { 248 } else { 0 };
                scene.mesh(&square([red, 248, 0]), WHITE);
            }
            assert_eq!(middle(&drawn(&mut scene)), 0x3FF, "{order:?}");
        }
    }

    #[test]
    fn of_two_as_deep_the_first_covers_the_last() {
        let mut scene = Scene::new(320, 240);
        scene.transform(UPRIGHT, at(4));
        scene.mesh(&square([248, 0, 0]), WHITE);
        scene.mesh(&square([0, 248, 0]), WHITE);
        assert_eq!(middle(&drawn(&mut scene)), 0x1F);
    }

    #[test]
    fn a_frame_holds_so_much_and_no_more() {
        let mut scene = Scene::new(320, 240);
        scene.transform(UPRIGHT, at(4));
        let mesh = square([255; 3]);
        for _ in 0..FRAME_WORDS {
            scene.mesh(&mesh, WHITE);
        }
        // Six words each, as long as there is room for thirteen.
        assert_eq!(scene.faces.len(), (FRAME_WORDS - MOST_WORDS) / 6 + 1);
        assert!(!scene.take(1));
        scene.clear();
        assert!(scene.take(1));
    }

    #[test]
    fn places_beyond_all_bounds_do_no_harm() {
        let mut scene = Scene::new(320, 240);
        let mut picture = Picture::new(320, 240);
        let extremes = [i32::MIN, -1, 0, 1, 1 << 16, i32::MAX];
        for x in extremes {
            for z in extremes {
                scene.transform([[i16::MIN; 3], [i16::MAX; 3], [i16::MIN; 3]], [x, z, z]);
                scene.light([i16::MIN; 3], WHITE, WHITE);
                scene.mesh(&square([255; 3]), WHITE);
                scene.draw(&[], &mut picture);
                scene.clear();
            }
        }
    }
}
