//! The software picture: the playfields, sprites and palette the program
//! writes, and how they are drawn.

mod lines;
mod rooms;
mod spotlight;
mod still;

use rivet_mir::assets::{Assets, Lettering, Piece, Still};
use rivet_mir::{PC_LETTER_CELLS, Target};

use crate::canvas::Bitmap;
use crate::image::{TILE_BYTES, VIDEO_TILES};
use lines::LineTable;
use rooms::Rooms;
use spotlight::Spotlight;
pub(crate) use spotlight::{Span, WINDOWS};

const WIDTH: i32 = Target::Pc.screen().0 as i32;
const HEIGHT: i32 = Target::Pc.screen().1 as i32;
const PIXELS: usize = (WIDTH * HEIGHT) as usize;
const MAP_WIDTH: i32 = 64;
const MAP_HEIGHT: i32 = 32;
const MAP_CELLS: usize = (MAP_WIDTH * MAP_HEIGHT) as usize;
/// The most sprite pieces shown in a frame.
const MAX_PIECES: usize = 80;

/// The channels of `HalOp::Lines`.
pub(crate) const CHANNELS: usize = 3;
const BACKDROP_LINES: usize = 0;
/// The channel of the back layer; the front one's follows.
const SCROLL_LINES: usize = 1;

const BACK: usize = 0;
const FRONT: usize = 1;

const CELL_PALETTE_SHIFT: u16 = 10;

/// How a sprite is drawn.
#[derive(Clone, Copy)]
pub(crate) struct Look {
    pub flip_x: bool,
    pub flip_y: bool,
    /// In front of cells with the over-sprites bit.
    pub over: bool,
}

/// A sprite piece on screen.
#[derive(Clone, Copy)]
struct Placed {
    x: i32,
    y: i32,
    piece: Piece,
    palette: u8,
    look: Look,
}

pub(crate) struct Video {
    /// The bitmap programs draw into.
    pub canvas: Bitmap,
    /// What is in tile memory, 32 bytes each, with the letters drawn since.
    tiles: Vec<u8>,
    /// The back and front maps.
    maps: [Vec<u16>; 2],
    scroll: [(i32, i32); 2],
    /// By channel of `HalOp::Lines`: the backdrop, and the x of `scroll` of the
    /// back and front layers.
    lines: [LineTable; CHANNELS],
    pub spotlight: Spotlight,
    palette: [u16; Target::Pc.colors()],
    /// The palette of the cells with letters.
    letter_palette: u8,
    /// Brightness, 0..=15.
    fade: u8,
    sprites: Vec<Placed>,
    /// Which frames of streamed images are in video memory.
    rooms: Rooms,
    /// The picture that is shown in place of playfields and sprites.
    still: Option<Still>,
    /// The picture as palette entries.
    indices: Vec<u8>,
    /// The pixels of `indices` where a sprite is in front of all cells, and 0 elsewhere.
    /// Empty until a program has such a sprite.
    over_cells: Vec<u8>,
    rgba: Vec<u8>,
}

impl Video {
    /// The state at power on: empty maps, the program's palette, full
    /// brightness.
    pub(crate) fn new(assets: &Assets) -> Video {
        let mut video = Video {
            canvas: Bitmap::new(assets.canvas),
            tiles: Vec::new(),
            maps: [vec![0; MAP_CELLS], vec![0; MAP_CELLS]],
            scroll: [(0, 0); 2],
            lines: [const { LineTable::new() }; CHANNELS],
            spotlight: Spotlight::new(),
            palette: [0; Target::Pc.colors()],
            letter_palette: assets.lettering.palette,
            fade: 15,
            sprites: Vec::with_capacity(MAX_PIECES),
            rooms: Rooms::new(assets),
            still: None,
            indices: vec![0; PIXELS],
            over_cells: Vec::new(),
            rgba: vec![0; PIXELS * 4],
        };
        video.load_stage(assets, 0);
        video.render();
        video
    }

    /// Puts the tiles and colours of a stage in video memory. What the stage
    /// does not load keeps what was there, as on the consoles.
    pub(crate) fn load_stage(&mut self, assets: &Assets, number: usize) {
        self.palette.fill(0);
        self.rooms.load_stage(assets, number);
        let Some(stage) = assets.stages.get(number) else {
            // A program without stages has everything in video memory.
            self.tiles.clone_from(&assets.tiles);
            // Tiles for frames and for letters are empty at first.
            let least = if assets.has_all_tiles() {
                0
            } else {
                VIDEO_TILES * TILE_BYTES
            };
            self.tiles.resize(assets.tiles.len().max(least), 0);
            self.set_palette(&assets.palette);
            return;
        };
        self.tiles.resize(VIDEO_TILES * TILE_BYTES, 0);
        for load in &stage.tiles {
            let bytes = |first: u16| usize::from(first) * TILE_BYTES;
            let source = &assets.tiles[bytes(load.from)..][..bytes(load.count)];
            self.tiles[bytes(load.to)..][..source.len()].copy_from_slice(source);
        }
        self.set_palette(&stage.palette);
        self.still.clone_from(&stage.still);
    }

    fn set_palette(&mut self, colors: &[u16]) {
        for (entry, &color) in self.palette.iter_mut().zip(colors) {
            *entry = color;
        }
    }

    pub(crate) fn picture(&self) -> &[u8] {
        &self.rgba
    }

    /// The map index of a cell; coordinates wrap.
    fn cell_index(x: u16, y: u16) -> usize {
        usize::from(y % MAP_HEIGHT as u16) * MAP_WIDTH as usize + usize::from(x % MAP_WIDTH as u16)
    }

    pub(crate) fn set_cell(&mut self, layer: usize, x: u16, y: u16, cell: u16) {
        self.maps[layer][Self::cell_index(x, y)] = cell;
    }

    pub(crate) fn cell(&self, layer: usize, x: u16, y: u16) -> u16 {
        self.maps[layer][Self::cell_index(x, y)]
    }

    pub(crate) fn set_scroll(&mut self, layer: usize, x: i32, y: i32) {
        self.scroll[layer] = (x, y);
    }

    pub(crate) fn lines(&mut self, channel: usize) -> &mut LineTable {
        &mut self.lines[channel]
    }

    /// Checks that the frame gave a channel or a window all its lines or none, or says
    /// where it did not.
    pub(crate) fn finish_lines(&mut self) -> Result<(), String> {
        for (channel, lines) in self.lines.iter_mut().enumerate() {
            lines
                .finish()
                .map_err(|line| format!("the frame left out line {line} of channel {channel}"))?;
        }
        self.spotlight.finish()
    }

    /// Changes a colour, but not of the text below a picture, or of what is behind it.
    pub(crate) fn set_color(&mut self, index: usize, color: u16) {
        if self.still.is_none() {
            self.palette[index] = color;
        }
    }

    pub(crate) fn set_fade(&mut self, level: u8) {
        self.fade = level.min(30);
    }

    /// Adds the pieces of one sprite frame to the sprite list, or says why it
    /// cannot: there is no such image or frame, or no room for it.
    pub(crate) fn add_sprite(
        &mut self,
        assets: &Assets,
        image: usize,
        frame: usize,
        (x, y): (i32, i32),
        look: Look,
    ) -> Result<(), String> {
        let missing = || format!("sprite {image} has no frame {frame}");
        let sprite = assets.sprites.get(image).ok_or_else(missing)?;
        let frame = match self.rooms.of(image) {
            None => frame,
            Some(at) => {
                let frames = &assets.streams[at].frames;
                let &source = frames.get(frame).ok_or_else(missing)?;
                let (w, h) = (i32::from(sprite.width), i32::from(sprite.height));
                if x >= WIDTH || y >= HEIGHT || x + w <= 0 || y + h <= 0 {
                    return Ok(());
                }
                match self.rooms.show(at, source, assets, &mut self.tiles)? {
                    Some(room) => room,
                    None => return Ok(()),
                }
            }
        };
        let pieces = sprite.frames.get(frame).ok_or_else(missing)?;
        for &piece in pieces {
            let (w, h) = (i32::from(piece.w) * 8, i32::from(piece.h) * 8);
            let mut dx = i32::from(piece.dx);
            let mut dy = i32::from(piece.dy);
            if look.flip_x {
                dx = i32::from(sprite.width) - dx - w;
            }
            if look.flip_y {
                dy = i32::from(sprite.height) - dy - h;
            }
            let (x, y) = (x + dx, y + dy);
            let visible = x < WIDTH && y < HEIGHT && x + w > 0 && y + h > 0;
            if visible && self.sprites.len() < MAX_PIECES {
                self.sprites.push(Placed {
                    x,
                    y,
                    piece,
                    palette: sprite.palette,
                    look,
                });
            }
        }
        Ok(())
    }

    /// What happens between two pictures: a new canvas is copied to the tiles
    /// that are not on the screen, and the next picture shows them.
    pub(crate) fn send_canvas(&mut self) {
        let Some(shown) = self.canvas.send(&mut self.tiles) else {
            return;
        };
        for (at, tile) in (0..).zip(shown.tiles) {
            let (x, y) = (at % shown.width, at / shown.width);
            let cell = Target::Pc.cell(tile, shown.palette);
            let (x, y) = (shown.x.wrapping_add(x), shown.y.wrapping_add(y));
            self.set_cell(shown.layer, x, y, cell);
        }
    }

    pub(crate) fn clear_sprites(&mut self) {
        self.sprites.clear();
        self.rooms.end_frame();
    }

    /// Draws a letter into one of the tiles for them, `offset` pixels (-7..=7)
    /// from its left edge. What is left of the letter stays, and what is right
    /// of it becomes paper.
    pub(crate) fn draw_letter(
        &mut self,
        letters: &Lettering,
        tile: usize,
        letter: usize,
        offset: i32,
    ) {
        let start = (usize::from(letters.first) + tile) * TILE_BYTES;
        let to = self.tiles[start..][..TILE_BYTES].as_chunks_mut::<4>().0;
        let from = letters.pictures[letter * TILE_BYTES..].as_chunks::<4>().0;
        let paper = letters.pictures.as_chunks::<4>().0[0];
        // A row is 8 pixels of 4 bits, the leftmost in the highest.
        let shift = 4 * offset.unsigned_abs();
        for (to, from) in to.iter_mut().zip(from) {
            let row = u32::from_be_bytes(*from);
            let row = if offset < 0 {
                row << shift | u32::from_be_bytes(paper) & !(u32::MAX << shift)
            } else {
                row >> shift | u32::from_be_bytes(*to) & !(u32::MAX >> shift)
            };
            *to = row.to_be_bytes();
        }
    }

    /// Draws the picture from the bottom layer to the top one.
    pub(crate) fn render(&mut self) {
        if let Some(still) = self.still.take() {
            self.render_still(&still);
            self.still = Some(still);
            return;
        }
        self.indices.fill(0);
        self.draw_layer(BACK, false);
        self.draw_layer(FRONT, false);
        self.draw_sprites();
        self.draw_layer(BACK, true);
        self.draw_layer(FRONT, true);
        self.draw_over_cells();
        self.color();
    }

    /// Turns palette entries into colours. Only the backdrop is entry 0.
    fn color(&mut self) {
        let mut colors = self.palette.map(|color| rgba(color, self.fade));
        let mut dim = self.palette.map(|color| rgba(halved(color), self.fade));
        let pixels = self.rgba.as_chunks_mut::<4>().0;
        let rows = pixels.as_chunks_mut::<{ WIDTH as usize }>().0;
        let indices = self.indices.as_chunks::<{ WIDTH as usize }>().0;
        for (y, (row, indices)) in rows.iter_mut().zip(indices).enumerate() {
            if let Some(color) = self.lines[BACKDROP_LINES].get(y) {
                colors[0] = rgba(color, self.fade);
                dim[0] = rgba(halved(color), self.fade);
            }
            for (pixel, &index) in row.iter_mut().zip(indices) {
                *pixel = colors[usize::from(index)];
            }
            // Light that is added to everything leaves nothing half as bright.
            if self.fade > 15 {
                continue;
            }
            for part in self.spotlight.dim(y) {
                for (pixel, &index) in row[part.clone()].iter_mut().zip(&indices[part]) {
                    *pixel = dim[usize::from(index)];
                }
            }
        }
    }

    /// Draws the cells of a layer that are, or are not, above sprites.
    fn draw_layer(&mut self, layer: usize, over_sprites: bool) {
        let map = &self.maps[layer];
        let (scroll_x, scroll_y) = self.scroll[layer];
        let lines = &self.lines[SCROLL_LINES + layer];
        let over_bit = Target::Pc.cell_over_sprites();
        let rows = self.indices.as_chunks_mut::<{ WIDTH as usize }>().0;
        for (y, row) in (0..).zip(rows) {
            // Both wrap at 512, so the sign of a line's value does not matter.
            let scroll_x = lines.get(y as usize).map_or(scroll_x, i32::from);
            let my = (y + scroll_y).rem_euclid(MAP_HEIGHT * 8);
            let seen = self.spotlight.shows(y as usize, layer == FRONT);
            for (x, out) in (seen.start as i32..).zip(&mut row[seen]) {
                let mx = (x + scroll_x).rem_euclid(MAP_WIDTH * 8);
                let cell = map[((my / 8) * MAP_WIDTH + mx / 8) as usize];
                if (cell & over_bit != 0) != over_sprites {
                    continue;
                }
                match cell_pixel(&self.tiles, self.letter_palette, cell, mx % 8, my % 8) {
                    0 => {}
                    color => *out = color,
                }
            }
        }
    }

    /// Draws the sprite list back to front, so that earlier sprites win. As on the consoles
    /// that is also so where only the later one is over cells: what shows there is the
    /// earlier one, or a cell that is over it.
    fn draw_sprites(&mut self) {
        self.over_cells.fill(0);
        if self.sprites.iter().any(|sprite| sprite.look.over) {
            self.over_cells.resize(PIXELS, 0);
        }
        for sprite in self.sprites.iter().rev() {
            let piece = sprite.piece;
            let (w, h) = (i32::from(piece.w) * 8, i32::from(piece.h) * 8);
            for y in sprite.y.max(0)..(sprite.y + h).min(HEIGHT) {
                let row = y - sprite.y;
                let row = if sprite.look.flip_y { h - 1 - row } else { row };
                let seen = self.spotlight.shows(y as usize, false);
                for x in sprite.x.max(seen.start as i32)..(sprite.x + w).min(seen.end as i32) {
                    let col = x - sprite.x;
                    let col = if sprite.look.flip_x { w - 1 - col } else { col };
                    // Sprite tiles run down each column, then across.
                    let tile = i32::from(piece.tile) + col / 8 * i32::from(piece.h) + row / 8;
                    let color = tile_pixel(&self.tiles, tile as usize, col % 8, row % 8);
                    if color != 0 {
                        let at = (y * WIDTH + x) as usize;
                        let color = sprite.palette * 16 + color;
                        self.indices[at] = color;
                        if let Some(over) = self.over_cells.get_mut(at) {
                            *over = if sprite.look.over { color } else { 0 };
                        }
                    }
                }
            }
        }
    }

    /// Puts the sprites that are over cells back in front of them.
    fn draw_over_cells(&mut self) {
        for (pixel, &over) in self.indices.iter_mut().zip(&self.over_cells) {
            if over != 0 {
                *pixel = over;
            }
        }
    }
}

/// The tile a cell shows, as `Target::cell` puts it there.
fn cell_tile(cell: u16) -> usize {
    let is_letter = cell_palette(cell) == PC_LETTER_CELLS;
    usize::from(cell & 0x3FF | u16::from(is_letter) << 10)
}

fn cell_palette(cell: u16) -> u16 {
    cell >> CELL_PALETTE_SHIFT & 7
}

/// The palette entry at (`x`, `y`) of a cell, or 0 where it can be seen through. Letters
/// have the palette `letters`.
fn cell_pixel(tiles: &[u8], letters: u8, cell: u16, x: i32, y: i32) -> u8 {
    let flipped = |v: i32, bit: u16| if cell & bit != 0 { 7 - v } else { v };
    let x = flipped(x, Target::Pc.cell_flip_x());
    let y = flipped(y, Target::Pc.cell_flip_y());
    let palette = match cell_palette(cell) {
        PC_LETTER_CELLS => letters,
        palette => palette as u8,
    };
    match tile_pixel(tiles, cell_tile(cell), x, y) {
        0 => 0,
        color => palette * 16 + color,
    }
}

/// The colour number at (`x`, `y`) of a packed 4bpp tile; tiles that were not
/// loaded are blank.
fn tile_pixel(tiles: &[u8], tile: usize, x: i32, y: i32) -> u8 {
    let offset = tile * TILE_BYTES + (y * 4 + x / 2) as usize;
    let byte = tiles.get(offset).copied().unwrap_or(0);
    if x % 2 == 0 { byte >> 4 } else { byte & 15 }
}

/// Half of each part of such a colour, as a Super Nintendo has it.
fn halved(color: u16) -> u16 {
    color >> 1 & 0x3DEF
}

/// A `0BBBBBGGGGGRRRRR` colour at a brightness, as RGBA bytes. Levels above 15 add light.
pub(crate) fn rgba(color: u16, fade: u8) -> [u8; 4] {
    let channel = |shift: u16| {
        let five = color >> shift & 31;
        (five << 3 | five >> 2) as u8
    };
    faded([channel(0), channel(5), channel(10)], fade)
}

/// Red, green and blue at a brightness, as RGBA bytes.
fn faded(color: [u8; 3], fade: u8) -> [u8; 4] {
    let [r, g, b] = color.map(|part| {
        let dimmed = u32::from(part) * u32::from(fade.min(15)) / 15;
        (dimmed + 255 * u32::from(fade.saturating_sub(15)) / 15).min(255) as u8
    });
    [r, g, b, 255]
}
