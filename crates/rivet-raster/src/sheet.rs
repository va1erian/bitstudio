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
struct Pin {
    at: [f64; 3],
    place: [f64; 2],
}

impl Sheet {
    /// That of a face whose corners go around, each with its point in the mesh and its place
    /// on the texture. There is none if the camera sees it from its edge.
    pub fn new(corners: &[([i16; 3], [u8; 2])], view: &View) -> Option<Sheet> {
        let last = [0, 1].map(|axis| {
            let places = corners.iter().map(|(_, place)| i32::from(place[axis]));
            places.max().unwrap_or(0)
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
            places: pins.map(|pin| pin.place),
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
    use super::*;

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
    fn beside_a_triangle_nothing_else_of_the_texture_is_seen() {
        let [a, b, _, d] = ground(1, 9);
        let sheet = Sheet::new(&[a, b, d], &view()).expect("it is seen");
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
        let sheet = Sheet::new(&face, &view()).expect("it is seen");
        let second = sheet.second.expect("it has four corners");
        let mut seen = 0;
        for y in 0..240 {
            for x in 0..320 {
                let pixel = [f64::from(x), f64::from(y)];
                if least(second.at(pixel)) > 0.0 && least(sheet.first.at(pixel)) < 0.0 {
                    let [a, b, d] = [face[2], face[3], face[1]];
                    let alone = Sheet::new(&[a, b, d], &view()).expect("it is seen");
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
