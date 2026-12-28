//! The line on the first frames of a game that says where the settings are and how to begin again.

use super::canvas::{Canvas, WHITE};

/// How long it can be read: five seconds.
const FRAMES: u32 = 300;
const TEXT: &str = "F1: settings  F5: reset";

/// Counts the frames for which the line is still up.
pub(super) struct Reminder {
    left: u32,
}

impl Default for Reminder {
    fn default() -> Reminder {
        Reminder { left: FRAMES }
    }
}

impl Reminder {
    /// One frame of the game has been shown.
    pub(super) fn frame(&mut self) {
        self.left = self.left.saturating_sub(1);
    }

    /// The player knows.
    pub(super) fn dismiss(&mut self) {
        self.left = 0;
    }

    pub(super) fn is_up(&self) -> bool {
        self.left > 0
    }

    /// `picture`, of `size`, with the line at the top.
    pub(super) fn over(&self, size: (u32, u32), picture: &[u8]) -> Vec<u8> {
        let mut canvas = Canvas::over(size, picture.to_vec());
        let width = TEXT.len() * 8;
        let left = (size.0 as usize).saturating_sub(width) / 2;
        // Clear of the round corners of a television, and of the bottom, where a title
        // asks for Start.
        let top = 9;
        canvas.fill((left.saturating_sub(4), top - 3), (width + 8, 13), [0; 3]);
        canvas.write((left, top), TEXT, WHITE);
        canvas.into_pixels()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_by_itself_or_when_dismissed() {
        let mut reminder = Reminder::default();
        for _ in 0..FRAMES {
            assert!(reminder.is_up());
            reminder.frame();
        }
        assert!(!reminder.is_up());
        let mut reminder = Reminder::default();
        reminder.dismiss();
        assert!(!reminder.is_up());
    }

    #[test]
    fn it_leaves_the_rest_of_the_picture_alone() {
        let game = vec![7; 256 * 224 * 4];
        let shown = Reminder::default().over((256, 224), &game);
        assert_eq!(shown[24 * 256 * 4..], game[24 * 256 * 4..]);
        assert!(shown.chunks(4).any(|p| p == [255; 4]));
        for (width, height) in [(0, 0), (1, 1), (40, 9)] {
            let game = vec![7; (width * height * 4) as usize];
            assert_eq!(
                Reminder::default().over((width, height), &game).len(),
                game.len()
            );
        }
    }
}
