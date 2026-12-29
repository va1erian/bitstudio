//! A picture that fills the screen, and the text below it.

use rivet_mir::assets::Still;

use super::{FRONT, MAP_WIDTH, Video, WIDTH, cell_pixel, faded, rgba};

impl Video {
    /// Draws `still`, and in the rows below it the front layer, where it is without a
    /// scroll, over the first colour.
    pub(super) fn render_still(&mut self, still: &Still) {
        let (pixels, below) = self.rgba.split_at_mut(still.pixels.len() / 3 * 4);
        let parts = still.pixels.as_chunks::<3>().0;
        for (pixel, &color) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(parts) {
            *pixel = faded(color, self.fade);
        }
        let colors = self.palette.map(|color| rgba(color, self.fade));
        let lines = below.as_chunks_mut::<4>().0.chunks_mut(WIDTH as usize);
        for (y, line) in (8 * i32::from(still.rows)..).zip(lines) {
            for (x, pixel) in (0..).zip(line) {
                let cell = self.maps[FRONT][(y / 8 * MAP_WIDTH + x / 8) as usize];
                *pixel = colors[usize::from(cell_pixel(
                    &self.tiles,
                    self.letter_palette,
                    cell,
                    x % 8,
                    y % 8,
                ))];
            }
        }
    }
}
