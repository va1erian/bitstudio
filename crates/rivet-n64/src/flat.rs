//! The commands for letters and flat pictures that are always the same (`runtime/over.s`).

use rivet_mips::Item;
use rivet_mir::space::Mix;

use crate::rdp::{self, Blend, Colors, Modes, Palette, Size, Tile, Window, blend, combine, from};
use crate::texture::{command, physical};

/// The bytes that how a picture is mixed takes.
const HEAD: u32 = 24;
/// Those of what loads its palette and says how its pieces are kept.
const LOAD: u32 = 72;
/// The bytes of a row of a piece in the chip's memory, in words of 64 bits.
const LINE: u64 = 4;

/// The numbers of the runtime about them.
pub fn constants() -> [(&'static str, u32); 4] {
    [
        ("PICTURE_HEAD", HEAD),
        ("PICTURE_LOAD", LOAD),
        ("PALETTE_WORD", 20),
        ("PIXELS_WORD", 44),
    ]
}

/// The commands: `letter_head`, `picture_heads` in the order of `Mix::number` and then for
/// the first step of what is added (`modes.rs`), and
/// `picture_four` and `picture_eight` for both sizes of pixels, without what is known of a
/// texture.
pub fn items() -> Vec<Item> {
    let label = |name: &str| Item::Label(name.into());
    let mut items = vec![label("letter_head")];
    items.extend(head(Some(None)));
    items.extend(command(rdp::set_color(0xFFFF_FFFF)));
    items.extend(load(Size::Four, true));
    items.extend([label("letter_head_end"), label("picture_heads")]);
    for mix in [None].into_iter().chain(Mix::ALL.map(Some)) {
        items.extend(head(Some(mix)));
    }
    items.extend(head(None));
    items.push(label("picture_four"));
    items.extend(load(Size::Four, false));
    items.push(label("picture_eight"));
    items.extend(load(Size::Eight, false));
    items
}

/// How the chip mixes what comes: a texture times the colour that is set. Without anything
/// that is `seen`, it takes away as much light as the texture times that colour has.
fn head(seen: Option<Option<Mix>>) -> impl Iterator<Item = Item> {
    use blend::{ALL, BLACK, MEMORY, OF_FOG, OF_PIXEL, PIXEL, REST};
    let tinted = Colors {
        a: from::TEXTURE,
        b: from::NO_B,
        c: from::SET,
        d: from::NO_D,
    };
    let [p, a, m, b] = match seen {
        Some(None) => [PIXEL, OF_PIXEL, PIXEL, REST],
        Some(Some(Mix::Half)) => [PIXEL, OF_FOG, MEMORY, REST],
        Some(Some(Mix::Add)) => [PIXEL, OF_PIXEL, MEMORY, ALL],
        None => [BLACK, OF_PIXEL, MEMORY, REST],
    };
    let (palette, clear) = match seen {
        Some(_) => (Palette::Colors, Colors::as_clear_as(from::TEXTURE)),
        None => {
            let nothing = Colors::as_clear_as(from::NO_ALPHA);
            let [a, c] = [from::TEXTURE, from::SET];
            (Palette::Clear, Colors { a, c, ..nothing })
        }
    };
    let modes = Modes {
        is_double: false,
        palette: Some(palette),
        is_deep: false,
        // The colours of a palette are those of the console already.
        is_dithered: false,
        depth: [false; 2],
        is_mixed: seen != Some(None),
        blend: [Blend { p, a, m, b }; 2],
    };
    let commands = [
        rdp::SYNC_PIPE,
        modes.command(),
        combine([tinted; 2], [clear; 2]),
    ];
    commands.into_iter().flat_map(command)
}

/// Loads a palette and says how pixels are kept, for pictures without their addresses.
fn load(size: Size, is_letter: bool) -> Vec<Item> {
    let colors = if size == Size::Four { 16 } else { 256 };
    let (line, last) = if is_letter { (1, 7) } else { (LINE, 63) };
    let whole = Window {
        from: [0; 2],
        to: [last; 2],
    };
    let mut palette = command(rdp::image(Size::Sixteen, colors));
    // The bytes of a row of a letter; those of a picture are added.
    let mut pixels = command(rdp::image(Size::Eight, if is_letter { 4 } else { 1 }));
    if is_letter {
        palette[1] = Item::Word(physical("letter_colors".into(), 0));
        pixels[1] = Item::Word(physical("letters".into(), 0));
    }
    let commands = [
        command(rdp::SYNC_TILE),
        command(rdp::SYNC_LOAD),
        palette,
        command(rdp::PALETTE_TILE),
        command(rdp::load_palette(colors)),
        pixels,
        command(rdp::tile(Tile::Pixels, Size::Eight, line, 0)),
        command(rdp::tile(Tile::Shown, size, line, 0)),
        command(rdp::bounds_of(Tile::Shown, whole)),
    ];
    commands.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_runtime_knows_how_long_they_are() {
        assert_eq!(head(None).count(), HEAD as usize / 4);
        for size in [Size::Four, Size::Eight] {
            assert_eq!(load(size, false).len(), LOAD as usize / 4);
        }
    }
}
