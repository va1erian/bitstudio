//! A message that holds the game back, and what ends it.

use super::message;
use crate::{Button, Pad};

/// The frames for which the closing screen is shown before closing again counts,
/// so that a double press does not pass it by unread.
pub(super) const READING_FRAMES: u32 = 30;

/// How far the press of Start that ends a notice has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    /// Start may still be held from the game: it has to be let go first.
    Stale,
    Awaited,
    Down,
}

/// What a notice is about, which decides what ends it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum About {
    /// A saved game that was not read, before the game begins.
    Unread,
    /// A save that failed during play.
    Unsaved,
    /// A save that failed as the window was closing. Only closing again ends it.
    Leaving,
}

/// A screen that stays until the player has answered it.
pub(super) struct Notice {
    picture: Vec<u8>,
    about: About,
    press: Press,
    /// The frames it has been on the screen.
    frames: u32,
}

impl Notice {
    /// See [`message::unread`].
    pub(super) fn unread(size: (u32, u32), problem: &str, loaded: bool) -> Notice {
        Notice::new(About::Unread, message::unread(size, problem, loaded))
    }

    pub(super) fn unsaved(size: (u32, u32), problem: &str) -> Notice {
        Notice::new(About::Unsaved, message::unsaved(size, problem))
    }

    pub(super) fn leaving(size: (u32, u32), problem: &str) -> Notice {
        Notice::new(About::Leaving, message::leaving(size, problem))
    }

    fn new(about: About, picture: Vec<u8>) -> Notice {
        Notice {
            picture,
            about,
            press: Press::Stale,
            frames: 0,
        }
    }

    pub(super) fn about(&self) -> About {
        self.about
    }

    pub(super) fn picture(&self) -> &[u8] {
        &self.picture
    }

    /// Whether it has been up long enough to be read.
    pub(super) fn seen(&self) -> bool {
        self.frames >= READING_FRAMES
    }

    /// Takes the pads of one frame, and says whether that ends the notice: Start,
    /// of either player, pressed and let go.
    pub(super) fn answered(&mut self, pads: [Pad; 2]) -> bool {
        self.frames = self.frames.saturating_add(1);
        if self.about == About::Leaving {
            return false;
        }
        let held = pads.iter().any(|pad| pad.held(Button::Start));
        match (self.press, held) {
            (Press::Stale, false) => self.press = Press::Awaited,
            (Press::Awaited, true) => self.press = Press::Down,
            (Press::Down, false) => return true,
            _ => {}
        }
        false
    }
}
