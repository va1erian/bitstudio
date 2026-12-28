//! Writing on a picture in the built-in font.

use rivet_assets::Picture;

/// Red, green and blue.
pub(super) type Color = [u8; 3];

pub(super) const WHITE: Color = [255; 3];

/// An RGBA picture to write on. What lies outside of it is left out.
pub(super) struct Canvas {
    pixels: Vec<u8>,
    width: usize,
    height: usize,
    font: Picture,
}

impl Canvas {
    pub(super) fn black(size: (u32, u32)) -> Canvas {
        let area = size.0 as usize * size.1 as usize;
        Canvas::over(size, [0, 0, 0, 255].repeat(area))
    }

    /// A canvas that holds `pixels` already, a picture of `size`.
    pub(super) fn over(size: (u32, u32), pixels: Vec<u8>) -> Canvas {
        Canvas {
            pixels,
            width: size.0 as usize,
            height: size.1 as usize,
            font: rivet_assets::font(),
        }
    }

    pub(super) fn into_pixels(self) -> Vec<u8> {
        self.pixels
    }

    /// Leaves one part in `parts` of the light of everything.
    pub(super) fn dim(&mut self, parts: u8) {
        for pixel in self.pixels.as_chunks_mut::<4>().0 {
            for channel in &mut pixel[..3] {
                *channel /= parts;
            }
        }
    }

    pub(super) fn fill(&mut self, at: (usize, usize), size: (usize, usize), color: Color) {
        for y in at.1..at.1 + size.1 {
            for x in at.0..at.0 + size.0 {
                self.set(x, y, color);
            }
        }
    }

    /// Writes one line from `at`, 8 pixels a character, whose white is `color`.
    pub(super) fn write(&mut self, at: (usize, usize), text: &str, color: Color) {
        for (column, c) in text.chars().enumerate() {
            self.letter((at.0 + column * 8, at.1), c, color);
        }
    }

    fn letter(&mut self, (left, top): (usize, usize), c: char, color: Color) {
        // Characters outside the font show as `?`.
        let shown = u8::try_from(c)
            .ok()
            .filter(|c| c.is_ascii_graphic() || *c == b' ')
            .unwrap_or(b'?');
        let tile = usize::from(shown - b' ');
        for y in 0..8 {
            for x in 0..8 {
                let source = (tile / 16 * 8 + y) * self.font.width as usize + tile % 16 * 8 + x;
                let Some(&[red, green, blue, alpha]) = self.font.pixels.get(source) else {
                    continue;
                };
                if alpha > 0 {
                    let ink = [(red, 0), (green, 1), (blue, 2)];
                    let tinted =
                        ink.map(|(ink, i)| (u16::from(ink) * u16::from(color[i]) / 255) as u8);
                    self.set(left + x, top + y, tinted);
                }
            }
        }
    }

    fn set(&mut self, x: usize, y: usize, [red, green, blue]: Color) {
        if x < self.width && y < self.height {
            let at = (y * self.width + x) * 4;
            self.pixels[at..at + 4].copy_from_slice(&[red, green, blue, 255]);
        }
    }
}
