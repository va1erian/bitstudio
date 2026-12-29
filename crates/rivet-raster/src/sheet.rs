//! Where a texture is on a face that goes away from the camera, by how far away each pixel is.
//!
//! The whole face says that, as the mesh has it, and not its pieces: those are cut for the
//! PlayStation (`near.rs`), and have their corners on whole pixels and texels. Only a bent
//! face is another shape once it is cut, so that each of its pieces has a sheet of its own.

use rivet_mir::space::Texture;

use crate::view::View;

/// What is on a face: a texture, and how it lies there if it is not spread evenly.
#[derive(Clone, Copy)]
pub(crate) struct Cover<'a> {
    pub texture: &'a Texture,
    pub sheet: Option<&'a Sheet>,
}

/// Something that changes evenly over the screen: by how much with each pixel to the right
/// and down, and what it is in the middle of the picture's first pixel.
type Plane = [f64; 3];

/// How a texture lies on a face.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sheet {
    first: Half,
    /// What is on the other side of the diagonal of a face with four corners.
    second: Option<Half>,
    /// The last texel across and down.
    last: [i32; 2],
}

/// The same for three corners.
#[derive(Clone, Copy, Debug)]
struct Half {
    /// How much of each corner is in what a pixel shows, divided by its depth: that is what
    /// changes evenly. Less than nothing of a corner is in what is beyond the other two.
    shares: [Plane; 3],
    /// Where the corners are on the texture.
    places: [[f64; 2]; 3],
}

/// A corner where the camera has it, with its place on the texture.
#[derive(Clone, Copy)]
pub(crate) struct Pin {
    pub at: [f64; 3],
    /// In parts of a texel, as [`fine`] has them.
    pub place: [i32; 2],
}

/// The parts of a texel that a place on a texture is counted in.
const PARTS: i32 = 256;

/// The place of a corner on a texture in parts of a texel.
pub(crate) fn fine(place: [u8; 2]) -> [i32; 2] {
    place.map(|texel| i32::from(texel) * PARTS)
}

/// How far the last corner of a face may be from the plane of the others, in parts of a unit,
/// so that the face still counts as flat. Points are rounded to one.
const FLAT: f64 = 2.0;

/// Whether a face, whose points go around, is bent along its diagonal.
pub(crate) fn is_bent(points: &[[i16; 3]]) -> bool {
    let &[a, b, c, d] = points else {
        return false;
    };
    let from_a = |point: [i16; 3]| [0, 1, 2].map(|n| f64::from(point[n]) - f64::from(a[n]));
    let up = cross(from_a(b), from_a(d));
    let square = |way: [f64; 3]| way.iter().map(|part| part * part).sum::<f64>();
    let along: f64 = up.iter().zip(from_a(c)).map(|(up, c)| up * c).sum();
    along * along > FLAT * FLAT * square(up)
}

impl Sheet {
    /// That of a face or a piece of one, whose corners go around. There is none if the camera
    /// sees it from its edge.
    pub fn new(pins: &[Pin], view: &View) -> Option<Sheet> {
        let last = [0, 1].map(|axis| {
            let places = pins.iter().map(|pin| pin.place[axis]);
            (places.max().unwrap_or(0) + PARTS / 2) / PARTS
        });
        let (first, second) = match *pins {
            [a, b, c] => (Half::new([a, b, c], view), None),
            // The same diagonal as the drawing chip has.
            [a, b, c, d] => (Half::new([a, b, d], view), Half::new([c, d, b], view)),
            _ => return None,
        };
        let (first, second) = match first {
            Some(first) => (first, second),
            None => (second?, None),
        };
        Some(Sheet {
            first,
            second,
            last,
        })
    }

    /// The texel of a pixel. The first half is drawn over the second. A bent face may be folded
    /// on the screen, with both halves on the same side of its diagonal.
    pub fn at(&self, x: i32, y: i32) -> [i32; 2] {
        let pixel = [f64::from(x), f64::from(y)];
        let shares = self.first.at(pixel);
        if is_inside(shares) {
            return self.texel(&self.first, shares);
        }
        if let Some(second) = &self.second {
            let shares = second.at(pixel);
            if is_inside(shares) {
                return self.texel(second, shares);
            }
        }
        self.beside(pixel)
    }

    /// The same for one that is not on the face: corners are drawn on whole pixels, so that
    /// some are beside it, maybe beyond the horizon. They take what is at its edge.
    #[cold]
    fn beside(&self, pixel: [f64; 2]) -> [i32; 2] {
        let mut half = &self.first;
        let (away, mut nearest) = half.nearest(pixel);
        if let Some(second) = &self.second {
            let other = second.nearest(pixel);
            if other.0 < away {
                (half, nearest) = (second, other.1);
            }
        }
        // Beyond two edges it is a corner.
        self.texel(half, half.at(nearest).map(|share| share.max(0.0)))
    }

    fn texel(&self, half: &Half, [a, b, c]: [f64; 3]) -> [i32; 2] {
        let depth = 1.0 / (a + b + c);
        let [of_a, of_b, of_c] = half.places;
        [0, 1].map(|axis| {
            let place = (a * of_a[axis] + b * of_b[axis] + c * of_c[axis]) * depth;
            (place as i32).min(self.last[axis])
        })
    }
}

impl Half {
    /// None if the camera is in the plane of the corners.
    fn new(pins: [Pin; 3], view: &View) -> Option<Half> {
        let [a, b, c] = pins.map(|pin| pin.at);
        let across = [cross(b, c), cross(c, a), cross(a, b)];
        let volume: f64 = (0..3).map(|axis| a[axis] * across[0][axis]).sum();
        if volume == 0.0 {
            return None;
        }
        Some(Half {
            shares: across.map(|way| view.over_screen(way.map(|part| part / volume))),
            // In the middle of a texel, as on the consoles.
            places: pins.map(|pin| pin.place.map(|at| f64::from(at) / f64::from(PARTS) + 0.5)),
        })
    }

    fn at(&self, pixel: [f64; 2]) -> [f64; 3] {
        self.shares.map(|share| value(share, pixel))
    }

    /// How far a pixel is beyond an edge, squared, for the one that it is farthest beyond, and
    /// the place on that edge which is nearest to it. In the half it is nothing.
    fn nearest(&self, pixel: [f64; 2]) -> (f64, [f64; 2]) {
        let mut nearest = (0.0, pixel);
        for (share, [right, down, _]) in self.at(pixel).into_iter().zip(self.shares) {
            // The square of how much it changes with a pixel across the edge.
            let steep = right * right + down * down;
            let away = share * share / steep;
            if share < 0.0 && steep > 0.0 && away > nearest.0 {
                let back = share / steep;
                nearest = (away, [pixel[0] - right * back, pixel[1] - down * back]);
            }
        }
        nearest
    }
}

fn is_inside([a, b, c]: [f64; 3]) -> bool {
    a >= 0.0 && b >= 0.0 && c >= 0.0
}

/// In this order, what a row has in common is only counted once for it.
fn value([right, down, start]: Plane, [x, y]: [f64; 2]) -> f64 {
    (start + down * y) + right * x
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests {
    use rivet_mir::space::{Corner, Face, Mesh};

    use super::*;
    use crate::{Look, Picture, Scene};

    const LENS: f64 = 200.0;

    fn least([a, b, c]: [f64; 3]) -> f64 {
        a.min(b).min(c)
    }

    /// A camera that is one unit above the ground.
    fn view() -> View {
        let mut view = View::new([160, 120]);
        view.turn = [[4096, 0, 0], [0, -4096, 0], [0, 0, 4096]];
        view.set_place([0, 1 << 16, 0]);
        view.set_lens(LENS as u16);
        view
    }

    fn sheet_of(corners: &[([i16; 3], [u8; 2])], view: &View) -> Option<Sheet> {
        let pin = |(point, place): &([i16; 3], [u8; 2])| Pin {
            at: view.place_finely(*point),
            place: fine(*place),
        };
        Sheet::new(&corners.iter().map(pin).collect::<Vec<_>>(), view)
    }

    /// Ground between two depths in units, two to each side, with 32 by 32 texels.
    fn ground(near: i16, far: i16) -> [([i16; 3], [u8; 2]); 4] {
        let [near, far] = [near, far].map(|depth| depth * 256);
        [
            ([-512, 0, far], [0, 0]),
            ([512, 0, far], [31, 0]),
            ([512, 0, near], [31, 31]),
            ([-512, 0, near], [0, 31]),
        ]
    }

    /// The texel of the ground that is in the middle of a pixel.
    fn right(x: i32, y: i32, near: f64, far: f64) -> [f64; 2] {
        let [x, y] = [f64::from(x) - 159.5, f64::from(y) - 119.5];
        let depth = LENS / y;
        let across = x * depth / LENS;
        let along = [(across + 2.0) / 4.0, (far - depth) / (far - near)];
        along.map(|part| part * 31.0 + 0.5)
    }

    #[test]
    fn each_texel_is_where_it_belongs() {
        // The first goes through the camera, the last is far away.
        for (near, far) in [(-3, 5), (1, 9), (20, 60)] {
            let sheet = sheet_of(&ground(near, far), &view()).expect("it is seen");
            let mut seen = 0;
            for y in 121..240 {
                for x in 0..320 {
                    let right = right(x, y, near.into(), far.into());
                    if right.iter().all(|place| (0.5..31.5).contains(place)) {
                        let found = sheet.at(x, y).map(f64::from);
                        for axis in 0..2 {
                            let off = right[axis] - found[axis];
                            assert!((-0.001..=1.001).contains(&off), "{x}, {y}: {off}");
                        }
                        seen += 1;
                    }
                }
            }
            assert!(seen > 100, "{near} to {far}: {seen}");
        }
    }

    #[test]
    fn beside_a_face_is_the_texel_at_its_edge() {
        let sheet = sheet_of(&ground(1, 9), &view()).expect("it is seen");
        // Above its far edge, also over the horizon, and below the near one.
        for y in [142, 121, 120, 119, 100] {
            assert_eq!(sheet.at(160, y)[1], 0, "{y}");
        }
        assert_eq!(sheet.at(160, 330)[1], 31);
        assert_eq!([sheet.at(0, 200)[0], sheet.at(319, 200)[0]], [0, 31]);
    }

    #[test]
    fn beside_a_triangle_nothing_else_of_the_texture_is_seen() {
        let [a, b, _, d] = ground(1, 9);
        let sheet = sheet_of(&[a, b, d], &view()).expect("it is seen");
        // What is on the other half of the texture belongs to somebody else.
        for y in 100..240 {
            for x in 0..320 {
                let [across, down] = sheet.at(x, y);
                assert!(across + down <= 32, "{x}, {y}: {across}, {down}");
            }
        }
    }

    #[test]
    fn a_folded_face_shows_each_half_where_it_is() {
        // The third corner is up in the air, on the screen beside the first one.
        let mut face = ground(2, 9);
        face[2].0 = [-512, 700, 2304];
        let sheet = sheet_of(&face, &view()).expect("it is seen");
        let second = sheet.second.expect("it has four corners");
        let mut seen = 0;
        for y in 0..240 {
            for x in 0..320 {
                let pixel = [f64::from(x), f64::from(y)];
                if least(second.at(pixel)) > 0.0 && least(sheet.first.at(pixel)) < 0.0 {
                    let [a, b, d] = [face[2], face[3], face[1]];
                    let alone = sheet_of(&[a, b, d], &view()).expect("it is seen");
                    assert_eq!(sheet.at(x, y), alone.at(x, y), "{x}, {y}");
                    seen += usize::from(value(sheet.first.shares[0], pixel) > 0.0);
                }
            }
        }
        assert!(seen > 1000, "{seen} pixels on the side of the first half");
    }

    #[test]
    fn a_face_seen_from_its_edge_has_none() {
        let mut level = ground(1, 9);
        for corner in &mut level {
            corner.0[1] = 256;
        }
        assert!(sheet_of(&level, &view()).is_none());
        // Half of it is still seen if one corner is not in line.
        level[2].0[1] = 0;
        let half = sheet_of(&level, &view()).expect("half of it is seen");
        assert!(half.second.is_none());
    }

    #[test]
    fn one_texel_can_be_all_of_a_face() {
        let face = ground(1, 9).map(|(point, _)| (point, [7, 255]));
        let sheet = sheet_of(&face, &view()).expect("it is seen");
        for (x, y) in [(0, 0), (160, 200), (319, 239)] {
            assert_eq!(sheet.at(x, y), [7, 255]);
        }
    }

    /// How many pixels of a bent face show a texel that is far from the one of a console, and
    /// how many it has.
    fn astray(points: [[i16; 3]; 4], place: [i32; 3]) -> (usize, usize) {
        // Each texel has another colour, bright enough to tell it from what is behind.
        let texture = Texture {
            width: 32,
            height: 32,
            palette: (0..256)
                .map(|n| 0x4210 | (n & 15) | (n >> 4) << 5)
                .collect(),
            pixels: (0..32 * 32)
                .map(|n| (n / 32 / 2 * 16 + n % 32 / 2) as u8)
                .collect(),
        };
        let places = [[0, 0], [31, 0], [31, 31], [0, 31]];
        let corner = |n: usize| Corner {
            point: n as u16,
            color: [128; 3],
            place: places[n],
        };
        let mesh = Mesh {
            points: points.to_vec(),
            normals: Vec::new(),
            faces: vec![Face {
                corners: (0..4).map(corner).collect(),
                normal: [0, 4096, 0],
                texture: Some(0),
                mix: None,
            }],
        };
        let [pc, console] = [Look::Pc, Look::Console].map(|look| {
            let mut scene = Scene::with(320, 240, look);
            scene.transform([[4096, 0, 0], [0, -4096, 0], [0, 0, 4096]], place);
            scene.mesh(&mesh, 0x7FFF, 0, false);
            let mut picture = Picture::new(320, 240);
            scene.draw(std::slice::from_ref(&texture), &mut picture);
            picture
        });
        let far = |(a, b): &(&u16, &u16)| {
            let part = |color: u16, shift: u16| i32::from(color >> shift & 15);
            [0, 5]
                .iter()
                .any(|n| (part(**a, *n) - part(**b, *n)).abs() > 4)
        };
        let pixels = pc.pixels().iter().zip(console.pixels());
        let seen = pixels.clone().filter(|(pc, _)| **pc != 0).count();
        (pixels.filter(far).count(), seen)
    }

    #[test]
    fn each_piece_of_a_bent_face_shows_what_is_on_it() {
        let above = [0, 1 << 16, 0];
        for (points, place) in [
            // The first half looks away.
            (
                [
                    [-1157, -256, 1175],
                    [-133, 48, 1175],
                    [-133, 196, 151],
                    [-1157, 178, 151],
                ],
                above,
            ),
            // Pieces are beside both halves.
            (
                [
                    [-66, -206, 1914],
                    [958, -580, 1914],
                    [958, -198, 890],
                    [-66, -340, 890],
                ],
                [0; 3],
            ),
            // It goes through the camera.
            (
                [
                    [282, -36, -773],
                    [637, -161, 178],
                    [19, 75, 879],
                    [-458, 85, -77],
                ],
                [0; 3],
            ),
        ] {
            assert!(is_bent(&points));
            let (astray, seen) = astray(points, place);
            assert!(
                seen > 500 && astray * 50 < seen,
                "{astray} of {seen}: {points:?}"
            );
        }
    }

    #[test]
    fn a_face_is_bent_if_a_corner_is_out_of_its_plane() {
        let square = |up| {
            [
                [-256, 0, 256],
                [256, 0, 256],
                [256, up, -256],
                [-256, 0, -256],
            ]
        };
        assert_eq!(
            [0, 2, 3, -40].map(|up| is_bent(&square(up))),
            [false, false, true, true]
        );
        assert!(!is_bent(&square(99)[..3]));
    }
}
