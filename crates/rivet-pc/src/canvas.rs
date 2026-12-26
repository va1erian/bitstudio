//! The bitmap a program draws into, and how it gets to the screen.

use std::ops::Range;

use rivet_mir::assets::Canvas;

use crate::image::TILE_BYTES;

/// Where the program wants its next picture: a layer and a cell of it.
type Corner = (usize, u16, u16);

/// The tiles that show a picture, and where.
pub(crate) struct Shown {
    pub layer: usize,
    pub x: u16,
    pub y: u16,
    /// Cells in a row.
    pub width: u16,
    pub tiles: Range<u16>,
    pub palette: u16,
}

pub(crate) struct Bitmap {
    canvas: Canvas,
    /// The palette entry of every pixel, row by row.
    pixels: Vec<u8>,
    /// For each row, where the shape being given begins and ends.
    sides: Vec<[i16; 2]>,
    /// The rows of that shape.
    rows: Range<usize>,
    waiting: Option<Corner>,
    /// Which set of tiles gets the next picture.
    set: u16,
}

impl Bitmap {
    pub fn new(canvas: Canvas) -> Bitmap {
        let height = usize::from(canvas.height) * 8;
        Bitmap {
            canvas,
            pixels: vec![0; usize::from(canvas.width) * 8 * height],
            sides: vec![[0; 2]; height],
            rows: height..0,
            waiting: None,
            set: 0,
        }
    }

    pub fn clear(&mut self) {
        self.pixels.fill(0);
    }

    /// Adds a side of the shape. A row ends where the side is at the middle of
    /// its height, rounded; the consoles compute exactly the same.
    pub fn edge(&mut self, [from, to]: [(i32, i32); 2]) -> Result<(), String> {
        let height = self.sides.len() as i32;
        if ![from.1, to.1].iter().all(|y| (0..=height).contains(y)) {
            return Err("the side of a shape goes over the edge of the canvas".into());
        }
        let (side, (x0, y0), (x1, y1)) = if from.1 < to.1 {
            (1, from, to)
        } else {
            (0, to, from)
        };
        if y0 == y1 {
            return Ok(());
        }
        let across = i32::from((x1 as i16).wrapping_sub(x0 as i16));
        let size = ((across.unsigned_abs() << 16) / (y1 - y0) as u32) as i32;
        let slope = if across < 0 {
            size.wrapping_neg()
        } else {
            size
        };
        let mut x = (x0 << 16).wrapping_add(0x8000).wrapping_add(slope >> 1);
        let rows = y0 as usize..y1 as usize;
        for row in &mut self.sides[rows.clone()] {
            row[side] = (x >> 16) as i16;
            x = x.wrapping_add(slope);
        }
        self.rows = self.rows.start.min(rows.start)..self.rows.end.max(rows.end);
        Ok(())
    }

    pub fn fill(&mut self, color: u8) {
        self.shape(|pixels| pixels.fill(color));
    }

    /// Changes these bits of every pixel in the shape.
    pub fn flip(&mut self, bits: u8) {
        self.shape(|pixels| pixels.iter_mut().for_each(|p| *p ^= bits));
    }

    /// Changes the shape whose sides were given, a row at a time.
    fn shape(&mut self, change: impl Fn(&mut [u8])) {
        let width = usize::from(self.canvas.width) * 8;
        let end = width as i16;
        for row in self.rows.clone() {
            let [left, right] = self.sides[row].map(|x| x.clamp(0, end) as usize);
            if left < right {
                change(&mut self.pixels[row * width..][left..right]);
            }
        }
        self.rows = self.sides.len()..0;
    }

    pub fn show(&mut self, layer: usize, x: u16, y: u16) {
        self.waiting = Some((layer, x, y));
    }

    /// Whether a picture still has to be sent.
    pub fn left(&self) -> i32 {
        self.waiting.is_some().into()
    }

    /// Copies the picture, if one waits, to its tiles in video memory.
    pub fn send(&mut self, memory: &mut [u8]) -> Option<Shown> {
        let (layer, x, y) = self.waiting.take()?;
        let Canvas { width, palette, .. } = self.canvas;
        let count = self.canvas.tiles();
        let first = self.canvas.first + self.set * count;
        self.set ^= 1;
        let start = usize::from(first) * TILE_BYTES;
        let columns = usize::from(width);
        let rows = memory[start..].as_chunks_mut::<4>().0;
        for (at, eight) in self.pixels.as_chunks::<8>().0.iter().enumerate() {
            let (line, column) = (at / columns, at % columns);
            let tile = line / 8 * columns + column;
            // Two pixels a byte, the left one in the high half.
            let row = eight.iter().fold(0, |row, &p| row << 4 | u32::from(p));
            rows[tile * 8 + line % 8] = row.to_be_bytes();
        }
        Some(Shown {
            layer,
            x,
            y,
            width,
            tiles: first..first + count,
            palette,
        })
    }
}
