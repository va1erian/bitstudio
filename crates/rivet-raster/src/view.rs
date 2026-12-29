//! From a point of a mesh to a pixel, with the rounding of the PlayStation's GTE
//! (psx-spx `geometrytransformationenginegte.md`, "GTE Coordinate Calculation Commands").

use rivet_mir::space::{CLOSE, UNIT};

use crate::fog::Fog;

/// The places on the screen that the GTE has.
const SCREEN: std::ops::RangeInclusive<i64> = -0x400..=0x3FF;

/// The pixels to the right of the middle, and below it, that a corner may be at so that no
/// face is larger than the drawing chip draws it (`triangle.rs`): the first that is not.
const BESIDE: [i32; 2] = [512, 256];

/// What is odd about a point, so that its faces need more than being drawn.
pub(crate) mod odd {
    /// Too near for the GTE, or behind the camera.
    pub const NEAR: u8 = 1;
    /// Too far for it.
    pub const FAR: u8 = 2;
    /// Too far beside the picture for the drawing chip.
    pub const BESIDE: u8 = 4;
    /// In the fog.
    pub const FOG: u8 = 8;
    /// Behind it.
    pub const AWAY: u8 = 16;
    /// So close that a texture may bend.
    pub const CLOSE: u8 = 32;
}

/// How the meshes that follow are seen.
#[derive(Clone, Copy, Debug)]
pub(crate) struct View {
    /// What a mesh's own `x`, `y` and `z` add to each place, row by row.
    pub turn: [[i16; 3]; 3],
    /// Whether that mirrors a mesh, so that the corners of its faces go the other way around.
    pub mirrored: bool,
    /// Where its middle is, in parts of a unit.
    middle_at: [i32; 3],
    /// How far away the picture is.
    lens: u16,
    /// The middle of the picture.
    middle: [i32; 2],
}

/// A point as it is seen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Seen {
    pub x: i32,
    pub y: i32,
    /// How far away it is, up to `$FFFF`, or the least that can be seen if that is more.
    pub depth: i32,
    /// What of [`odd`] it is.
    pub odd: u8,
}

impl View {
    pub fn new(middle: [i32; 2]) -> View {
        View {
            turn: [[0x1000, 0, 0], [0, 0x1000, 0], [0, 0, 0x1000]],
            mirrored: false,
            middle_at: [0; 3],
            lens: 256,
            middle,
        }
    }

    /// Takes a place in 16.16 fixed point.
    pub fn set_place(&mut self, place: [i32; 3]) {
        self.middle_at =
            place.map(|at| at / (0x1_0000 / UNIT) - i32::from(at % (0x1_0000 / UNIT) < 0));
    }

    pub fn set_lens(&mut self, lens: u16) {
        self.lens = lens.clamp(64, 1024);
    }

    pub fn lens(&self) -> i32 {
        self.lens.into()
    }

    /// The least depth that is not too near.
    pub fn near(&self) -> i32 {
        self.lens() / 2 + 1
    }

    /// Whether points are all beside the same edge of the picture. A point that is too near
    /// has moved towards the middle, so that this is right for it, too.
    pub fn is_beside(&self, points: impl Iterator<Item = Seen> + Clone) -> bool {
        let [width, height] = self.middle.map(|middle| middle * 2);
        let all = |is: &dyn Fn(&Seen) -> bool| points.clone().all(|seen| is(&seen));
        all(&|seen| seen.x < 0)
            || all(&|seen| seen.x >= width)
            || all(&|seen| seen.y < 0)
            || all(&|seen| seen.y >= height)
    }

    /// Whether a face looks to the camera whose first three corners in the order of a Z are
    /// these: `NCLIP` of the GTE. For a mirrored one, the console turns all bits of the
    /// number around, which is one instruction and leaves out what has half a pixel.
    pub fn sees_front(&self, [a, b, c]: [Seen; 3]) -> bool {
        let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        if self.mirrored { !area > 0 } else { area > 0 }
    }

    /// Where the camera has a point of the mesh.
    pub fn place(&self, point: [i16; 3]) -> [i32; 3] {
        [0, 1, 2].map(|row| {
            let turned = self.turn[row].iter().zip(point);
            let turned: i64 = turned.map(|(t, p)| i64::from(*t) * i64::from(p)).sum();
            (((i64::from(self.middle_at[row]) << 12) + turned) >> 12) as i32
        })
    }

    /// The same without rounding it to a part of a unit.
    pub fn place_finely(&self, point: [i16; 3]) -> [f64; 3] {
        [0, 1, 2].map(|row| {
            let turned = self.turn[row].iter().zip(point);
            let turned: i64 = turned.map(|(t, p)| i64::from(*t) * i64::from(p)).sum();
            f64::from(self.middle_at[row]) + turned as f64 / 4096.0
        })
    }

    /// How far each pixel goes along a way: by how much more with each to the right and down,
    /// and how far in the middle of the first. It is counted for a depth of 1.
    pub fn over_screen(&self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let lens = f64::from(self.lens);
        let [left, top] = self.middle.map(|middle| 0.5 - f64::from(middle));
        let (right, down) = (x / lens, y / lens);
        [right, down, z + right * left + down * top]
    }

    /// `RTPS`, of a place before the camera.
    pub fn see(&self, [x, y, z]: [i32; 3], fog: &Fog) -> Seen {
        let depth = z.clamp(0, 0xFFFF);
        let scale = divide(self.lens.into(), depth as u32);
        let on_screen = |at: i32, middle: i32| {
            let at = i64::from(at.clamp(-0x8000, 0x7FFF));
            let pixel = (i64::from(scale) * at + (i64::from(middle) << 16)) >> 16;
            pixel.clamp(*SCREEN.start(), *SCREEN.end()) as i32
        };
        let [x, y] = [on_screen(x, self.middle[0]), on_screen(y, self.middle[1])];
        let beside = |at: i32, axis: usize| {
            let from_middle = at - self.middle[axis];
            !(-BESIDE[axis]..BESIDE[axis]).contains(&from_middle)
        };
        let odd = [
            (odd::NEAR, depth < self.near()),
            (odd::FAR, depth == 0xFFFF),
            (odd::BESIDE, beside(x, 0) || beside(y, 1)),
            (odd::FOG, depth > fog.from),
            (odd::AWAY, depth >= fog.to),
            (odd::CLOSE, depth < CLOSE),
        ];
        let odd = odd.into_iter().filter(|(_, is)| *is);
        let odd = odd.fold(0, |all, (bit, _)| all | bit);
        let depth = depth.max(self.near());
        Seen { x, y, depth, odd }
    }
}

/// `lens / depth` with 16 bits after the point, and with the small mistakes of the GTE
/// (the same, "GTE Division Inaccuracy").
fn divide(lens: u32, depth: u32) -> u32 {
    const MOST: u32 = 0x1_FFFF;
    if lens >= depth * 2 {
        return MOST;
    }
    let shift = depth.leading_zeros() - 16;
    let (lens, depth) = (u64::from(lens) << shift, u64::from(depth) << shift);
    let guess = inverse((depth - 0x7FC0) >> 7) + 0x101;
    let better = (0x200_0080 - depth * guess) >> 8;
    let best = (0x80 + better * guess) >> 8;
    ((lens * best + 0x8000) >> 16).min(MOST.into()) as u32
}

/// An entry of the table that the GTE begins with, by the formula that is given there.
fn inverse(entry: u64) -> u64 {
    (0x4_0000 / (entry + 0x100))
        .div_ceil(2)
        .saturating_sub(0x101)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(view: &View, point: [i16; 3]) -> Seen {
        view.see(view.place(point), &Fog::NONE)
    }

    #[test]
    fn division_is_nearly_right() {
        for (lens, depth) in [(256, 129), (256, 256), (256, 1000), (1024, 65535), (1, 1)] {
            let exact = f64::from(lens) * 65536.0 / f64::from(depth);
            let found = f64::from(divide(lens, depth));
            assert!(
                (found - exact).abs() < 2.0,
                "{lens}/{depth}: {found}, {exact}"
            );
        }
        assert_eq!(divide(256, 128), 0x1_FFFF);
        assert_eq!(divide(256, 0), 0x1_FFFF);
        // Two of the special cases of the source.
        assert_eq!(divide(0xFE3F, 0x7F20), 0x1_FFFF);
        assert_eq!(divide(0xF015, 0x780B), 0x1_FFFF);
    }

    #[test]
    fn the_table_is_the_one_of_the_source() {
        let some = [(0, 0xFF), (1, 0xFD), (9, 0xEE), (0x40, 0x99), (0x100, 0)];
        for (entry, wanted) in some {
            assert_eq!(inverse(entry), wanted, "{entry}");
        }
    }

    #[test]
    fn what_is_twice_as_far_is_half_as_far_from_the_middle() {
        let mut view = View::new([160, 120]);
        view.set_place([0, 0, 2 << 16]);
        let near = seen(&view, [256, -256, 0]);
        assert_eq!((near.x, near.y, near.depth), (288, -8, 512));
        view.set_place([0, 0, 4 << 16]);
        let far = seen(&view, [256, -256, 0]);
        assert_eq!((far.x, far.y, far.depth), (224, 56, 1024));
    }

    #[test]
    fn what_is_odd_about_a_point_is_known() {
        let mut view = View::new([160, 120]);
        for (place, known) in [
            ([0, 0, -5], odd::NEAR | odd::CLOSE),
            ([0, 0, 128], odd::NEAR | odd::CLOSE),
            ([0, 0, 129], odd::CLOSE),
            ([0, 0, 3071], odd::CLOSE),
            ([0, 0, 3072], 0),
            ([0, 0, 65534], 0),
            ([0, 0, 65535], odd::FAR),
            ([511, 255, 256], odd::CLOSE),
            ([-512, -256, 256], odd::CLOSE),
            ([512, 0, 256], odd::BESIDE | odd::CLOSE),
            ([0, 256, 256], odd::BESIDE | odd::CLOSE),
            ([-513, 0, 256], odd::BESIDE | odd::CLOSE),
            ([0, -257, 256], odd::BESIDE | odd::CLOSE),
        ] {
            view.set_place(place.map(|at| at * 256));
            assert_eq!(seen(&view, [0; 3]).odd, known, "{place:?}");
        }
        view.set_place([0, 0, 0x7FFF_FFFF]);
        assert_eq!(seen(&view, [0; 3]).odd, odd::FAR);
        let mut fog = Fog::NONE;
        fog.set(300, 500);
        for (z, known) in [
            (300, 0),
            (301, odd::FOG),
            (499, odd::FOG),
            (500, odd::FOG | odd::AWAY),
        ] {
            assert_eq!(view.see([0, 0, z], &fog).odd, known | odd::CLOSE, "{z}");
        }
    }

    #[test]
    fn a_place_is_rounded_down() {
        let mut view = View::new([0, 0]);
        view.set_place([-1, 255, -256]);
        assert_eq!(view.middle_at, [-1, 0, -1]);
    }
}
