//! Graphics converted for a target.

/// One hardware sprite of a sprite frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    /// Offset from the sprite's left edge.
    pub dx: u8,
    /// Offset from the sprite's top edge.
    pub dy: u8,
    /// Width in tiles. Mega Drive and PC: 1..=4. Super Nintendo: 1 or 2.
    pub w: u8,
    /// Height in tiles, with the same limits; Super Nintendo pieces are square.
    pub h: u8,
    /// Index of the first tile in the sprite tile memory: [`Assets::tiles`] on
    /// Mega Drive and PC (tiles follow in column-major order),
    /// [`Assets::sprite_tiles`] on Super Nintendo (rows are 16 tiles apart).
    pub tile: u16,
}

/// A sprite image: one or more animation frames of the same size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpriteImage {
    /// Width in pixels, a multiple of 8, at most 64.
    pub width: u8,
    /// Height in pixels, a multiple of 8, at most 64.
    pub height: u8,
    /// The palette (0..=3).
    pub palette: u8,
    /// The pieces of each frame. All frames have the same number of pieces
    /// with the same offsets and sizes; only `tile` differs.
    pub frames: Vec<Vec<Piece>>,
}

/// How many letters a font has: ASCII from the space on.
pub const LETTERS: usize = 96;

/// The most tiles letters can be drawn into: what the consoles send to video
/// memory in three vertical blanks.
pub const MAX_LETTER_TILES: u16 = 256;

/// What text with letters of their own width is drawn with. Empty in a program
/// that has none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lettering {
    /// The [`LETTERS`] as 32-byte tiles in the format of [`Assets::tiles`], each
    /// at the left edge of its tile. The first, the space, is nothing but
    /// paper: the colour that letters stand on.
    pub pictures: Vec<u8>,
    /// The first of the playfield tiles that letters are drawn into.
    pub first: u16,
    /// How many of those there are, at most [`MAX_LETTER_TILES`].
    pub tiles: u16,
}

/// How many lines a picture has, on every machine.
pub const LINES: usize = 224;

/// The most values in [`Assets::lines`]: 32 KiB, as for tables.
pub const MAX_LINES: usize = 16 * 1024;

/// All graphics of a program, in the target's native formats.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Assets {
    /// 32-byte tiles loaded at tile number 0 of the playfields. Tile 0 is
    /// blank. Mega Drive and PC: packed 4 bits per pixel, high nibble left, and
    /// sprite tiles are here too. Super Nintendo: planar 4bpp.
    pub tiles: Vec<u8>,
    /// Super Nintendo sprite tiles (planar 4bpp); empty elsewhere.
    pub sprite_tiles: Vec<u8>,
    /// Four palettes of 16 colours, native encoding. Entry 0 of each palette
    /// is transparent; entry 0 of the first is the backdrop.
    pub palette: Vec<u16>,
    /// The sprite images, in `HalOp::Sprite` numbering.
    pub sprites: Vec<SpriteImage>,
    /// Letters for [`HalOp::DrawLetter`](crate::HalOp::DrawLetter).
    pub lettering: Lettering,
    /// The values [`HalOp::Lines`](crate::HalOp::Lines) copies: colours in
    /// native encoding and distances in pixels, at most [`MAX_LINES`]. They
    /// begin with [`LINES`] zeros, so that lines of one value are a run like any
    /// other, which the consoles have a short way for. Empty in a program
    /// without that operation.
    pub lines: Vec<u16>,
}

impl Assets {
    /// Whether [`Assets::lines`] is as it says there.
    pub fn has_valid_lines(&self) -> bool {
        let zeros = self.lines.iter().take_while(|value| **value == 0).count();
        self.lines.is_empty() || self.lines.len() <= MAX_LINES && zeros >= LINES
    }
}
