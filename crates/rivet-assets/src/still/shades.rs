//! The colours of a Mega Drive with shadow and highlight (Genesis Software Manual, "VDP
//! Registers", register 12; jgenesis genesis-components/src/vdp/render.rs,
//! `determine_pixel_color`).
//!
//! Where neither plane has priority, all is in shadow. Sprites of palette 3 do not show
//! their colours 14 and 15: the first lights what is below it up, from shadow to normal or
//! from normal to highlight, and the second puts it in shadow. So a tile below such a
//! sprite has every colour of its palette in three shades, chosen for each pixel.

use rivet_mir::Target;

use super::colors::{Choice, Rgb};
use crate::sheet::PALETTE_COLORS;

/// How bright the eight levels are in shadow, as they are, and in highlight (jgenesis
/// genesis-components/src/vdp/colors.rs, `NON_LINEAR`).
const SHADES: [[u8; 8]; 3] = [
    [0, 29, 52, 70, 87, 101, 116, 130],
    [0, 52, 87, 116, 144, 172, 206, 255],
    [130, 144, 158, 172, 187, 206, 228, 255],
];

/// How a colour is shown, as the number of its row in [`SHADES`].
pub(super) const SHADOW: u8 = 0;
pub(super) const NORMAL: u8 = 1;
pub(super) const HIGHLIGHT: u8 = 2;

/// The levels of red, green and blue of a colour, from 0 to 7.
pub(super) type Levels = [u8; 3];

/// The colours of a palette behind the first one, which is black in all of them, as the
/// backdrop shows there.
pub(super) type Palette = [Levels; PALETTE_COLORS];

/// What is chosen for a tile as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Light {
    /// All of it in shadow.
    Shadow,
    /// Nothing special.
    Normal,
    /// One of three shades for each pixel, below a sprite.
    Free,
}

impl Light {
    /// Those that take no sprite.
    pub const PLAIN: [Light; 2] = [Light::Shadow, Light::Normal];

    fn shades(self) -> &'static [u8] {
        match self {
            Light::Shadow => &[SHADOW],
            Light::Normal => &[NORMAL],
            // The usual one first, as the first of equal choices is taken.
            Light::Free => &[NORMAL, SHADOW, HIGHLIGHT],
        }
    }
}

/// How a level looks in a shade.
pub(super) fn shown(shade: u8, level: u8) -> i32 {
    i32::from(SHADES[usize::from(shade)][usize::from(level)])
}

/// The number of the colour in its palette, and the shade, in one code.
fn code(entry: usize, shade: u8) -> u8 {
    entry as u8 | shade << 4
}

/// The number and the shade of a code.
pub(super) fn parts(code: u8) -> (u8, u8) {
    (code & 15, code >> 4)
}

/// Every colour a pixel can have in a tile with that palette and light.
pub(super) fn choices(palette: &Palette, light: Light) -> Vec<Choice> {
    let mut found: Vec<Choice> = Vec::new();
    let black = [0; 3];
    for &shade in light.shades() {
        for (entry, levels) in std::iter::once(&black).chain(palette).enumerate() {
            let color: Rgb = levels.map(|level| shown(shade, level));
            if found.iter().all(|known| known.color != color) {
                let code = code(entry, shade);
                found.push(Choice { color, code });
            }
        }
    }
    found
}

/// The levels that show `color` best without shadow or highlight.
pub(super) fn levels(color: Rgb) -> Levels {
    native_levels(Target::MegaDrive.color(color.map(|part| part.clamp(0, 255) as u8)))
}

/// The levels of `0000BBB0GGG0RRR0`.
pub(super) fn native_levels(color: u16) -> Levels {
    [1, 5, 9].map(|shift| (color >> shift & 7) as u8)
}

/// The other way round.
pub(super) fn native([r, g, b]: Levels) -> u16 {
    u16::from(b) << 9 | u16::from(g) << 5 | u16::from(r) << 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_usual_shade_is_what_the_target_says() {
        for level in 0..8 {
            let color = Target::MegaDrive.shown(native([level; 3]));
            assert_eq!(color.map(i32::from), [shown(NORMAL, level); 3]);
            assert_eq!(native_levels(native([level, 0, 7])), [level, 0, 7]);
        }
    }

    #[test]
    fn a_free_tile_has_three_shades_of_each_colour() {
        let palette = std::array::from_fn(|i| [(i % 7) as u8 + 1, (i / 7) as u8 + 1, 3]);
        assert_eq!(choices(&palette, Light::Normal).len(), 16);
        // Black is the same in shadow.
        assert_eq!(choices(&palette, Light::Free).len(), 47);
        assert_eq!(parts(code(9, HIGHLIGHT)), (9, HIGHLIGHT));
    }
}
