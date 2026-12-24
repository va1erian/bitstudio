//! Where the parts of the Colors panel are.

use xui_core::Dip;
use xui_core::geometry::{Point, Rect};

/// Padding around the panel's content.
const PAD: Dip = Dip(8.0);
/// One palette cell.
const CELL: Dip = Dip(18.0);
/// One side of a primary/secondary swatch.
const SWATCH: Dip = Dip(30.0);
/// How far the secondary swatch sits down and right of the primary.
const OFFSET: Dip = Dip(14.0);
/// One side of the swap and reset buttons.
const BUTTON: Dip = Dip(22.0);

/// What a point of the panel hits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hit {
    /// The primary swatch.
    Primary,
    /// The secondary swatch.
    Secondary,
    /// The swap button.
    Swap,
    /// The reset button.
    Reset,
    /// The button that adds the primary colour to the palette.
    Add,
    /// The button that opens the saved palettes.
    Library,
    /// A palette colour.
    Color(usize),
}

/// The panel's rectangles for a given placed rect and DPI.
pub(super) struct Geometry {
    pub bounds: Rect,
    pub dpi: u32,
    /// How many colours the palette has.
    pub colors: usize,
}

impl Geometry {
    fn px(&self, dip: Dip) -> i32 {
        dip.to_px(self.dpi).value().max(1)
    }

    fn square(&self, left: i32, top: i32, side: Dip) -> Rect {
        let side = self.px(side);
        Rect::new(
            self.bounds.left + left,
            self.bounds.top + top,
            self.bounds.left + left + side,
            self.bounds.top + top + side,
        )
    }

    /// The primary swatch, in front.
    pub fn primary(&self) -> Rect {
        self.square(self.px(PAD), self.px(PAD), SWATCH)
    }

    /// The secondary swatch, behind and down-right of the primary.
    pub fn secondary(&self) -> Rect {
        let at = self.px(PAD) + self.px(OFFSET);
        self.square(at, at, SWATCH)
    }

    /// The swap button, right of the swatches at the top.
    pub fn swap(&self) -> Rect {
        let left = self.px(PAD) + self.px(OFFSET) + self.px(SWATCH) + self.px(PAD);
        self.square(left, self.px(PAD), BUTTON)
    }

    /// The reset button, below the swap button.
    pub fn reset(&self) -> Rect {
        let swap = self.swap();
        let gap = self.px(PAD) / 2;
        Rect::new(
            swap.left,
            swap.bottom + gap,
            swap.right,
            swap.bottom + gap + self.px(BUTTON),
        )
    }

    /// The button beside `button`, right of it.
    fn beside(&self, button: Rect) -> Rect {
        let step = button.width() + self.px(PAD) / 2;
        Rect::new(
            button.left + step,
            button.top,
            button.right + step,
            button.bottom,
        )
    }

    /// The button that adds a colour, right of the swap button.
    pub fn add(&self) -> Rect {
        self.beside(self.swap())
    }

    /// The button of the saved palettes, right of the reset button.
    pub fn library(&self) -> Rect {
        self.beside(self.reset())
    }

    /// The bottom of the header: the secondary swatch plus padding.
    pub fn header_bottom(&self) -> i32 {
        self.secondary().bottom + self.px(PAD)
    }

    pub fn columns(&self) -> i32 {
        ((self.bounds.width() - 2 * self.px(PAD)) / self.px(CELL)).max(1)
    }

    /// Palette colour `index`'s cell.
    pub fn color(&self, index: usize) -> Option<Rect> {
        if index >= self.colors {
            return None;
        }
        let cell = self.px(CELL);
        let columns = self.columns();
        let row = index as i32 / columns;
        let column = index as i32 % columns;
        let left = self.bounds.left + self.px(PAD) + column * cell;
        let top = self.header_bottom() + row * cell;
        Some(Rect::new(left, top, left + cell, top + cell))
    }

    /// The height the panel needs at its width.
    pub fn height(&self) -> i32 {
        let rows = (self.colors as i32 + self.columns() - 1) / self.columns();
        self.header_bottom() - self.bounds.top + rows * self.px(CELL) + self.px(PAD)
    }

    /// What `point` hits. The primary swatch is in front of the secondary.
    pub fn hit(&self, point: Point) -> Option<Hit> {
        let fixed = [
            (self.primary(), Hit::Primary),
            (self.secondary(), Hit::Secondary),
            (self.swap(), Hit::Swap),
            (self.reset(), Hit::Reset),
            (self.add(), Hit::Add),
            (self.library(), Hit::Library),
        ];
        if let Some((_, hit)) = fixed.into_iter().find(|(rect, _)| rect.contains(point)) {
            return Some(hit);
        }
        (0..self.colors).find_map(|index| {
            self.color(index)
                .filter(|rect| rect.contains(point))
                .map(|_| Hit::Color(index))
        })
    }
}
