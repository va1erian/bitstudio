//! The pure drawing model: no `Ui`, no backend, no platform.

mod arrangement;
mod bitmap;
mod blend;
mod damage;
mod fill;
mod format;
mod history;
mod image;
mod ops;
mod rect;
mod selection;
mod swatches;

mod document;
mod tool;

pub mod text;
pub mod tools;

pub use arrangement::{Arrangement, Block, COLUMNS, Place, ROWS, TILE};
pub use bitmap::{Bitmap, MAX_SIDE, MIN_SIDE, Pixel, WHITE};
pub use blend::{div255, source_over};
pub use damage::Damage;
pub use document::{Model, TextKey};
pub use format::{Format, open as open_file};
pub use history::{DEFAULT_CAP, Edit, History, LayerCommand};
pub use image::{
    BACKGROUND, BudgetError, Document, Layer, LayerProps, MEMORY_BUDGET, Reserved, check_budget,
    required_bytes,
};
pub use ops::{
    Adjustment, Anchor, CanvasFill, Flip, Resample, Turn, box_fit, flipped_h, flipped_v,
    map_rect_masked, placed, resample, rotated_180, rotated_ccw, rotated_cw,
};
pub use rect::Rect;
pub(crate) use selection::mix_by;
pub use selection::{CombineMode, Edge, Selection};
pub use swatches::{DEFAULT_SWATCHES, MOST_SWATCHES, Swatches};
pub use tool::{Mods, SIZES, Side, Tool};

#[cfg(test)]
mod tests;
