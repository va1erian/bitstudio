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
}
