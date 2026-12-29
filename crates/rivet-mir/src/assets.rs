//! Graphics converted for a target, and its instruments.

mod still;

use crate::Target;
use crate::census::Census;
use crate::instruments::{NoteRange, Timbre};
use crate::score::Score;
use crate::space::Space;
use crate::{Table, TableId};

pub use still::{SNES_STILL_MAP, Still};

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
    /// Number of the first tile in video memory: that of the playfields on
    /// Mega Drive and PC (tiles follow in column-major order), that of the
    /// sprites on Super Nintendo (rows are 16 tiles apart).
    pub tile: u16,
}

/// A sprite image: one or more animation frames of the same size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpriteImage {
    /// Width in pixels, a multiple of 8, at most 64.
    pub width: u8,
    /// Height in pixels, a multiple of 8, at most 64.
    pub height: u8,
    /// The palette, of [`Target::sprite_palettes`](crate::Target::sprite_palettes).
    pub palette: u8,
    /// The pieces of each frame. All frames have the same number of pieces
    /// with the same offsets and sizes; only `tile` differs. An image with a
    /// [`Stream`] has here, in place of its frames, the rooms for them.
    pub frames: Vec<Vec<Piece>>,
}

impl SpriteImage {
    /// The tiles of a frame.
    pub fn tiles(&self) -> usize {
        usize::from(self.width / 8) * usize::from(self.height / 8)
    }

    /// Behind the last tile of a room, if its pieces lie as a [`Stream`] says.
    fn room_end(&self, pieces: &[Piece], target: Target) -> Option<usize> {
        let first = usize::from(pieces.first()?.tile);
        let mut next = first;
        for piece in pieces {
            let (x, y) = (usize::from(piece.dx / 8), usize::from(piece.dy / 8));
            let expected = match target {
                Target::Snes => first + x + 16 * y,
                _ => next,
            };
            if usize::from(piece.tile) != expected {
                return None;
            }
            next += usize::from(piece.w) * usize::from(piece.h);
        }
        let end = match target {
            Target::Snes => {
                let (width, height) = (usize::from(self.width / 8), usize::from(self.height / 8));
                first + 16 * (height - 1) + width
            }
            _ => next,
        };
        (next - first == self.tiles()).then_some(end)
    }
}

/// Says of a sprite image that not all its frames are in video memory, only as many
/// as it has rooms. A frame that is drawn gets a room, and is sent there in the blank
/// before it is first seen.
///
/// The tiles of a room are at most 64, and in video memory they are where the first
/// piece begins: one after the other, as in [`Assets::streamed`], but on Super
/// Nintendo a rectangle as wide as the image, whose rows are 16 tiles apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    /// The number of the image.
    pub image: u8,
    /// Its name in the program, for messages.
    pub name: String,
    /// For each frame its first tile in [`Assets::streamed`]. Frames that look the
    /// same have the same.
    pub frames: Vec<u16>,
    /// The stages in which it has its rooms, a bit each. In others it is not drawn, as
    /// they have something else there.
    pub stages: u128,
}

/// Tiles copied from the program to video memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Load {
    /// The first tile in [`Assets::tiles`] or [`Assets::sprite_tiles`].
    pub from: u16,
    /// The tile number it gets in video memory.
    pub to: u16,
    /// How many tiles, all of them consecutive.
    pub count: u16,
}

/// The graphics that are in video memory together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stage {
    /// The colours, as [`Assets::palette`] describes them.
    pub palette: Vec<u16>,
    /// What is loaded from [`Assets::tiles`]. Never tile 0, which stays blank.
    pub tiles: Vec<Load>,
    /// What is loaded from [`Assets::sprite_tiles`].
    pub sprite_tiles: Vec<Load>,
    /// A picture that is all there is to see but for the text below it. Then `tiles` may go
    /// anywhere in a console's video memory, as they are all that the picture consists of
    /// there.
    pub still: Option<Still>,
}

/// How many letters a font has: ASCII from the space on.
pub const LETTERS: usize = 96;

/// The most tiles letters can be drawn into: what the consoles send to video
/// memory in three vertical blanks.
pub const MAX_LETTER_TILES: u16 = 256;

/// The tiles of the PC's video memory: 1024 that playfields show, as many for sprites, and
/// those for letters.
pub const PC_TILES: usize = 2 * 1024 + MAX_LETTER_TILES as usize;

/// The tiles of the layer that the Super Nintendo has for letters. The first is blank.
pub const LETTER_LAYER_TILES: u16 = 256;

/// The first palette of the pictures on a Super Nintendo whose letters have a layer of
/// their own: that one can only use those before.
pub const LETTER_LAYER_PALETTE: u16 = 1;

/// What text with letters of their own width is drawn with. Empty in a program
/// that has none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lettering {
    /// The [`LETTERS`] as 32-byte tiles in the format of [`Assets::tiles`], each
    /// at the left edge of its tile, and then what hangs below the line of those
    /// that have such a tail, at most as many again. The first, the space, is nothing but
    /// paper: the colour that letters stand on. With a `layer`, 16 bytes each: planar 2bpp.
    pub pictures: Vec<u8>,
    /// The palette with their colours.
    pub palette: u8,
    /// The first of the playfield tiles that letters are drawn into.
    pub first: u16,
    /// How many of those there are, at most [`MAX_LETTER_TILES`].
    pub tiles: u16,
    /// On a Super Nintendo that shows letters in a layer of their own, which has its own
    /// tiles: the entries of [`Assets::palette`] with their colours 1 to 3. The palettes
    /// of all other cells then begin at [`LETTER_LAYER_PALETTE`], which tells them from
    /// those of letters.
    pub layer: Option<[u8; 3]>,
    /// The stage that leaves the fewest of them to letters, in a program with
    /// stages. It is for people: a built game does not carry it.
    pub tightest: Option<Tightest>,
}

/// The room for letters in the stage that has the least of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tightest {
    /// The name the program gives the stage.
    pub stage: String,
    /// The tiles that its pictures leave for letters.
    pub tiles: u16,
}

/// A bitmap that programs draw into. It is drawn in work RAM and shown by
/// playfield tiles, of which there are two sets: one is on the screen while the
/// other receives the next picture. All 0 in a program that has none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Canvas {
    /// Width in tiles, at most [`Canvas::MAX_WIDTH`].
    pub width: u16,
    /// Height in tiles, at most [`Canvas::MAX_HEIGHT`].
    pub height: u16,
    /// The first playfield tile of the first set, which goes row by row; the
    /// second set follows.
    pub first: u16,
    /// The palette of its colours, of [`Target::cell_palettes`](crate::Target::cell_palettes).
    pub palette: u16,
}

impl Canvas {
    /// The width of the narrowest screen, in tiles.
    pub const MAX_WIDTH: u16 = 32;
    /// The height of the screen, in tiles.
    pub const MAX_HEIGHT: u16 = 28;
    /// The palettes of the machine that has the most.
    const MOST_PALETTES: u16 = crate::Target::Pc.cell_palettes().end as u16;

    /// The tiles of one set.
    pub const fn tiles(self) -> u16 {
        self.width * self.height
    }

    /// Whether it is empty, or of a valid size with both sets of tiles among
    /// the first `tiles`.
    pub const fn fits(self, tiles: usize) -> bool {
        self.width <= Canvas::MAX_WIDTH
            && self.height <= Canvas::MAX_HEIGHT
            && (self.width == 0) == (self.height == 0)
            && self.palette < Canvas::MOST_PALETTES
            && self.first as usize + 2 * self.tiles() as usize <= tiles
    }
}

/// How many lines a picture has, on every machine.
pub const LINES: usize = 224;

/// The most values in [`Assets::lines`]: 32 KiB, as for tables.
pub const MAX_LINES: usize = 16 * 1024;

/// The tables that [`HalOp::MapLine`](crate::HalOp::MapLine) reads maps from. Each pool
/// of numbers goes on over several tables: position `n` is number `n % ENTRIES` of table
/// `n / ENTRIES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapTables {
    /// Where the blocks of the maps are in `blocks`.
    pub places: [TableId; MapTables::MOST],
    /// The cells of the different blocks, four each: two rows of two. `0xFFFF` is empty.
    pub blocks: [TableId; MapTables::MOST],
    /// The cells of paintings.
    pub cells: [TableId; MapTables::MOST],
}

impl MapTables {
    /// How many tables a pool may go over: together they hold what a `u16` can count.
    pub const MOST: usize = 4;
    /// How many numbers of a pool are in each of its tables.
    pub const ENTRIES: usize = 16 * 1024;

    /// All the tables.
    pub fn all_mut(&mut self) -> impl Iterator<Item = &mut TableId> {
        let pools = [&mut self.places, &mut self.blocks, &mut self.cells];
        pools.into_iter().flatten()
    }

    /// Those of a pool that have something in them: the ones after a full one.
    pub fn used<'t>(pool: &'t [TableId], tables: &[Table]) -> &'t [TableId] {
        let full = |id: &&TableId| tables[id.index()].data.len() >= MapTables::ENTRIES;
        let full = pool.iter().take_while(full).count();
        &pool[..(full + 1).min(pool.len())]
    }
}

/// All graphics and instruments of a program, in the target's native formats.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Assets {
    /// The stages, in `HalOp::Stage` numbering; the first is loaded at power
    /// on. A program that has none keeps all its graphics in video memory:
    /// `tiles`, `sprite_tiles` and `palette` are then loaded as they are.
    pub stages: Vec<Stage>,
    /// 32-byte tiles, loaded at tile number 0 of the playfields unless there
    /// are stages. Tile 0 is
    /// blank. Mega Drive and PC: packed 4 bits per pixel, high nibble left, and
    /// sprite tiles are here too. Super Nintendo: planar 4bpp.
    pub tiles: Vec<u8>,
    /// Whether a console keeps `tiles` packed in its cartridge ([`crate::pack`]). It is
    /// all the same what a program shows, but loading a stage takes longer.
    pub packed: bool,
    /// Super Nintendo sprite tiles (planar 4bpp); empty elsewhere.
    pub sprite_tiles: Vec<u8>,
    /// The frames of the images in `streams`, in the format of the other sprite tiles.
    /// The tiles of a frame go piece by piece, and on Super Nintendo row by row.
    pub streamed: Vec<u8>,
    /// The images whose frames are sent when they are drawn, by rising number.
    pub streams: Vec<Stream>,
    /// Palettes of 16 colours, native encoding: as many as
    /// [`Target::colors`](crate::Target::colors) says. Entry 0 of each palette
    /// is transparent; entry 0 of the first is the backdrop.
    pub palette: Vec<u16>,
    /// The sprite images, in `HalOp::Sprite` numbering.
    pub sprites: Vec<SpriteImage>,
    /// Letters for [`HalOp::DrawLetter`](crate::HalOp::DrawLetter).
    pub lettering: Lettering,
    /// What the canvas operations of [`HalOp`](crate::HalOp) draw into.
    pub canvas: Canvas,
    /// The instruments, in [`HalOp::Voice`](crate::HalOp::Voice) numbering.
    pub instruments: Vec<Timbre>,
    /// The notes each of them is struck at, if any, for the recordings of the
    /// consoles; empty elsewhere.
    pub ranges: Vec<Option<NoteRange>>,
    /// What [`HalOp::Effect`](crate::HalOp::Effect) and
    /// [`HalOp::Song`](crate::HalOp::Song) play; empty where the program plays its
    /// notes itself.
    pub score: Score,
    /// The values [`HalOp::Lines`](crate::HalOp::Lines) copies: colours in
    /// native encoding and distances in pixels, at most [`MAX_LINES`]; and the widths
    /// for [`HalOp::Spans`](crate::HalOp::Spans). They
    /// begin with [`LINES`] zeros, so that lines of one value are a run like any
    /// other, which the consoles have a short way for. Empty in a program
    /// without these operations.
    pub lines: Vec<u16>,
    /// Where the maps are, in a program with
    /// [`HalOp::MapLine`](crate::HalOp::MapLine).
    pub maps: Option<MapTables>,
    /// What the consoles' video memory is taken by, for people; empty on PC.
    pub census: Census,
    /// What a 3D project has. It has nothing else here, and only it has this.
    pub space: Space,
}

/// Letters for [`HalOp::Letter`](crate::HalOp::Letter).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Glyphs {
    /// The [`LETTERS`], 8x8 pixels each: two pixels a byte, the left one in the low
    /// bits, as the PlayStation has them.
    pub pictures: Vec<u8>,
    /// The 16 colours, native encoding. Entry 0 is transparent.
    pub palette: Vec<u16>,
}

impl Assets {
    /// Whether [`Assets::lines`] is as it says there.
    pub fn has_valid_lines(&self) -> bool {
        let zeros = self.lines.iter().take_while(|value| **value == 0).count();
        self.lines.is_empty() || self.lines.len() <= MAX_LINES && zeros >= LINES
    }
}

impl Assets {
    /// Whether [`Assets::tiles`] has all of video memory, in a program without stages.
    /// Rooms for frames and tiles for letters are empty at first, so it need not reach
    /// that far.
    pub fn has_all_tiles(&self) -> bool {
        self.streams.is_empty() && self.lettering.tiles == 0
    }

    /// The images with a [`Stream`] whose rooms are in stage `number`, or in the one
    /// that holds everything.
    pub fn streams_in(&self, number: usize) -> impl Iterator<Item = &SpriteImage> {
        let there = self
            .streams
            .iter()
            .filter(move |s| s.stages >> number & 1 == 1);
        there.filter_map(|s| self.sprites.get(usize::from(s.image)))
    }

    /// Whether every [`Stream`] is as it says there, with its rooms among the first
    /// `capacity` tiles.
    pub fn has_valid_streams(&self, target: Target, capacity: usize) -> bool {
        let rising = self.streams.windows(2).all(|s| s[0].image < s[1].image);
        let fits = |stream: &Stream| {
            let Some(image) = self.sprites.get(usize::from(stream.image)) else {
                return false;
            };
            let sides = [image.width, image.height];
            let whole = |side: u8| (8..=64).contains(&side) && side.is_multiple_of(8);
            let tiles = image.tiles();
            let there = |&first: &u16| (usize::from(first) + tiles) * 32 <= self.streamed.len();
            let room = |room: &Vec<Piece>| {
                let end = image.room_end(room, target);
                end.is_some_and(|end| end <= capacity)
            };
            sides.into_iter().all(whole)
                && (1..=256).contains(&stream.frames.len())
                && stream.frames.iter().all(there)
                && (1..=256).contains(&image.frames.len())
                && image.frames.iter().all(room)
        };
        rising && self.streams.iter().all(fits)
    }

    /// The most stages: `HalOp::Stage` numbers them, and the packer keeps
    /// sets of them in 128 bits.
    pub const MAX_STAGES: usize = 128;

    /// The stages a runtime loads: the program's own, or the one that holds
    /// everything.
    pub fn loaded_stages(&self) -> Vec<Stage> {
        if !self.stages.is_empty() {
            return self.stages.clone();
        }
        let whole = |bytes: &[u8]| {
            let count = (bytes.len() / 32) as u16;
            let all = Load {
                from: 0,
                to: 0,
                count,
            };
            Vec::from_iter((count > 0).then_some(all))
        };
        vec![Stage {
            palette: self.palette.clone(),
            tiles: whole(&self.tiles),
            sprite_tiles: whole(&self.sprite_tiles),
            still: None,
        }]
    }

    /// The pictures that fill the screen, with the number of their stage.
    pub fn stills(&self) -> impl Iterator<Item = (usize, &Still)> {
        let stages = self.stages.iter().enumerate();
        stages.filter_map(|(number, stage)| Some((number, stage.still.as_ref()?)))
    }
}
