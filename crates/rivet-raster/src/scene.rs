//! What a frame of a 3D project shows.

use rivet_mir::space::{FRAME_WORDS, MOST_LAMPS, MOST_WORDS, Mesh, Texture};

use crate::Picture;
use crate::face::{Around, Placed};
use crate::fog::Fog;
use crate::lamp::{self, Lamp};
use crate::light::{Light, Shine, parts};
use crate::look::Look;
use crate::sheet::{Cover, Sheet};
use crate::triangle;
use crate::view::{Seen, View};

/// What of a frame was drawn in the light of lamps, which takes a console time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lit {
    /// The meshes, also those of which no face is seen.
    pub meshes: usize,
    /// All their points.
    pub points: usize,
    /// Their faces that are seen and have one colour in the mesh.
    pub plain: usize,
    /// Those that have one for each corner there.
    pub colored: usize,
}

/// The faces of a frame, sorted by their depth. The methods are the operations of the
/// same names (`rivet_mir::HalOp`), and what they set stays for the next frames.
pub struct Scene {
    view: View,
    light: Light,
    fog: Fog,
    /// What shines on the next mesh alone: lamps, and a second light.
    lamps: Vec<Lamp>,
    glow: Option<([i16; 3], u16)>,
    lit: Lit,
    /// Faces and how deep they are, in the order they came.
    pub(crate) faces: Vec<(usize, Placed)>,
    look: Look,
    /// How textures lie on those of a [`Look::Pc`].
    sheets: Vec<Sheet>,
    /// The words that are left of those that the look has room for.
    room: usize,
    /// Whether something came for which a console had no room any more.
    overflowed: bool,
    /// The points of the mesh that was drawn last, kept for their memory.
    seen: Vec<Seen>,
}

impl Scene {
    /// An empty one for a picture of this size, with the look of a console.
    pub fn new(width: u16, height: u16) -> Scene {
        Scene::with(width, height, Look::Console)
    }

    /// The same with a look.
    pub fn with(width: u16, height: u16, look: Look) -> Scene {
        Scene {
            view: View::new([width, height].map(|side| i32::from(side / 2))),
            light: Light::NONE,
            fog: Fog::NONE,
            lamps: Vec::new(),
            glow: None,
            lit: Lit::default(),
            faces: Vec::new(),
            look,
            sheets: Vec::new(),
            room: look.room(),
            overflowed: false,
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

    /// Adds a lamp for the next mesh, if there are not too many.
    pub fn lamp(&mut self, at: [i16; 3], reach: u16, color: u16) {
        if self.lamps.len() < MOST_LAMPS {
            self.lamps.push(Lamp { at, reach, color });
        }
    }

    /// Sets a second light for the next mesh.
    pub fn glow(&mut self, from: [i16; 3], color: u16) {
        self.glow = Some((from, color));
    }

    /// Sets the colour that is behind everything.
    pub fn backdrop(&mut self, color: u16) {
        self.fog.backdrop = color;
    }

    /// Sets from which depth on things fade into the backdrop, and where they are gone.
    pub fn fog(&mut self, from: u16, to: u16) {
        self.fog.set(from, to);
    }

    /// Takes room of the frame for something else that is drawn, if there is some.
    pub fn take(&mut self, words: usize) -> bool {
        let is_late = self.words() > FRAME_WORDS - MOST_WORDS;
        let fits = self.room >= MOST_WORDS;
        if fits {
            self.room -= words;
        }
        self.overflowed |= is_late;
        fits
    }

    /// The words that the frame takes so far. A console has [`FRAME_WORDS`].
    pub fn words(&self) -> usize {
        self.look.room() - self.room
    }

    /// What of the frame so far was drawn in the light of lamps.
    pub fn lit(&self) -> Lit {
        self.lit
    }

    /// Whether a console leaves out some of the frame as it has no room for it. A
    /// [`Look::Pc`] may still show that.
    pub fn overflowed(&self) -> bool {
        self.overflowed
    }

    /// Adds a mesh, which is sorted so many depths behind where it is. It has to be known
    /// whether its turn is one that mirrors.
    pub fn mesh(&mut self, mesh: &Mesh, tint: u16, behind: u16, mirrored: bool) {
        self.view.mirrored = mirrored;
        let mut seen = std::mem::take(&mut self.seen);
        seen.clear();
        let (view, fog) = (self.view, self.fog);
        let see = |point: &[i16; 3]| view.see(view.place(*point), &fog);
        seen.extend(mesh.points.iter().map(see));
        let mut shine = self.light.on(&view.turn, tint);
        if let Some((from, color)) = self.glow.take() {
            shine.glow(from, color, &view.turn, tint);
        }
        let lamps = std::mem::take(&mut self.lamps);
        let is_lit = !lamps.is_empty();
        if is_lit {
            self.lit.meshes += 1;
            self.lit.points += mesh.points.len();
        }
        let lit = on_points(&lamps, &shine, mesh, tint);
        let around = Around {
            look: self.look,
            view: &view,
            fog: &fog,
            shine,
            lit: &lit,
            points: &mesh.points,
            seen: &seen,
        };
        for face in &mesh.faces {
            let before = self.faces.len();
            for (depth, layers) in around.place(face, &mut self.sheets) {
                if self.take(layers.iter().map(Placed::words).sum()) {
                    // What is mixed comes after all that is as deep, also in other meshes.
                    let covers = usize::from(face.mix.is_none());
                    let depth = depth + usize::from(behind) + covers;
                    let layers = layers.into_iter().map(|face| (depth, face));
                    self.faces.extend(layers);
                }
            }
            if is_lit && self.faces.len() > before {
                match face.is_plain() {
                    true => self.lit.plain += 1,
                    false => self.lit.colored += 1,
                }
            }
        }
        self.seen = seen;
    }

    /// Draws the frame.
    pub fn draw(&mut self, textures: &[Texture], picture: &mut Picture) {
        picture.clear(self.fog.backdrop);
        // The last one of a depth is drawn first.
        self.faces.reverse();
        self.faces
            .sort_by_key(|(depth, _)| std::cmp::Reverse(*depth));
        for (_, face) in &self.faces {
            let texture = face.texture.and_then(|n| textures.get(usize::from(n)));
            let sheet = face.sheet.and_then(|n| self.sheets.get(n));
            let cover = texture.map(|texture| Cover { texture, sheet });
            let [a, b, c, d] = face.corners;
            // The chip begins with the second half, and takes its corners in this order
            // (`psoxide` `gpu.rs`, `draw_textured_shaded_quad`). It matters where two are
            // as far left (`triangle::leftmost`).
            if face.is_quad {
                triangle::draw(picture, [b, d, c], face.style, face.mix, cover);
            }
            triangle::draw(picture, [a, b, c], face.style, face.mix, cover);
        }
    }

    /// Begins an empty frame.
    pub fn clear(&mut self) {
        self.faces.clear();
        self.sheets.clear();
        self.room = self.look.room();
        self.overflowed = false;
        self.lit = Lit::default();
    }
}

/// How much more light falls on each point of a mesh than on the faces: that of lamps, and
/// that on points which look somewhere themselves. Nothing if there is neither.
fn on_points(lamps: &[Lamp], shine: &Shine, mesh: &Mesh, tint: u16) -> Vec<[i32; 3]> {
    let mut lit = if lamps.is_empty() {
        vec![[0; 3]; mesh.normals.len()]
    } else {
        lamp::on_points(lamps, mesh, parts(tint))
    };
    for (lit, normal) in lit.iter_mut().zip(&mesh.normals) {
        let more = shine.on_point(*normal);
        *lit = [0, 1, 2].map(|part| lit[part] + more[part]);
    }
    lit
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mir::space::{self, Face};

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
                mix: None,
            }],
            ..Mesh::default()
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
        scene.mesh(&square([255; 3]), WHITE, 0, false);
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
    fn light_is_spread_between_points_that_look_different_ways() {
        let mut smooth = square([248; 3]);
        smooth.faces[0].normal = [0; 3];
        // The left side looks to the viewer, and the right one to the side.
        smooth.normals = vec![[0, 0, -4096], [4096, 0, 0], [4096, 0, 0], [0, 0, -4096]];
        let mut scene = Scene::new(320, 240);
        scene.light([0, 0, -4096], WHITE, 0x1084);
        scene.transform(UPRIGHT, at(4));
        scene.mesh(&smooth, WHITE, 0, false);
        assert_eq!(scene.words(), 9, "a colour for each corner");
        let picture = drawn(&mut scene);
        let red = |x: usize| picture.pixels()[120 * 320 + x] & 31;
        let (left, middle, right) = (red(97), red(160), red(222));
        // The shade is an eighth, and falls everywhere.
        assert!(left >= 30 && (3..5).contains(&right), "{left} {right}");
        assert!((15..20).contains(&middle), "{middle}");
    }

    #[test]
    fn what_looks_away_is_not_drawn() {
        let mut scene = Scene::new(320, 240);
        scene.transform([[-4096, 0, 0], [0, -4096, 0], [0, 0, -4096]], at(4));
        scene.mesh(&square([255; 3]), WHITE, 0, false);
        assert_eq!(middle(&drawn(&mut scene)), 0);
    }

    #[test]
    fn what_is_near_covers_what_is_far() {
        for order in [[3, 9], [9, 3]] {
            let mut scene = Scene::new(320, 240);
            for z in order {
                scene.transform(UPRIGHT, at(z));
                let red = if z == 3 { 248 } else { 0 };
                scene.mesh(&square([red, 248, 0]), WHITE, 0, false);
            }
            assert_eq!(middle(&drawn(&mut scene)), 0x3FF, "{order:?}");
        }
    }

    #[test]
    fn of_two_as_deep_the_first_covers_the_last() {
        let mut scene = Scene::new(320, 240);
        scene.transform(UPRIGHT, at(4));
        scene.mesh(&square([248, 0, 0]), WHITE, 0, false);
        scene.mesh(&square([0, 248, 0]), WHITE, 0, false);
        assert_eq!(middle(&drawn(&mut scene)), 0x1F);
    }

    #[test]
    fn a_floor_can_be_sorted_behind_what_stands_on_it() {
        for (behind, shown) in [(3, 0x1F), (4, 0x1F), (5, 0x3E0)] {
            let mut scene = Scene::new(320, 240);
            scene.transform(UPRIGHT, at(4));
            scene.mesh(&square([248, 0, 0]), WHITE, behind, false);
            // Four steps of a quarter behind it.
            scene.transform(UPRIGHT, at(5));
            scene.mesh(&square([0, 248, 0]), WHITE, 0, false);
            assert_eq!(middle(&drawn(&mut scene)), shown, "{behind}");
        }
    }

    #[test]
    fn what_is_far_away_becomes_the_backdrop() {
        let mut scene = Scene::new(320, 240);
        scene.backdrop(0x5294);
        // From 4 units on, and all of it from 8 on.
        scene.fog(4 * 256, 8 * 256);
        let mut shown = |z| {
            scene.transform(UPRIGHT, at(z));
            scene.mesh(&square([0; 3]), WHITE, 0, false);
            let count = scene.faces.len();
            (count, middle(&drawn(&mut scene)))
        };
        assert_eq!(shown(4), (1, 0));
        assert_eq!(shown(6), (1, 0x2529), "nearly half way");
        // Without being drawn.
        assert_eq!(shown(8), (0, 0x5294));
    }

    #[test]
    fn a_wall_beside_the_camera_is_seen_as_far_as_it_goes() {
        // Two units to the left, from behind the camera to 64 units away.
        let mut scene = Scene::new(320, 240);
        let turn = [[0, 0, -4096], [0, -4096, 0], [32767, 0, 0]];
        scene.transform(turn, [-2 << 16, 0, 0]);
        scene.mesh(&square([255; 3]), WHITE, 0, false);
        let picture = drawn(&mut scene);
        let lit = |x: usize, y: usize| picture.pixels()[y * 320 + x] != 0;
        for (x, y, wanted) in [
            (0, 120, true),
            (0, 40, true),
            (80, 100, true),
            (80, 60, false),
            (160, 120, false),
            (0, 239, false),
        ] {
            assert_eq!(lit(x, y), wanted, "{x}, {y}");
        }
    }

    #[test]
    fn what_is_beside_the_picture_takes_no_room_in_the_fog() {
        let mut scene = Scene::new(320, 240);
        scene.fog(0, 60 * 256);
        for [x, y, words] in [[0, 0, 9], [6, 0, 0], [-6, 0, 0], [0, 5, 0], [0, -5, 0]] {
            scene.transform(UPRIGHT, [x << 16, y << 16, 4 << 16]);
            scene.mesh(&square([255; 3]), WHITE, 0, false);
            assert_eq!(scene.words(), words as usize, "{x}, {y}");
            scene.clear();
        }
    }

    #[test]
    fn a_frame_holds_so_much_and_no_more() {
        let mut scene = Scene::new(320, 240);
        scene.transform(UPRIGHT, at(4));
        let mesh = square([255; 3]);
        for _ in 0..FRAME_WORDS {
            scene.mesh(&mesh, WHITE, 0, false);
        }
        assert!(scene.overflowed() && scene.words() <= FRAME_WORDS);
        // Six words each, as long as there is room for thirteen.
        assert_eq!(scene.faces.len(), (FRAME_WORDS - MOST_WORDS) / 6 + 1);
        assert!(!scene.take(1));
        scene.clear();
        assert!(!scene.overflowed() && scene.words() == 0);
        assert!(scene.take(1));
    }

    #[test]
    fn a_pc_has_more_room_and_tells_what_a_console_leaves_out() {
        let mut scene = Scene::with(320, 240, Look::Pc);
        scene.transform(UPRIGHT, at(4));
        let mesh = square([255; 3]);
        // As many as the test above has for a console, which are all that it has room for.
        let most = (FRAME_WORDS - MOST_WORDS) / 6 + 1;
        for _ in 0..2 {
            for _ in 0..most {
                scene.mesh(&mesh, WHITE, 0, false);
            }
            assert!(!scene.overflowed());
            scene.mesh(&mesh, WHITE, 0, false);
            assert!(scene.overflowed() && scene.faces.len() == most + 1);
            for _ in 0..FRAME_WORDS {
                scene.mesh(&mesh, WHITE, 0, false);
            }
            assert_eq!(scene.faces.len(), (4 * FRAME_WORDS - MOST_WORDS) / 6 + 1);
            scene.clear();
        }
    }

    #[test]
    fn lamps_take_a_colour_for_each_corner() {
        let mut scene = Scene::new(320, 240);
        scene.transform(UPRIGHT, at(4));
        let plain = square([255; 3]);
        let mut colored = square([255; 3]);
        colored.faces[0].corners[1].color = [0; 3];
        for (mesh, words, [one, each]) in [(&plain, 6, [1, 0]), (&colored, 9, [0, 1])] {
            scene.mesh(mesh, WHITE, 0, false);
            assert_eq!((scene.words(), scene.lit()), (words, Lit::default()));
            scene.lamp([0; 3], 640, WHITE);
            scene.mesh(mesh, WHITE, 0, false);
            let lit = Lit {
                meshes: 1,
                points: 4,
                plain: one,
                colored: each,
            };
            assert_eq!((scene.words(), scene.lit()), (words + 9, lit));
            scene.clear();
        }
        // The points of what looks away have their light too.
        scene.transform([[-4096, 0, 0], [0, -4096, 0], [0, 0, -4096]], at(4));
        scene.lamp([0; 3], 640, WHITE);
        scene.mesh(&plain, WHITE, 0, false);
        let lit = scene.lit();
        assert_eq!((lit.points, lit.plain, scene.words()), (4, 0, 0));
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
                scene.mesh(&square([255; 3]), WHITE, 0, false);
                scene.draw(&[], &mut picture);
                scene.clear();
            }
        }
    }
}
