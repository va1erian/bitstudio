//! Which limits of the PlayStation a scene has.

use rivet_mir::space::FRAME_WORDS;

/// How a scene is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    /// As a PlayStation does: whole faces are drawn from the farthest to the nearest, textures are
    /// spread evenly over the screen, so that they bend on what goes away from the camera, and a
    /// frame has room for [`FRAME_WORDS`].
    #[default]
    Console,
    /// As a PC can: each pixel has a depth, shows what is nearest there, and takes the texel
    /// that belongs to it. There is room for four times as much.
    Pc,
}

impl Look {
    /// The words that a frame may take.
    pub(crate) fn room(self) -> usize {
        match self {
            Look::Console => FRAME_WORDS,
            Look::Pc => 4 * FRAME_WORDS,
        }
    }
}
