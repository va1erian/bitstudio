//! Showing the picture of a game: where it goes in a window, and the shader
//! that draws it, plain or like an old television.
//!
//! The same shader runs in the PC player, through [`gpu`], and translated to
//! GLSL in the web player.

#[cfg(feature = "gpu")]
pub mod gpu;
mod place;

pub use place::{Place, place};

/// The shader, in WGSL: vertex stage `corner` (three vertices, no buffers) and
/// fragment stage `pixel`. Binding 0 is [`uniforms`], binding 1 the picture.
pub const SHADER: &str = include_str!("screen.wgsl");

/// How the picture is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// As on a cathode ray tube, or plain pixels.
    pub crt: bool,
    /// Enlarge by whole factors only, or as far as the window allows.
    pub whole: bool,
}

impl Default for Look {
    fn default() -> Look {
        Look {
            crt: true,
            whole: true,
        }
    }
}

/// What the shader has to know to show a picture of `picture` pixels in a
/// window: its `Screen` structure.
pub fn uniforms(window: (u32, u32), picture: (u32, u32), look: Look) -> [f32; 12] {
    let place = place(window, picture, look.whole);
    let crt = if look.crt { 1.0 } else { 0.0 };
    [
        window.0 as f32,
        window.1 as f32,
        crt,
        0.0,
        place.left as f32,
        place.top as f32,
        place.width as f32,
        place.height as f32,
        picture.0 as f32,
        picture.1 as f32,
        0.0,
        0.0,
    ]
}
