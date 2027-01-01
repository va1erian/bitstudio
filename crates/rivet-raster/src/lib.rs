//! Draws meshes as the PlayStation does: corners on whole pixels, 15 bits of colour, and
//! no depth but the order in which faces are drawn. A [`Look`] says whether it also has the limits
//! of the console: that order, textures that bend, and room for so many faces.
//!
//! [`Scene`] takes the operations of 3D projects and draws a [`Picture`]. It is for the PC
//! and for editors. The emulator of the PlayStation has a renderer of its own, so that
//! a mistake in one of them shows when they are compared. What is known about the
//! console has its sources in `docs/ps1-hardware.md`.

mod cut;
mod depth;
mod face;
mod flat;
mod fog;
mod lamp;
mod light;
mod look;
mod near;
mod order;
mod scene;
mod sheet;
mod triangle;
mod view;

pub use flat::Part;
pub use look::Look;
pub use order::{Order, SIDES, Standing, order};
pub use scene::{Lit, Scene};

/// The colours of a picture, 15 bits each as the PlayStation has them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    width: usize,
    height: usize,
    pixels: Vec<u16>,
}

impl Picture {
    /// A black one.
    pub fn new(width: u16, height: u16) -> Picture {
        let (width, height) = (usize::from(width), usize::from(height));
        Picture {
            width,
            height,
            pixels: vec![0; width * height],
        }
    }

    /// Gives all of it one colour.
    pub fn clear(&mut self, color: u16) {
        self.pixels.fill(color);
    }

    /// The pixels, row by row.
    pub fn pixels(&self) -> &[u16] {
        &self.pixels
    }

    /// Gives a pixel a colour, if it is there.
    pub fn set(&mut self, x: i32, y: i32, color: u16) {
        self.change(x, y, |_| color);
    }

    /// Makes another colour of that of a pixel, if it is there.
    fn change(&mut self, x: i32, y: i32, color: impl FnOnce(u16) -> u16) {
        let inside = |at: i32, size: usize| usize::try_from(at).ok().filter(|at| *at < size);
        if let (Some(x), Some(y)) = (inside(x, self.width), inside(y, self.height)) {
            let pixel = &mut self.pixels[y * self.width + x];
            *pixel = color(*pixel);
        }
    }
}
