//! Textures as the drawing chip reads them.

use rivet_mips::{Item, Part, Value};
use rivet_mir::assets::Glyphs;
use rivet_mir::space::{Space, Texture};

use crate::rdp::{self, Size, Tile, Window};

/// What a row in the chip's memory is a multiple of, in bytes.
const ROW: u16 = 8;
/// The bytes that the chip has for the pixels of faces, beside a palette.
const ROOM: u32 = 2048;
/// The most rows of a window if a face is cut to fit into some.
const ROWS: u16 = 64;

/// The size of a pixel of a texture.
pub fn size(texture: &Texture) -> Size {
    match texture.palette.len() {
        16 => Size::Four,
        _ => Size::Eight,
    }
}

/// The bytes that so many pixels of a row take in the chip's memory.
fn row_bytes(size: Size, pixels: u16) -> u16 {
    let bytes = match size {
        Size::Four => pixels.div_ceil(2),
        Size::Eight => pixels,
        Size::Sixteen => pixels * 2,
    };
    bytes.next_multiple_of(ROW)
}

/// A window that begins at a whole byte.
fn whole(size: Size, window: Window) -> Window {
    let [left, top] = window.from;
    let left = if size == Size::Four { left & !1 } else { left };
    Window {
        from: [left, top],
        ..window
    }
}

/// Whether the chip can hold a window.
pub fn fits(size: Size, window: Window) -> bool {
    let Window { from, to } = whole(size, window);
    let [width, height] = [0, 1].map(|axis| to[axis] - from[axis] + 1);
    u32::from(row_bytes(size, width)) * u32::from(height) <= ROOM
}

/// How many columns and rows go at least into a window, wherever it begins.
pub fn most(size: Size) -> [u16; 2] {
    match size {
        // One that begins within a byte has another pixel before it.
        Size::Four => [63, ROWS],
        _ => [32, ROWS],
    }
}

/// The commands that load a window of texture `number`, with its palette, for faces that
/// name places on the whole texture.
pub fn load(number: u16, texture: &Texture, window: Window) -> Vec<Item> {
    let size = size(texture);
    let window = whole(size, window);
    let width = window.to[0] - window.from[0] + 1;
    let line = u64::from(row_bytes(size, width) / ROW);
    let bytes = |pixel: u16| if size == Size::Four { pixel / 2 } else { pixel };
    let loaded = Window {
        from: [bytes(window.from[0]), window.from[1]],
        to: [bytes(window.to[0]), window.to[1]],
    };
    let colors = texture.palette.len() as u16;
    let mut items = Vec::new();
    items.extend(command(rdp::SYNC_TILE));
    items.extend(command(rdp::SYNC_LOAD));
    items.extend(at(rdp::image(Size::Sixteen, colors), palette_label(number)));
    items.extend(command(rdp::PALETTE_TILE));
    items.extend(command(rdp::load_palette(colors)));
    let stride = row_bytes(size, texture.width);
    items.extend(at(rdp::image(Size::Eight, stride), image_label(number)));
    items.extend(command(rdp::tile(Tile::Pixels, Size::Eight, line, 0)));
    items.extend(command(rdp::load(Tile::Pixels, loaded)));
    items.extend(command(rdp::tile(Tile::Shown, size, line, 0)));
    items.extend(command(rdp::bounds_of(Tile::Shown, window)));
    items
}

/// The commands that put how bright each colour of the palette is in the place of it: what
/// is added takes that much light away first (`modes.rs`).
pub fn load_brightness(number: u16, texture: &Texture) -> Vec<Item> {
    let colors = texture.palette.len() as u16;
    let from = physical(palette_label(number), i32::from(colors) * 2);
    let mut items = Vec::new();
    items.extend(command(rdp::SYNC_LOAD));
    let [upper, _] = command(rdp::image(Size::Sixteen, colors));
    items.extend([upper, Item::Word(from)]);
    items.extend(command(rdp::PALETTE_TILE));
    items.extend(command(rdp::load_palette(colors)));
    items
}

/// The bytes of [`load_brightness`].
pub const BRIGHTNESS_BYTES: u32 = 32;
/// The bytes of a line of `pictures`.
pub const LINE_BYTES: u32 = 16;
/// Which of the words of [`load`] is the address of the pixels.
pub const IMAGE_WORD: u32 = 11;
/// The bytes of [`load`].
pub const LOAD_BYTES: u32 = 80;

/// A command as items.
pub fn command(command: u64) -> [Item; 2] {
    [command >> 32, command].map(|half| Item::Word(Value::Number(half as u32 as i32)))
}

/// A command with an address in its lower half.
fn at(command: u64, label: String) -> [Item; 2] {
    let upper = Value::Number((command >> 32) as u32 as i32);
    [Item::Word(upper), Item::Word(physical(label, 0))]
}

/// Where a label is for the other chips: without the upper bits, which are for the main
/// processor.
pub fn physical(label: String, add: i32) -> Value {
    Value::Symbol(label, i32::MIN.wrapping_add(add), Part::Whole)
}

pub fn image_label(number: u16) -> String {
    format!("image{number}")
}

fn palette_label(number: u16) -> String {
    format!("palette{number}")
}

/// `pictures`, a line for each texture with what the runtime wants to know: where its pixels
/// and its palette are, the bytes of a row, and whether two pixels are in a byte. Those that
/// are not `there` have zeros.
pub fn table(textures: &[Texture], there: &[bool]) -> Vec<Item> {
    let mut items = vec![Item::Align(16), Item::Label("pictures".into())];
    for ((number, texture), there) in (0..).zip(textures).zip(there) {
        if !there {
            items.push(Item::Bytes(vec![0; LINE_BYTES as usize]));
            continue;
        }
        let size = size(texture);
        items.push(Item::Word(physical(image_label(number), 0)));
        items.push(Item::Word(physical(palette_label(number), 0)));
        items.push(number_of(row_bytes(size, texture.width).into()));
        items.push(number_of(u32::from(size == Size::Four)));
    }
    items
}

/// The pixels and palettes of the textures that are `wanted`. Behind each palette comes how
/// bright its colours are.
pub fn items(space: &Space, wanted: &[bool]) -> Vec<Item> {
    let mut items = Vec::new();
    for ((number, texture), _) in (0..).zip(&space.textures).zip(wanted).filter(|(_, w)| **w) {
        // One that moves has its frames there: see `moving.rs`.
        if !space.moving.iter().any(|m| m.texture == number) {
            items.extend(image(image_label(number), texture));
        }
        items.extend(palette(palette_label(number), &texture.palette));
        let brightness = texture
            .palette
            .iter()
            .map(|color| brightness(*color).into());
        items.push(Item::Bytes(brightness.flat_map(u16::to_be_bytes).collect()));
    }
    items
}

fn number_of(number: u32) -> Item {
    Item::Word(Value::Number(number as i32))
}

fn image(label: String, texture: &Texture) -> [Item; 3] {
    [
        Item::Align(8),
        Item::Label(label),
        Item::Bytes(bytes(texture)),
    ]
}

/// How many bytes the pixels of a texture take.
pub fn bytes_of(texture: &Texture) -> u32 {
    u32::from(row_bytes(size(texture), texture.width)) * u32::from(texture.height)
}

/// The pixels as the chip reads them.
pub fn bytes(texture: &Texture) -> Vec<u8> {
    let size = size(texture);
    let stride = usize::from(row_bytes(size, texture.width));
    let rows = texture.pixels.chunks_exact(texture.width.into());
    let rows = rows.flat_map(|row| {
        let mut bytes = match size {
            Size::Four => row.chunks(2).map(pair).collect(),
            _ => row.to_vec(),
        };
        bytes.resize(stride, 0);
        bytes
    });
    rows.collect()
}

/// Two pixels in a byte, the left one in the upper bits.
fn pair(pixels: &[u8]) -> u8 {
    pixels[0] << 4 | pixels.get(1).copied().unwrap_or_default()
}

fn palette(label: String, colors: &[u16]) -> [Item; 3] {
    let colors = colors.iter().enumerate();
    let bytes = colors.flat_map(|(entry, color)| {
        let is_clear = entry == 0 && *color == 0;
        color_of(*color, !is_clear).to_be_bytes()
    });
    [
        Item::Align(8),
        Item::Label(label),
        Item::Bytes(bytes.collect()),
    ]
}

/// A colour with red in the lowest of its 15 bits as the console has it: with red in the
/// highest, and a bit below blue for whether it is seen.
fn color_of(color: u16, is_seen: bool) -> u16 {
    let [red, green, blue] = [0, 5, 10].map(|shift| color >> shift & 31);
    red << 11 | green << 6 | blue << 1 | u16::from(is_seen)
}

/// How bright the brightest part of a colour is, with 8 bits as the chip makes them.
fn brightness(color: u16) -> u8 {
    let parts = [0, 5, 10].map(|shift| (color >> shift & 31) as u8);
    let most = parts.into_iter().fold(0, u8::max);
    most << 3 | most >> 2
}

/// The letters, 32 bytes each, as `letters`, and their colours, as `letter_colors`.
pub fn letters(glyphs: &Glyphs) -> Vec<Item> {
    let bytes = glyphs.pictures.iter().map(|two| two.rotate_left(4));
    let mut items = vec![
        Item::Align(8),
        Item::Label("letters".into()),
        Item::Bytes(bytes.collect()),
    ];
    // Entry 0 is clear whatever its colour is, and no other.
    let mut colors = glyphs.palette.clone();
    if let Some(first) = colors.first_mut() {
        *first = 0;
    }
    items.extend(palette("letter_colors".into(), &colors));
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(from: [u16; 2], to: [u16; 2]) -> Window {
        Window { from, to }
    }

    #[test]
    fn colours_have_red_on_top() {
        assert_eq!(color_of(0x001F, true), 0xF801);
        assert_eq!(color_of(0x7C00, false), 0x003E);
        assert_eq!([0, 0x7C01, 0x0210].map(brightness), [0, 0xFF, 0x84]);
    }

    #[test]
    fn windows_fit_into_half_of_the_memory() {
        assert!(fits(Size::Four, window([0, 0], [63, 63])));
        assert!(!fits(Size::Four, window([1, 0], [64, 63])));
        assert!(fits(Size::Eight, window([9, 0], [40, 63])));
        assert!(!fits(Size::Eight, window([0, 0], [32, 63])));
        for size in [Size::Four, Size::Eight] {
            let [width, height] = most(size);
            assert!(fits(size, window([1, 1], [width, height])));
        }
    }

    #[test]
    fn loading_takes_as_many_bytes_as_it_says() {
        let texture = Texture {
            width: 8,
            height: 8,
            palette: vec![1; 16],
            pixels: vec![0; 64],
        };
        let items = load(3, &texture, window([0, 0], [7, 7]));
        assert_eq!(items.len(), LOAD_BYTES as usize / 4);
        let Item::Word(Value::Symbol(label, ..)) = &items[IMAGE_WORD as usize] else {
            panic!("no address");
        };
        assert_eq!(label, "image3");
        let items = load_brightness(3, &texture);
        assert_eq!(items.len(), BRIGHTNESS_BYTES as usize / 4);
    }
}
