//! Colours to choose from with a click.

use std::rc::Rc;

use xui_core::backend::Painter;
use xui_core::color::Color;
use xui_core::geometry::Rect;

/// How many there are beside and below each other.
pub(super) const ACROSS: i32 = 12;
pub(super) const DOWN: i32 = 4;

/// The hues, each as strong as the picture of a console can have it.
const HUES: [[u8; 3]; 11] = [
    [0xF0, 0x40, 0x38],
    [0xF0, 0x80, 0x30],
    [0xF0, 0xC0, 0x40],
    [0xA8, 0xD0, 0x40],
    [0x48, 0xB0, 0x48],
    [0x40, 0xB8, 0xA0],
    [0x48, 0xA0, 0xE0],
    [0x48, 0x60, 0xD8],
    [0x88, 0x50, 0xD0],
    [0xD8, 0x58, 0xB0],
    [0xA8, 0x70, 0x48],
];

/// The colour at a place: greys in the first column, then the hues from light to dark.
pub(super) fn swatch([column, row]: [i32; 2]) -> [u8; 3] {
    let Some(hue) = usize::try_from(column - 1).ok().and_then(|at| HUES.get(at)) else {
        return [[0xFF; 3], [0xB0; 3], [0x68; 3], [0x20; 3]][row.clamp(0, 3) as usize];
    };
    let mixed = |to: i32, part: i32| {
        hue.map(|from| (i32::from(from) + (to - i32::from(from)) * part / 8) as u8)
    };
    match row {
        0 => mixed(0xFF, 4),
        1 => *hue,
        2 => mixed(0, 3),
        _ => mixed(0, 5),
    }
}

/// The place at a pixel of a canvas of this size.
pub(super) fn place([x, y]: [i32; 2], [width, height]: [i32; 2]) -> [i32; 2] {
    let at = |part: i32, all: i32, count: i32| (part * count / all.max(1)).clamp(0, count - 1);
    [at(x, width, ACROSS), at(y, height, DOWN)]
}

/// Paints them, and tells `resized` how large the canvas is.
pub(super) fn painter(resized: impl Fn([i32; 2]) + 'static) -> Painter {
    Rc::new(move |canvas| {
        let bounds = canvas.bounds();
        let size = [bounds.width(), bounds.height()];
        resized(size);
        for column in 0..ACROSS {
            for row in 0..DOWN {
                let [r, g, b] = swatch([column, row]);
                let x = |column: i32| bounds.left + size[0] * column / ACROSS;
                let y = |row: i32| bounds.top + size[1] * row / DOWN;
                let there = Rect::new(x(column), y(row), x(column + 1) - 1, y(row + 1) - 1);
                canvas.fill_rect(there, Color::rgb(r, g, b));
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_place_has_a_colour_of_its_own() {
        let places = (0..ACROSS).flat_map(|x| (0..DOWN).map(move |y| [x, y]));
        let colors: std::collections::BTreeSet<_> = places.map(swatch).collect();
        assert_eq!(colors.len(), (ACROSS * DOWN) as usize);
        assert_eq!(place([0, 0], [120, 40]), [0, 0]);
        assert_eq!(place([119, 39], [120, 40]), [ACROSS - 1, DOWN - 1]);
        assert_eq!(place([-5, 90], [120, 40]), [0, DOWN - 1]);
        assert_eq!(place([5, 9], [0, 0]), [ACROSS - 1, DOWN - 1]);
    }
}
