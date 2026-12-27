//! From a point of a mesh to a pixel, with the rounding of the PlayStation's GTE
//! (psx-spx `geometrytransformationenginegte.md`, "GTE Coordinate Calculation Commands").

use rivet_mir::space::UNIT;

/// The places on the screen that the GTE has.
const SCREEN: std::ops::RangeInclusive<i64> = -0x400..=0x3FF;

/// How the meshes that follow are seen.
#[derive(Clone, Copy, Debug)]
pub(crate) struct View {
    /// What a mesh's own `x`, `y` and `z` add to each place, row by row.
    pub turn: [[i16; 3]; 3],
    /// Where its middle is, in parts of a unit.
    place: [i32; 3],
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
    /// How far away it is, or `None` if that is too near or too far to be drawn.
    pub depth: Option<i32>,
}

impl View {
    pub fn new(middle: [i32; 2]) -> View {
        View {
            turn: [[0x1000, 0, 0], [0, 0x1000, 0], [0, 0, 0x1000]],
            place: [0; 3],
            lens: 256,
            middle,
        }
    }

    /// Takes a place in 16.16 fixed point.
    pub fn set_place(&mut self, place: [i32; 3]) {
        self.place = place.map(|at| at / (0x1_0000 / UNIT) - i32::from(at % (0x1_0000 / UNIT) < 0));
    }

    pub fn set_lens(&mut self, lens: u16) {
        self.lens = lens.clamp(1, 1024);
    }

    /// `RTPS`.
    pub fn see(&self, point: [i16; 3]) -> Seen {
        let [x, y, z] = [0, 1, 2].map(|row| {
            let turned = self.turn[row].iter().zip(point);
            let turned: i64 = turned.map(|(t, p)| i64::from(*t) * i64::from(p)).sum();
            ((i64::from(self.place[row]) << 12) + turned) >> 12
        });
        let depth = z.clamp(0, 0xFFFF) as i32;
        let scale = divide(self.lens.into(), depth as u32);
        let on_screen = |at: i64, middle: i32| {
            let at = at.clamp(-0x8000, 0x7FFF);
            let pixel = (i64::from(scale) * at + (i64::from(middle) << 16)) >> 16;
            pixel.clamp(*SCREEN.start(), *SCREEN.end()) as i32
        };
        let known = depth * 2 > i32::from(self.lens) && depth < 0xFFFF;
        Seen {
            x: on_screen(x, self.middle[0]),
            y: on_screen(y, self.middle[1]),
            depth: known.then_some(depth),
        }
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
        let near = view.see([256, -256, 0]);
        assert_eq!((near.x, near.y, near.depth), (288, -8, Some(512)));
        view.set_place([0, 0, 4 << 16]);
        let far = view.see([256, -256, 0]);
        assert_eq!((far.x, far.y, far.depth), (224, 56, Some(1024)));
    }

    #[test]
    fn what_is_too_near_or_too_far_is_not_seen() {
        let mut view = View::new([160, 120]);
        for (z, known) in [
            (-5, false),
            (0, false),
            (128, false),
            (129, true),
            (65534, true),
        ] {
            view.set_place([0, 0, z * 256]);
            assert_eq!(view.see([0, 0, 0]).depth.is_some(), known, "{z}");
        }
        view.set_place([0, 0, 0x7FFF_FFFF]);
        assert_eq!(view.see([0, 0, 0]).depth, None);
    }

    #[test]
    fn a_place_is_rounded_down() {
        let mut view = View::new([0, 0]);
        view.set_place([-1, 255, -256]);
        assert_eq!(view.place, [-1, 0, -1]);
    }
}
