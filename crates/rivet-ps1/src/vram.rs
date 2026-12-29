//! Where everything is in video memory: the letters, the textures and their colours.
//!
//! The memory has 512 lines of 1024 halfwords. Both buffers of the picture take the first
//! 320 halfwords of 480 lines, and the colours are below them. Textures are to the right,
//! on pages of 64 halfwords by 256 lines, from which a face counts its places in pixels
//! (psx-spx `graphicsprocessingunitgpu.md`, "Texpage Attribute" and "Clut Attribute").

use rivet_mips::{Item, Value};
use rivet_mir::space::Texture;

use crate::BuildError;

/// Where the pages begin, and their size in halfwords and lines.
const PAGES: u16 = 320;
const PAGE_WIDTH: u16 = 64;
const PAGE_HEIGHT: u16 = 256;
/// The columns and rows of pages.
const COLUMNS: u16 = 11;
const ROWS: u16 = 2;
/// The bytes of all pages.
pub const CAPACITY: u32 = COLUMNS as u32 * ROWS as u32 * PAGE_WIDTH as u32 * PAGE_HEIGHT as u32 * 2;

/// The lines of the colours.
const COLORS: std::ops::Range<u16> = 480..WHITES[0];
/// The last two, in which all colours are white. The first is, too, in one of them, and a
/// hole in the other. White has the highest bit here, so that it can be mixed with what is
/// behind it (psx-spx, the same, "Semi Transparency"). Textures of 16 colours use the
/// beginning of a line.
const WHITES: [u16; 2] = [510, 511];
/// The palettes of 16 colours in a line.
const SMALL_IN_LINE: u16 = 20;

/// The mode of the drawing chip while it draws: only where nothing is shown, and dithered
/// (psx-spx, the same, "GP0(E1h) - Draw Mode setting").
pub const DRAWING: u32 = 0xE100_0600;

/// Something with a place on a page: its size in pixels, and its colours.
#[derive(Clone, Copy)]
pub struct Picture<'a> {
    pub width: u16,
    pub height: u16,
    pub pixels: &'a [u8],
    /// 16 or 256.
    pub palette: &'a [u16],
}

impl<'a> From<&'a Texture> for Picture<'a> {
    fn from(texture: &'a Texture) -> Picture<'a> {
        Picture {
            width: texture.width,
            height: texture.height,
            pixels: &texture.pixels,
            palette: &texture.palette,
        }
    }
}

impl Picture<'_> {
    /// Whether it has at most 16 colours.
    pub fn is_small(&self) -> bool {
        self.palette.len() <= 16
    }

    /// The pixels in a halfword.
    fn density(&self) -> u16 {
        if self.is_small() { 4 } else { 2 }
    }

    /// The halfwords of a line.
    fn halfwords(&self) -> u16 {
        self.width.div_ceil(self.density())
    }

    /// The words that put it at a place of video memory.
    fn upload(&self, x: u16, y: u16) -> Vec<u32> {
        let bits = 16 / self.density();
        let lines = self.pixels.chunks(self.width.into());
        let halfwords = lines.flat_map(|line| line.chunks(self.density().into()));
        let halfwords = halfwords.map(|pixels| {
            let shifted = pixels.iter().zip(0..);
            shifted.fold(0, |all, (pixel, n)| all | u16::from(*pixel) << (n * bits))
        });
        copy([x, y], [self.halfwords(), self.height], halfwords)
    }
}

/// How a face finds a picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// Its page and how many bits its pixels have.
    pub page: u16,
    /// Where its colours are.
    pub palette: u16,
    /// Where colours are that make it white, with the same holes.
    pub white: u16,
    /// Its first pixel on the page.
    pub corner: [u8; 2],
}

/// What is in video memory: from the start of a program on, or while a stage is there.
pub struct VideoMemory {
    /// What the chip is sent for it.
    pub words: Vec<u32>,
    /// The places of the pictures that are there, in the order of all.
    pub places: Vec<Option<Place>>,
    /// The bytes of the pages in use.
    pub used: u32,
    pages: Pages,
    colors: Colors,
}

impl VideoMemory {
    /// Finds a place for each picture that is `there`. The first always is, alone at the
    /// beginning of the first page.
    ///
    /// # Errors
    ///
    /// When they do not fit.
    pub fn new(pictures: &[Picture<'_>], there: &[bool]) -> Result<VideoMemory, BuildError> {
        let white = |line: u16, first: u16| {
            let colors = std::iter::once(first).chain([0xFFFF; 255]);
            copy([0, line], [256, 1], colors)
        };
        let mut memory = VideoMemory {
            words: [white(WHITES[0], 0xFFFF), white(WHITES[1], 0)].concat(),
            places: vec![None; pictures.len()],
            used: 0,
            pages: Pages::default(),
            colors: Colors::default(),
        };
        memory.add(pictures, there)?;
        Ok(memory)
    }

    /// The same with more pictures, and what the chip is sent for them alone.
    ///
    /// # Errors
    ///
    /// When they do not fit.
    pub fn with(
        &self,
        pictures: &[Picture<'_>],
        there: &[bool],
    ) -> Result<VideoMemory, BuildError> {
        let mut memory = VideoMemory {
            words: Vec::new(),
            places: self.places.clone(),
            used: self.used,
            pages: self.pages.clone(),
            colors: self.colors.clone(),
        };
        memory.add(pictures, there)?;
        Ok(memory)
    }

    /// Finds places for the pictures that are to be there and are not yet.
    fn add(&mut self, pictures: &[Picture<'_>], there: &[bool]) -> Result<(), BuildError> {
        let is_new = |n: &usize| there[*n] && self.places[*n].is_none();
        // The highest first, of which those that need two pages come before all.
        let mut order: Vec<usize> = (0..pictures.len()).filter(is_new).collect();
        order.sort_by_key(|&n| {
            let picture = &pictures[n];
            let wide = picture.halfwords() > PAGE_WIDTH;
            std::cmp::Reverse((n == 0, wide, picture.height, picture.halfwords()))
        });
        for number in order {
            let picture = &pictures[number];
            let found = self.pages.place(picture.halfwords(), picture.height);
            let [x, y] = found.ok_or_else(|| too_much("textures do"))?;
            let at = self.colors.place(picture.is_small());
            let [color_x, color_y] = at.ok_or_else(|| too_much("colours of the textures do"))?;
            self.words.extend(picture.upload(x, y));
            // A colour that is seen has the highest bit, without which it would cover what
            // is behind it even where a face is mixed. Other faces do not care (psx-spx, the
            // same, "Semi Transparency Modes").
            let seen = |color: &u16| if *color == 0 { 0 } else { color | 0x8000 };
            let palette = picture.palette.iter().map(seen);
            let size = [picture.palette.len() as u16, 1];
            self.words.extend(copy([color_x, color_y], size, palette));
            self.places[number] = Some(Place {
                page: (x / PAGE_WIDTH)
                    | ((y / PAGE_HEIGHT) << 4)
                    | (u16::from(!picture.is_small()) << 7),
                palette: (color_y << 6) | (color_x / 16),
                white: WHITES[usize::from(picture.palette.first() == Some(&0))] << 6,
                corner: [(x % PAGE_WIDTH * picture.density()) as u8, y as u8],
            });
            self.used += u32::from(picture.halfwords()) * u32::from(picture.height) * 2;
        }
        Ok(())
    }

    /// What `hal_picture` of the runtime has to know of the textures, from the label
    /// `pictures` on: for each a command for its page, and where it is there with where its
    /// colours are. All pictures but the first are textures. The command of one that is not
    /// there is 0.
    pub fn rectangles(&self) -> impl Iterator<Item = Item> {
        let words = self.places.iter().skip(1).flat_map(|place| {
            place.map_or([0; 2], |at| {
                let corner = u16::from_le_bytes(at.corner);
                [
                    DRAWING | u32::from(at.page),
                    u32::from(at.palette) << 16 | u32::from(corner),
                ]
            })
        });
        let words = words.map(|word| Item::Word(Value::Number(word as i32)));
        std::iter::once(Item::Label("pictures".into())).chain(words)
    }

    /// The words for `$1F801810`, between the labels `uploads` and `uploads_end`.
    pub fn uploads(&self) -> impl Iterator<Item = Item> {
        let label = |name: &str| Item::Label(name.into());
        let words = self.words.iter();
        let words = words.map(|word| Item::Word(Value::Number(*word as i32)));
        std::iter::once(label("uploads"))
            .chain(words)
            .chain([label("uploads_end")])
    }
}

fn too_much(what: &str) -> BuildError {
    BuildError::Invalid(format!("the {what} not fit in the video memory"))
}

/// The command that copies halfwords to a rectangle (psx-spx, the same, "GPU Memory
/// Transfer Commands"). They come in pairs.
fn copy([x, y]: [u16; 2], [w, h]: [u16; 2], halfwords: impl Iterator<Item = u16>) -> Vec<u32> {
    let pair = |[x, y]: [u16; 2]| u32::from(y) << 16 | u32::from(x);
    let mut words = vec![0xA000_0000, pair([x, y]), pair([w, h])];
    let halfwords: Vec<u16> = halfwords.collect();
    let pairs = halfwords.chunks(2);
    words.extend(pairs.map(|two| pair([two[0], two.get(1).copied().unwrap_or(0)])));
    words
}

/// The free places on the pages. Each is filled with shelves from the top down, and each
/// shelf from the left.
#[derive(Clone, Default)]
struct Pages {
    shelves: [Shelf; (COLUMNS * ROWS) as usize],
}

/// The lowest shelf of a page.
#[derive(Clone, Copy, Default)]
struct Shelf {
    top: u16,
    height: u16,
    /// How much of its width is taken.
    end: u16,
}

impl Shelf {
    /// Puts something on it, or on a new one below, and returns where.
    fn place(&mut self, width: u16, height: u16) -> Option<[u16; 2]> {
        if width > PAGE_WIDTH - self.end || height > self.height {
            let top = self.top + self.height;
            if height > PAGE_HEIGHT - top {
                return None;
            }
            *self = Shelf {
                top,
                height,
                end: 0,
            };
        }
        self.end += width;
        Some([self.end - width, self.top])
    }
}

impl Pages {
    /// Finds a place, first of all for what is wider than a page.
    fn place(&mut self, width: u16, height: u16) -> Option<[u16; 2]> {
        let columns = usize::from(COLUMNS);
        (0..self.shelves.len()).find_map(|page| {
            let (column, row) = ((page % columns) as u16, (page / columns) as u16);
            let [x, y] = if width <= PAGE_WIDTH {
                self.shelves[page].place(width, height)?
            } else {
                self.place_wide(page, height)
                    .filter(|_| column + 1 < COLUMNS)?
            };
            Some([PAGES + column * PAGE_WIDTH + x, row * PAGE_HEIGHT + y])
        })
    }

    /// Takes the whole width of a page and the next one, below all that is on them.
    fn place_wide(&mut self, page: usize, height: u16) -> Option<[u16; 2]> {
        let both = self.shelves.get_mut(page..page + 2)?;
        let top = both.iter().map(|shelf| shelf.top + shelf.height).max()?;
        if height > PAGE_HEIGHT - top {
            return None;
        }
        both.fill(Shelf {
            top,
            height,
            end: PAGE_WIDTH,
        });
        Some([0, top])
    }
}

/// The free places for colours: a line for each large palette, from the first line on, and
/// those of 16 colours from the last line back.
#[derive(Clone, Default)]
struct Colors {
    large: u16,
    small: u16,
}

impl Colors {
    fn place(&mut self, small: bool) -> Option<[u16; 2]> {
        let (place, count) = if small {
            let line = COLORS.end - 1 - self.small / SMALL_IN_LINE;
            ([self.small % SMALL_IN_LINE * 16, line], &mut self.small)
        } else {
            ([0, COLORS.start + self.large], &mut self.large)
        };
        *count += 1;
        let lines = self.large + self.small.div_ceil(SMALL_IN_LINE);
        (usize::from(lines) <= COLORS.len()).then_some(place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pictures of these sizes. Those with a negative width have 256 colours.
    fn placed(sizes: &[(i16, u16)]) -> Result<VideoMemory, BuildError> {
        let pixels = vec![1; 0x1_0000];
        let palettes = [vec![0; 16], vec![0; 256]];
        let picture = |&(width, height): &(i16, u16)| Picture {
            width: width.unsigned_abs(),
            height,
            pixels: &pixels[..usize::from(width.unsigned_abs()) * usize::from(height)],
            palette: &palettes[usize::from(width < 0)],
        };
        let pictures: Vec<_> = sizes.iter().map(picture).collect();
        VideoMemory::new(&pictures, &vec![true; sizes.len()])
    }

    /// Runs the copies and returns how often each halfword is written.
    fn written(memory: &VideoMemory) -> Vec<u8> {
        let mut found = vec![0; 1024 * 512];
        let mut words = memory.words.as_slice();
        while let [0xA000_0000, at, size, rest @ ..] = words {
            let parts = |word: &u32| ((word & 0xFFFF) as usize, (word >> 16) as usize);
            let ((x, y), (w, h)) = (parts(at), parts(size));
            assert!(x + w <= 1024 && y + h <= 512, "{x} {y} {w} {h}");
            for line in y..y + h {
                for halfword in &mut found[line * 1024 + x..][..w] {
                    *halfword += 1;
                }
            }
            words = &rest[(w * h).div_ceil(2)..];
        }
        assert!(words.is_empty());
        found
    }

    #[test]
    fn nothing_lies_over_something_else() {
        let sizes: Vec<(i16, u16)> = (0..40_i16)
            .map(|n| match n % 5 {
                0 => (-(n * 7 % 250 + 3), 33),
                1 => (16, 16),
                2 => (n * 6 + 5, 64),
                3 => (-129, 200 - 3 * n as u16),
                _ => (3, 1),
            })
            .collect();
        let memory = placed(&sizes).expect("they fit");
        let written = written(&memory);
        assert!(written.iter().all(|times| *times <= 1));
        let seen = (0..480).all(|y| written[y * 1024..][..320].iter().all(|times| *times == 0));
        assert!(seen, "nothing is in the picture");
        // Every pixel can be named with a byte from its page.
        for (place, (width, height)) in memory.places.iter().zip(sizes) {
            let [x, y] = place.expect("it is there").corner.map(u16::from);
            assert!(x + width.unsigned_abs() <= 256 && y + height <= 256);
        }
    }

    #[test]
    fn places_are_as_the_chip_wants_them() {
        let memory = placed(&[(128, 48), (-256, 256), (32, 32)]).expect("they fit");
        let at = |page, palette, corner| {
            Some(Place {
                page,
                palette,
                white: 511 << 6,
                corner,
            })
        };
        let expected = [
            at(5, 509 << 6, [0, 0]),
            // The next two pages that are empty.
            at(6 | 1 << 7, 480 << 6, [0, 0]),
            at(5, 509 << 6 | 1, [128, 0]),
        ];
        assert_eq!(memory.places, expected);
        assert_eq!(memory.used, 128 / 2 * 48 + 256 * 256 + 16 * 32);
    }

    #[test]
    fn what_is_added_lies_beside_what_is_there() {
        let pixels = vec![1; 0x1_0000];
        let palettes = [[0; 16].to_vec(), [0; 256].to_vec()];
        let picture = |(side, colors): (u16, usize)| Picture {
            width: side,
            height: side,
            pixels: &pixels[..usize::from(side).pow(2)],
            palette: &palettes[colors],
        };
        let pictures = [(128, 0), (64, 1), (200, 1), (32, 0), (250, 1), (16, 0)].map(picture);
        let first = [true, true, false, true, false, false];
        let second = [true, true, true, true, false, false];
        let third = [true, true, false, true, true, true];
        let is_there = |memory: &VideoMemory| -> Vec<bool> {
            memory.places.iter().map(Option::is_some).collect()
        };
        let always = VideoMemory::new(&pictures, &first).expect("it fits");
        assert_eq!(is_there(&always), first);
        for there in [second, third] {
            let stage = always.with(&pictures, &there).expect("it fits");
            assert_eq!(is_there(&stage), there);
            assert_eq!(stage.places[..2], always.places[..2]);
            let [old, new] = [&always, &stage].map(written);
            assert!(old.iter().zip(&new).all(|(old, new)| old + new <= 1));
            assert!(stage.used > always.used);
        }
    }

    #[test]
    fn each_stage_shares_the_colours_out_for_itself() {
        let pixels = [1; 64];
        let palettes = [[0; 16].to_vec(), [0; 256].to_vec()];
        let picture = |colors: usize| Picture {
            width: 8,
            height: 8,
            pixels: &pixels,
            palette: &palettes[colors],
        };
        // The letters, 29 with many colours, and 579 with few.
        let pictures: Vec<_> = (0..609)
            .map(|n| picture(usize::from((1..30).contains(&n))))
            .collect();
        let there = |also: std::ops::Range<usize>| -> Vec<bool> {
            (0..609).map(|n| n == 0 || also.contains(&n)).collect()
        };
        let always = VideoMemory::new(&pictures, &there(0..0)).expect("it fits");
        for stage in [1..30, 30..609] {
            assert!(always.with(&pictures, &there(stage)).is_ok());
        }
        assert!(always.with(&pictures, &there(1..50)).is_err());
    }

    #[test]
    fn too_much_is_reported() {
        assert!(placed(&[(256, 256); 22]).is_ok());
        let problem = placed(&[(256, 256); 23]).err().expect("too many");
        assert_eq!(
            problem.to_string(),
            "the textures do not fit in the video memory"
        );
        assert!(placed(&[(-8, 8); 30]).is_ok());
        let problem = placed(&[(-8, 8); 31]).err().expect("too many");
        assert!(
            problem
                .to_string()
                .starts_with("the colours of the textures")
        );
    }

    #[test]
    fn pixels_are_packed_from_the_right() {
        let picture = Picture {
            width: 5,
            height: 1,
            pixels: &[1, 2, 3, 4, 5],
            palette: &[0; 16],
        };
        let words = picture.upload(320, 0);
        assert_eq!(words, [0xA000_0000, 320, 1 << 16 | 2, 0x0005_4321]);
    }
}
