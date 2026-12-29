//! A picture with as many colours as the machine can show, which a program writes as
//! `picture("dawn.png")`.

use crate::Target;

/// The word of a Super Nintendo's video memory where the map of a
/// picture is: that of the back layer, which is not seen beside one.
pub const SNES_STILL_MAP: u16 = 0x4800;

/// What a stage shows in place of playfields and sprites.
///
/// It has the whole width of the screen, from the top. In the rows below it, the front
/// layer is seen, not scrolled and over the first colour of the stage, which is black.
/// `Scroll`, `SetColor`, `Lines` and `Spotlight` change nothing meanwhile, but `Fade` does.
///
/// - **Mega Drive:** the loads have the tiles and the map of the back plane, where a
///   cell without priority is in shadow, and a list of sprites, which darken and light up
///   single pixels.
/// - **Super Nintendo:** the loads have tiles of 8 bits a pixel and a map of 32x32 cells
///   at [`SNES_STILL_MAP`], for BG1 in mode 3.
/// - **PC:** there are no loads, but `pixels`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Still {
    /// How many rows of 8 lines it has.
    pub rows: u8,
    /// On a Super Nintendo, all 256 colours, native encoding. Empty elsewhere.
    pub colors: Vec<u16>,
    /// On a PC, the red, green and blue of each pixel, row by row. Empty elsewhere.
    pub pixels: Vec<u8>,
}

impl Still {
    /// The rows of the whole screen.
    pub const ALL_ROWS: u8 = 28;
    /// The most rows of one that leaves room for text below it. A Super Nintendo's
    /// memory holds no more beside the text.
    pub const MOST_ROWS_OVER_TEXT: u8 = 23;

    /// Whether a picture can have that many rows, on every machine.
    pub const fn allows_rows(rows: u32) -> bool {
        rows == Still::ALL_ROWS as u32 || 1 <= rows && rows <= Still::MOST_ROWS_OVER_TEXT as u32
    }

    /// Whether there is nothing but the picture.
    pub const fn fills_screen(&self) -> bool {
        self.rows == Still::ALL_ROWS
    }

    /// Whether it is as it says there.
    pub fn is_valid(&self, target: Target) -> bool {
        let pixels = usize::from(target.screen().0) * 8 * usize::from(self.rows);
        let (colors, bytes) = match target {
            Target::Pc => (0, 3 * pixels),
            Target::Snes => (256, 0),
            _ => (0, 0),
        };
        Still::allows_rows(self.rows.into())
            && self.colors.len() == colors
            && self.pixels.len() == bytes
    }
}
