//! Commands of the drawing chip, the RDP, as `include/rdpq_macros.h` and `src/rdpq` in
//! libdragon have them (Unlicense). Each is 64 bits.

/// Pixels that are colours.
const RED_GREEN_BLUE: u64 = 0;
/// Pixels that are the entry of a palette.
const ENTRIES: u64 = 2;

/// How large a pixel is, by its number in commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Four = 0,
    Eight = 1,
    Sixteen = 2,
}

/// A part of a texture: its first column and row, and its last ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub from: [u16; 2],
    pub to: [u16; 2],
}

/// The chip has 8 descriptions of what is in its memory for textures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    /// What faces have on them.
    Shown = 0,
    /// What loads palettes.
    Palette = 6,
    /// What loads pixels.
    Pixels = 7,
}

/// Before the palettes, in words of 64 bits: they are in the upper half of the memory for
/// textures if pixels are entries of them.
const PALETTES: u64 = 256;

const fn command(number: u64, rest: u64) -> u64 {
    number << 56 | rest
}

/// Waits until what the chip still draws no longer needs its settings.
pub const SYNC_PIPE: u64 = command(0x27, 0);
/// Until it no longer needs the descriptions of textures.
pub const SYNC_TILE: u64 = command(0x28, 0);
/// Until it no longer needs their pixels.
pub const SYNC_LOAD: u64 = command(0x26, 0);

/// Sets the colour that pictures are tinted with: red, green and blue, and how clear it is.
pub fn set_color(color: u32) -> u64 {
    command(0x3A, color.into())
}

/// Where in the main memory what is loaded next is, in rows so wide. The address is added.
pub fn image(size: Size, width: u16) -> u64 {
    let format = if size == Size::Sixteen {
        RED_GREEN_BLUE
    } else {
        ENTRIES
    };
    let size = size as u64;
    command(
        0x3D,
        format << 53 | size << 51 | (u64::from(width) - 1) << 32,
    )
}

/// What a tile is: how large its pixels are, how many words of 64 bits a row has, and where
/// it begins. Outside there is what is at its edge.
pub const fn tile(tile: Tile, size: Size, line: u64, at: u64) -> u64 {
    const EDGES: u64 = 1 << 19 | 1 << 9;
    let format = match size {
        Size::Sixteen => RED_GREEN_BLUE,
        _ => ENTRIES,
    };
    let what = format << 53 | (size as u64) << 51 | line << 41 | at << 32;
    command(0x35, what | (tile as u64) << 24 | EDGES)
}

/// Loads a window of an image.
pub fn load(tile: Tile, window: Window) -> u64 {
    command(0x34, bounds(tile, window))
}

/// Says which part of a texture a tile has.
pub fn bounds_of(tile: Tile, window: Window) -> u64 {
    command(0x32, bounds(tile, window))
}

/// What a palette is loaded with. If its pixels had more than 4 bits, the entries would come
/// apart and not where they are looked up (parallel-rdp, `shaders/tmem_update.comp`).
pub const PALETTE_TILE: u64 = tile(Tile::Palette, Size::Four, 0, PALETTES);

/// Loads so many entries of a palette.
pub fn load_palette(count: u16) -> u64 {
    let window = Window {
        from: [0; 2],
        to: [count - 1, 0],
    };
    command(0x30, bounds(Tile::Palette, window))
}

/// In quarters of a pixel.
fn bounds(tile: Tile, Window { from, to }: Window) -> u64 {
    let [left, top] = from.map(|n| u64::from(n) << 2);
    let [right, bottom] = to.map(|n| u64::from(n) << 2);
    left << 44 | top << 32 | (tile as u64) << 24 | right << 12 | bottom
}

/// What becomes the colour of a pixel, `(a - b) * c + d`, in one of the two steps.
#[derive(Clone, Copy)]
pub struct Colors {
    pub a: u64,
    pub b: u64,
    pub c: u64,
    pub d: u64,
}

/// The numbers of what goes into [`Colors`]. In the second step, that of the first is 0.
pub mod from {
    pub const LAST: u64 = 0;
    pub const TEXTURE: u64 = 1;
    /// The colour that the program sets, and its other one.
    pub const SET: u64 = 3;
    pub const SHADE: u64 = 4;
    /// These are for the place that they are used in.
    pub const NO_A: u64 = 8;
    pub const NO_B: u64 = 8;
    pub const NO_C: u64 = 16;
    pub const NO_D: u64 = 7;
    pub const ONE: u64 = 6;
    /// Nothing, in any place of how clear a pixel is, and the other colour that is set, which
    /// is not clear at all.
    pub const NO_ALPHA: u64 = 7;
    pub const OTHER: u64 = 5;
}

impl Colors {
    /// How clear a pixel is, as clear as `what`.
    pub const fn as_clear_as(what: u64) -> Colors {
        Colors {
            a: from::NO_ALPHA,
            b: from::NO_ALPHA,
            c: from::NO_ALPHA,
            d: what,
        }
    }
}

/// How the colours of pixels are made in both steps, and how clear they are.
pub fn combine(colors: [Colors; 2], alpha: [Colors; 2]) -> u64 {
    let [first, second] = colors;
    let alpha_of = |Colors { a, b, c, d }: Colors, places: [u32; 4]| {
        let all = [a, b, c, d].into_iter().zip(places);
        all.map(|(n, place)| n << place).sum::<u64>()
    };
    command(
        0x3C,
        first.a << 52
            | first.c << 47
            | first.b << 28
            | first.d << 15
            | second.a << 37
            | second.c << 32
            | second.b << 24
            | second.d << 6
            | alpha_of(alpha[0], [44, 12, 41, 9])
            | alpha_of(alpha[1], [21, 3, 18, 0]),
    )
}

/// What of a pixel and the one that is there already is seen: `p * a + m * b`.
#[derive(Clone, Copy)]
pub struct Blend {
    pub p: u64,
    pub a: u64,
    pub m: u64,
    pub b: u64,
}

/// The numbers for [`Blend`].
pub mod blend {
    /// For `p` and `m`.
    pub const PIXEL: u64 = 0;
    pub const MEMORY: u64 = 1;
    pub const BLACK: u64 = 2;
    pub const FOG: u64 = 3;
    /// For `a`: how clear the pixel, the colour of the fog or the shade is.
    pub const OF_PIXEL: u64 = 0;
    pub const OF_FOG: u64 = 1;
    pub const OF_SHADE: u64 = 2;
    /// For `b`: what `a` lacks of 1, or 1.
    pub const REST: u64 = 0;
    pub const ALL: u64 = 2;
}

/// What an entry of a palette is.
#[derive(Clone, Copy)]
pub enum Palette {
    /// A colour of 15 bits, and whether it is seen.
    Colors = 2,
    /// How bright and how clear something is, 8 bits each.
    Clear = 3,
}

/// How the chip works.
#[derive(Clone, Copy)]
pub struct Modes {
    /// Whether it takes two steps for each pixel.
    pub is_double: bool,
    /// What the entries of palettes are if there is a texture. Where its pixels are clear,
    /// nothing is drawn.
    pub palette: Option<Palette>,
    /// Whether a texture becomes smaller with the distance.
    pub is_deep: bool,
    /// Whether it makes up for colours that the picture has not.
    pub is_dithered: bool,
    /// Whether depths are looked at, and also written.
    pub depth: [bool; 2],
    /// Whether a pixel is mixed with the one that is there.
    pub is_mixed: bool,
    pub blend: [Blend; 2],
}

impl Modes {
    /// The command.
    pub fn command(&self) -> u64 {
        let when = |is: bool, bits: u64| if is { bits } else { 0 };
        let blends = self.blend.iter().zip([0, 2]).map(|(blend, step)| {
            let Blend { p, a, m, b } = *blend;
            p << (30 - step) | a << (26 - step) | m << (22 - step) | b << (18 - step)
        });
        let [is_compared, is_written] = self.depth;
        // Textures are looked up as they are, without colours between pixels, and dithered
        // with the pattern that the picture's filter knows.
        command(
            0x2F,
            when(self.is_double, 1 << 52)
                | self.palette.map_or(0, |palette| (palette as u64) << 46 | 1)
                | when(self.is_deep, 1 << 51)
                | 1 << 43
                | 2 << 41
                | when(!self.is_dithered, 3 << 38)
                | 3 << 36
                | blends.sum::<u64>()
                | when(self.is_mixed, 1 << 14 | 1 << 6)
                | 2 << 8
                | when(is_written, 1 << 5)
                | when(is_compared, 1 << 4),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Against the macros of libdragon, worked out by hand.
    #[test]
    fn commands_have_the_right_bits() {
        let window = Window {
            from: [8, 16],
            to: [39, 79],
        };
        assert_eq!(image(Size::Eight, 128), 0x3D48_007F_0000_0000);
        assert_eq!(image(Size::Sixteen, 1), 0x3D10_0000_0000_0000);
        assert_eq!(tile(Tile::Shown, Size::Four, 4, 0), 0x3540_0800_0008_0200);
        assert_eq!(load(Tile::Pixels, window), 0x3402_0040_0709_C13C);
        assert_eq!(bounds_of(Tile::Shown, window), 0x3202_0040_0009_C13C);
        assert_eq!(load_palette(16), 0x3000_0000_0603_C000);
    }
}
