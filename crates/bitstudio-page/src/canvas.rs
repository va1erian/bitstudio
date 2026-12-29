//! Pictures on a canvas of the page, which the browser enlarges.

use wasm_bindgen::prelude::*;
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

/// A canvas in the page that shows a small picture enlarged. Painting that many pixels
/// in the program would take longer than a frame on a fine display.
pub struct Canvas {
    shown: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    /// The picture in its own size.
    picture: HtmlCanvasElement,
    picture_context: CanvasRenderingContext2d,
}

fn context(canvas: &HtmlCanvasElement) -> Option<CanvasRenderingContext2d> {
    let context = canvas.get_context("2d").ok().flatten()?;
    context.dyn_into().ok()
}

impl Canvas {
    /// The canvas that has the number `handle` as its `data-raw-handle`.
    pub fn find(handle: u32) -> Option<Canvas> {
        let document = web_sys::window()?.document()?;
        let selector = format!("canvas[data-raw-handle=\"{handle}\"]");
        let shown = document.query_selector(&selector).ok()??;
        let shown: HtmlCanvasElement = shown.dyn_into().ok()?;
        let picture = document.create_element("canvas").ok()?;
        let picture: HtmlCanvasElement = picture.dyn_into().ok()?;
        Some(Canvas {
            context: context(&shown)?,
            picture_context: context(&picture)?,
            shown,
            picture,
        })
    }

    /// Whether it is to be seen: it is hidden while something lies over it.
    pub fn visible(&self) -> bool {
        self.shown.is_connected() && !self.shown.hidden()
    }

    /// Its size in pixels of the display.
    pub fn size(&self) -> (u32, u32) {
        (self.shown.width(), self.shown.height())
    }

    /// Shows the RGBA picture `pixels` in the area `to`, which is its left, top, width
    /// and height, and nothing around it.
    ///
    /// # Errors
    ///
    /// When the browser refuses, or `pixels` are not so many.
    pub fn show(&self, pixels: &[u8], size: (u32, u32), to: [f64; 4]) -> Result<(), JsValue> {
        if (self.picture.width(), self.picture.height()) != size {
            self.picture.set_width(size.0);
            self.picture.set_height(size.1);
        }
        let image = ImageData::new_with_u8_clamped_array_and_sh(Clamped(pixels), size.0, size.1)?;
        self.picture_context.put_image_data(&image, 0.0, 0.0)?;
        let (width, height) = self.size();
        self.context
            .clear_rect(0.0, 0.0, f64::from(width), f64::from(height));
        // A canvas forgets this when its size changes.
        self.context.set_image_smoothing_enabled(false);
        let [x, y, width, height] = to;
        self.context
            .draw_image_with_html_canvas_element_and_dw_and_dh(&self.picture, x, y, width, height)
    }

    /// Shows nothing.
    pub fn clear(&self) {
        let (width, height) = self.size();
        self.context
            .clear_rect(0.0, 0.0, f64::from(width), f64::from(height));
    }
}
