//! Fading into the backdrop.

/// How much of the fog's colour there is at most.
const ALL: i32 = 4096;

/// The bits after the point in how much more there is with each step away.
const SLOPE: u32 = 16;

/// The backdrop, and how what is far away takes its colour.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fog {
    /// The colour of the backdrop, 15 bits.
    pub backdrop: u16,
    /// The farthest that is as clear as ever.
    pub from: i32,
    /// The nearest that has the colour of the backdrop.
    pub to: i32,
}

impl Fog {
    /// None, before a black backdrop.
    pub const NONE: Fog = Fog {
        backdrop: 0,
        from: 0xFFFF,
        to: 0x1_0000,
    };

    pub fn set(&mut self, from: u16, to: u16) {
        self.from = from.into();
        self.to = i32::from(to).max(self.from + 1);
    }

    fn parts(&self) -> [i32; 3] {
        [0, 5, 10].map(|shift| i32::from(self.backdrop >> shift & 31))
    }

    /// The colour of the backdrop with 8 bits: the middle of those that become it, so
    /// that dithering does not make another of it.
    pub fn color(&self) -> [i32; 3] {
        self.parts().map(|part| part * 8 + 4)
    }

    /// What white has to be tinted with to be as bright.
    pub fn glow(&self) -> [i32; 3] {
        self.parts().map(|part| (part * 33 + 15) >> 3)
    }

    /// How much of it there is at a depth, of [`ALL`].
    pub fn at(&self, depth: i32) -> i32 {
        if depth <= self.from {
            0
        } else if depth >= self.to {
            ALL
        } else {
            ((depth - self.from) * ((ALL << SLOPE) / (self.to - self.from))) >> SLOPE
        }
    }
}

/// `DPCS` of the GTE: a colour that is on the way to another (psx-spx
/// `geometrytransformationenginegte.md`, "GTE Color Calculation Commands").
pub(crate) fn faded(color: [u8; 3], to: [i32; 3], much: i32) -> [u8; 3] {
    [0, 1, 2].map(|part| {
        let color = i32::from(color[part]);
        let way = (to[part] - color) << 4;
        (((color << 16) + way * much) >> 16).clamp(0, 255) as u8
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fog_begins_and_ends_where_it_should() {
        let mut fog = Fog::NONE;
        assert_eq!([0, 5000, 0xFFFF].map(|depth| fog.at(depth)), [0; 3]);
        fog.set(1000, 2000);
        let found = [0, 1000, 1500, 1999, 2000, 0xFFFF].map(|depth| fog.at(depth));
        assert_eq!(found, [0, 0, 2047, 4091, ALL, ALL]);
        // The wrong way around, it is a wall.
        fog.set(1000, 7);
        assert_eq!([1000, 1001].map(|depth| fog.at(depth)), [0, ALL]);
    }

    #[test]
    fn a_colour_goes_all_the_way() {
        let there = [4, 252, 60];
        assert_eq!(faded([10, 20, 255], there, 0), [10, 20, 255]);
        assert_eq!(faded([10, 20, 255], there, ALL), [4, 252, 60]);
        assert_eq!(faded([10, 20, 255], there, ALL / 2), [7, 136, 157]);
    }

    #[test]
    fn what_glows_on_black_is_nearly_the_backdrop() {
        for part in 0..32 {
            let fog = Fog {
                backdrop: part,
                ..Fog::NONE
            };
            let white = (31 * fog.glow()[0]) >> 4;
            // Dithering adds from -4 to 3 to it before it loses three bits.
            for (more, most) in [(0, 0), (-4, 1), (3, 1)] {
                let shown = (white + more).clamp(0, 255) >> 3;
                assert!((shown - i32::from(part)).abs() <= most, "{part}: {shown}");
            }
        }
    }
}
