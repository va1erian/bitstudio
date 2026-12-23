//! Runs a Rivet game in a web page: the same bytecode, picture and sound as on
//! the PC. The page in `page/` drives it and owns the screen, the speakers and
//! the keyboard.

mod keyboard;

use keyboard::Keyboard;
use rivet_machine::Machine;
use rivet_pc::{Image, PcMachine};
use rivet_screen::Look;
use wasm_bindgen::prelude::*;

/// A game and its keyboard.
#[wasm_bindgen]
pub struct Player {
    machine: PcMachine,
    title: String,
    keyboard: Keyboard,
}

#[wasm_bindgen]
impl Player {
    /// Loads a game: the contents of an `.rvx` file.
    ///
    /// # Errors
    ///
    /// When it is not one.
    #[wasm_bindgen(constructor)]
    pub fn new(game: &[u8]) -> Result<Player, String> {
        let image = Image::from_bytes(game).map_err(|e| e.to_string())?;
        Ok(Player {
            title: image.title().to_owned(),
            machine: PcMachine::new(image),
            keyboard: Keyboard::default(),
        })
    }

    /// The name of the game.
    pub fn title(&self) -> String {
        self.title.clone()
    }

    /// The width of the picture in pixels.
    pub fn width(&self) -> u32 {
        self.machine.size().0
    }

    /// The height of the picture in pixels.
    pub fn height(&self) -> u32 {
        self.machine.size().1
    }

    /// A key, by its `KeyboardEvent.code`, goes down or up. Says whether it is
    /// one that games use.
    pub fn key(&mut self, code: &str, down: bool) -> bool {
        self.keyboard.set(code, down)
    }

    /// Lets go of all keys, for when the page loses the keyboard.
    pub fn release(&mut self) {
        self.keyboard = Keyboard::default();
    }

    /// Runs the game for 1/60 s.
    ///
    /// # Errors
    ///
    /// When the program failed. It stays stopped.
    pub fn step(&mut self) -> Result<(), String> {
        let pads = self.keyboard.pads();
        self.machine.step(pads).map_err(|e| e.to_string())
    }

    /// The picture as RGBA bytes.
    pub fn picture(&self) -> Vec<u8> {
        self.machine.picture().to_vec()
    }

    /// The sound since the last call, 48 000 pairs of a left and a right
    /// sample a second.
    pub fn sound(&mut self) -> Vec<f32> {
        let mut samples = Vec::new();
        self.machine.take_audio(&mut samples);
        samples.concat()
    }

    /// The lines the game logged since the last call.
    pub fn log(&mut self) -> Vec<String> {
        self.machine.take_log()
    }

    /// The uniforms of the shader for a canvas of this size.
    pub fn uniforms(&self, width: u32, height: u32, crt: bool, whole: bool) -> Vec<f32> {
        let look = Look { crt, whole };
        rivet_screen::uniforms((width, height), self.machine.size(), look).to_vec()
    }
}

/// The vertex shader in GLSL ES 3.00.
#[wasm_bindgen]
pub fn vertex_shader() -> String {
    include_str!(concat!(env!("OUT_DIR"), "/corner.glsl")).to_owned()
}

/// The fragment shader in GLSL ES 3.00.
#[wasm_bindgen]
pub fn fragment_shader() -> String {
    include_str!(concat!(env!("OUT_DIR"), "/pixel.glsl")).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_is_no_game_is_refused() {
        assert!(Player::new(b"").is_err());
        assert!(Player::new(&[0xFF; 100]).is_err());
    }

    #[test]
    fn the_shaders_are_for_webgl() {
        for shader in [vertex_shader(), fragment_shader()] {
            assert!(shader.starts_with("#version 300 es\n"), "{shader}");
        }
        assert!(fragment_shader().contains("uniform highp sampler2D"));
    }
}
