//! Where a texture is on a face that goes away from the camera, by how far away each pixel is.
//!
//! The whole face says that, as the mesh has it, and not its pieces: those are cut for the
//! PlayStation (`near.rs`), and have their corners on whole pixels and texels.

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
    /// The least and the last texel of the face, across and down.
    ends: [[i32; 2]; 2],
}

/// The same for three corners. What is on a texture changes evenly over the screen once it
/// is divided by the depth, and so does 1 by the depth.
#[derive(Clone, Copy, Debug)]
struct Half {
    places: [Plane; 2],
    near: Plane,
    /// The least that `near` is on the face. Corners are on whole pixels, so that some
    /// pixels are beside it, maybe beyond the horizon.
    least: f64,
    /// How much of the first corner is in a pixel: less than nothing beyond the other two.
    own: Plane,
}

/// A corner where the camera has it, with its place on the texture.
#[derive(Clone, Copy)]
struct Pin {
    at: [f64; 3],
    place: [f64; 2],
}

impl Sheet {
    /// That of a face whose corners go around, each with its point in the mesh and its place
    /// on the texture. There is none if the camera sees it from its edge.
    pub fn new(corners: &[([i16; 3], [u8; 2])], view: &View) -> Option<Sheet> {
        let ends = [0, 1].map(|axis| {
            let places = corners.iter().map(|(_, place)| i32::from(place[axis]));
            [places.clone().min().unwrap_or(0), places.max().unwrap_or(0)]
        });
        let pin = |(point, place): &([i16; 3], [u8; 2])| Pin {
            at: view.place_finely(*point),
            // In the middle of its texel, as on the consoles.
            place: place.map(|texel| f64::from(texel) + 0.5),
        };
        let pins: Vec<Pin> = corners.iter().map(pin).collect();
        let (first, second) = match *pins.as_slice() {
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
            ends,
        })
    }

    /// The texel of a pixel.
    pub fn at(&self, x: i32, y: i32) -> [i32; 2] {
        let pixel = [f64::from(x), f64::from(y)];
        let half = match &self.second {
            Some(second) if value(self.first.own, pixel) < 0.0 => second,
            _ => &self.first,
        };
        let depth = 1.0 / value(half.near, pixel).max(half.least);
        [0, 1].map(|axis| {
            let [least, last] = self.ends[axis];
            let place = value(half.places[axis], pixel) * depth;
            // Rounds to 0, but no texel is below that.
            (place as i32).clamp(least, last)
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
        // How much of each corner is in what a pixel shows, divided by its depth.
        let shares = across.map(|way| view.over_screen(way.map(|part| part / volume)));
        let sum = |much: [f64; 3]| -> Plane {
            [0, 1, 2].map(|part| (0..3).map(|n| shares[n][part] * much[n]).sum())
        };
        let farthest = a[2].max(b[2]).max(c[2]);
        Some(Half {
            places: [0, 1].map(|axis| sum(pins.map(|pin| pin.place[axis]))),
            near: sum([1.0; 3]),
            least: 1.0 / farthest.max(1.0),
            own: shares[0],
        })
    }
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
    use super::*;

    const LENS: f64 = 200.0;

    /// A camera that is one unit above the ground.
    fn view() -> View {
        let mut view = View::new([160, 120]);
        view.turn = [[4096, 0, 0], [0, -4096, 0], [0, 0, 4096]];
        view.set_place([0, 1 << 16, 0]);
        view.set_lens(LENS as u16);
        view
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
            let sheet = Sheet::new(&ground(near, far), &view()).expect("it is seen");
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
        let sheet = Sheet::new(&ground(1, 9), &view()).expect("it is seen");
        // Above its far edge, also over the horizon, and below the near one.
        for y in [142, 121, 120, 119, 100] {
            assert_eq!(sheet.at(160, y)[1], 0, "{y}");
        }
        assert_eq!(sheet.at(160, 330)[1], 31);
        assert_eq!([sheet.at(0, 200)[0], sheet.at(319, 200)[0]], [0, 31]);
    }

    #[test]
    fn both_halves_of_a_bent_face_meet_at_its_diagonal() {
        let mut face = ground(1, 9);
        face[2].0[1] = 100;
        let sheet = Sheet::new(&face, &view()).expect("it is seen");
        let second = sheet.second.expect("it has four corners");
        // Where nothing of the first corner is left, both say the same.
        let [right, down, start] = sheet.first.own;
        for y in 150..240 {
            let y = f64::from(y);
            let x = -(start + down * y) / right;
            let place = |half: &Half| {
                let near = value(half.near, [x, y]);
                half.places.map(|place| value(place, [x, y]) / near)
            };
            let (one, other) = (place(&sheet.first), place(&second));
            for axis in 0..2 {
                assert!((one[axis] - other[axis]).abs() < 0.001, "{one:?} {other:?}");
            }
        }
    }

    #[test]
    fn a_face_seen_from_its_edge_has_none() {
        let mut level = ground(1, 9);
        for corner in &mut level {
            corner.0[1] = 256;
        }
        assert!(Sheet::new(&level, &view()).is_none());
        // Half of it is still seen if one corner is not in line.
        level[2].0[1] = 0;
        let half = Sheet::new(&level, &view()).expect("half of it is seen");
        assert!(half.second.is_none());
    }

    #[test]
    fn one_texel_can_be_all_of_a_face() {
        let face = ground(1, 9).map(|(point, _)| (point, [7, 255]));
        let sheet = Sheet::new(&face, &view()).expect("it is seen");
        for (x, y) in [(0, 0), (160, 200), (319, 239)] {
            assert_eq!(sheet.at(x, y), [7, 255]);
        }
    }
}
