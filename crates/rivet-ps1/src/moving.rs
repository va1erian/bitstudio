//! Textures that move: their frames wait in video memory, and the chip copies one after the
//! other to where the faces look for the texture.

use rivet_mips::{Item, Value};
use rivet_mir::space::Space;

use crate::vram::{Place, VideoMemory};

/// The columns of pages are so many halfwords apart, and the second row begins at this line
/// (psx-spx `graphicsprocessingunitgpu.md`, "Texpage Attribute").
const PAGE: [u16; 2] = [64, 256];

/// What `hal_paint` of the runtime has to know of each of [`Space::moving`], from the label
/// `moving` on: where the first frame is, where the texture is and how large it is, each
/// with halfwords in the lower half and lines in the upper. All is 0 for one that is not
/// there.
pub fn table(space: &Space, video: &VideoMemory) -> impl Iterator<Item = Item> {
    let words = space.moving.iter().flat_map(|moving| {
        // The first of the pictures has the letters.
        let place = |texture: u16| video.places[usize::from(texture) + 1];
        let both = place(moving.frames).zip(place(moving.texture));
        both.map_or([0; 3], |(from, to)| {
            let texture = &space.textures[usize::from(moving.texture)];
            let size = [texture.width / density(to), texture.height];
            [corner(from), corner(to), size].map(pair)
        })
    });
    let words = words.map(|word| Item::Word(Value::Number(word as i32)));
    std::iter::once(Item::Label("moving".into())).chain(words)
}

/// The pixels in a halfword at a place.
fn density(place: Place) -> u16 {
    if place.page & 1 << 7 == 0 { 4 } else { 2 }
}

/// Where the first pixel of a place is, in halfwords and lines.
fn corner(place: Place) -> [u16; 2] {
    let [x, y] = place.corner.map(u16::from);
    let [column, row] = [place.page & 15, place.page >> 4 & 1];
    [column * PAGE[0] + x / density(place), row * PAGE[1] + y]
}

fn pair([x, y]: [u16; 2]) -> u32 {
    u32::from(y) << 16 | u32::from(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_found_again_in_video_memory() {
        let place = |page, corner| Place {
            page,
            corner,
            ..Place::default()
        };
        assert_eq!(corner(place(5, [8, 3])), [5 * 64 + 2, 3]);
        assert_eq!(
            corner(place(1 << 7 | 1 << 4 | 6, [8, 3])),
            [6 * 64 + 4, 259]
        );
    }
}
