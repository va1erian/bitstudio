//! Pictures on a canvas of the page, which the browser enlarges.

use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

/// The size of the picture that is on a canvas, and that of its place then, in pixels of the
/// display.
type Held = [(u32, u32); 2];

/// A canvas in the page that shows a small picture enlarged.
///
/// It has only as many pixels as the picture, and the style sheet enlarges them. A canvas
/// with those of the display would be 27 MB on a 4K one, for the browser to fill and to pass
/// on with each frame. Whoever placed the element gives it a size and a place; its margins move
/// it from there to where the picture goes.
pub struct Canvas {
    element: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    held: Rc<Cell<Option<Held>>>,
    /// Hears that the browser lost what is on it, as when the graphics driver starts anew.
    _lost: Closure<dyn Fn()>,
}

/// Pixels of the display for each of the style sheet, within the limits of xui (`dom::scale` in
/// xui-canvas), whose sizes in pixels they are to match.
fn scale() -> f64 {
    let scale = web_sys::window().map_or(1.0, |window| window.device_pixel_ratio());
    scale.clamp(0.25, 8.0)
}

impl Canvas {
    /// The canvas that has the number `handle` as its `data-raw-handle`.
    /// `lost` is called when the picture on it is gone without anyone here having done so.
    pub fn find(handle: u32, lost: impl Fn() + 'static) -> Option<Canvas> {
        let document = web_sys::window()?.document()?;
        let selector = format!("canvas[data-raw-handle=\"{handle}\"]");
        let element = document.query_selector(&selector).ok()??;
        let element: HtmlCanvasElement = element.dyn_into().ok()?;
        let context = element.get_context("2d").ok().flatten()?;
        let style = element.style();
        style.set_property("image-rendering", "pixelated").ok()?;
        let held = Rc::new(Cell::new(None));
        let forgotten = held.clone();
        let on_lost = Closure::<dyn Fn()>::new(move || {
            forgotten.set(None);
            lost();
        });
        let hears = on_lost.as_ref().unchecked_ref();
        (element.add_event_listener_with_callback("contextlost", hears)).ok()?;
        Some(Canvas {
            context: context.dyn_into().ok()?,
            element,
            held,
            _lost: on_lost,
        })
    }

    /// Whether it is to be seen: it is hidden while something lies over it.
    pub fn visible(&self) -> bool {
        self.element.is_connected() && !self.element.hidden()
    }

    /// Whether the last picture is still to be seen on it, now that there are `size` pixels of
    /// the display for the element. Whoever places it anew empties it.
    pub fn holds(&self, size: (u32, u32)) -> bool {
        let pixels = (self.element.width(), self.element.height());
        self.visible() && self.held.get() == Some([pixels, size])
    }

    /// Shows the RGBA picture `pixels` in the area `to` of the place of the element, which has
    /// `size` pixels of the display. `to` is the left, top, right and bottom of it in these.
    ///
    /// # Errors
    ///
    /// When the browser refuses, or `pixels` are not so many as `picture` says.
    pub fn show(
        &self,
        pixels: &[u8],
        picture: (u32, u32),
        size: (u32, u32),
        to: [i32; 4],
    ) -> Result<(), JsValue> {
        let image =
            ImageData::new_with_u8_clamped_array_and_sh(Clamped(pixels), picture.0, picture.1)?;
        if (self.element.width(), self.element.height()) != picture {
            self.element.set_width(picture.0);
            self.element.set_height(picture.1);
        }
        self.stretch(to)?;
        self.context.put_image_data(&image, 0.0, 0.0)?;
        self.held.set(Some([picture, size]));
        Ok(())
    }

    /// Has the element fill `to`. The browser does nothing where that is what it does.
    fn stretch(&self, to: [i32; 4]) -> Result<(), JsValue> {
        let scale = scale();
        let [left, top, right, bottom] = to.map(f64::from);
        let lengths = [
            ("margin-left", left),
            ("margin-top", top),
            ("width", right - left),
            ("height", bottom - top),
        ];
        let style = self.element.style();
        lengths.iter().try_for_each(|(name, length)| {
            style.set_property(name, &format!("{}px", length / scale))
        })
    }

    /// Shows nothing.
    pub fn clear(&self) {
        self.held.set(None);
        let (width, height) = (self.element.width(), self.element.height());
        self.context
            .clear_rect(0.0, 0.0, f64::from(width), f64::from(height));
    }
}
