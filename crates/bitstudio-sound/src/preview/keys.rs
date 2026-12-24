//! Which key of the keyboard sounds in each frame.

/// The frames a key sounds at least, however short it is tapped. A tap may be
/// over before its program is even built.
const TAP: u32 = 8;
/// The frames the last key sounds again when the instrument has changed.
const AGAIN: u32 = 30;
/// The frames without a sound after which nobody seems to be playing.
const IDLE: u32 = 300;

/// The state of a keyboard.
#[derive(Clone, Copy, Debug)]
pub(super) struct Keys {
    held: Option<u8>,
    /// The key pressed last.
    last: u8,
    /// The frames for which it still sounds although it is not held.
    left: u32,
    /// Whether it must be let go for a frame, to be struck again.
    gap: bool,
    idle: u32,
}

impl Keys {
    /// A keyboard whose key `last` sounds when the instrument changes.
    pub fn new(last: u8) -> Keys {
        Keys {
            held: None,
            last,
            left: 0,
            gap: false,
            idle: 0,
        }
    }

    /// `key` is held now, or none.
    pub fn press(&mut self, key: Option<u8>) {
        self.held = key;
        if let Some(key) = key {
            self.gap = self.left > 0 && key == self.last;
            self.last = key;
            self.left = TAP;
        }
    }

    /// The instrument has changed. A key that is held is struck again by the new
    /// program.
    pub fn changed(&mut self) {
        self.gap = false;
        self.left = self.left.max(AGAIN);
    }

    /// The key that sounds in the next frame.
    pub fn next(&mut self) -> Option<u8> {
        if std::mem::take(&mut self.gap) {
            return None;
        }
        let key = self.held.or((self.left > 0).then_some(self.last));
        self.left = self.left.saturating_sub(1);
        self.idle = if key.is_some() { 0 } else { self.idle + 1 };
        key
    }

    pub fn idle(&self) -> bool {
        self.idle > IDLE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_is_heard_and_a_key_struck_twice() {
        let mut keys = Keys::new(36);
        assert_eq!(keys.next(), None);
        keys.press(Some(5));
        keys.press(None);
        let sounding = (0..20).filter(|_| keys.next() == Some(5)).count();
        assert_eq!(sounding, TAP as usize);
        keys.press(Some(5));
        assert_eq!(keys.next(), Some(5));
        keys.press(None);
        keys.press(Some(5));
        assert_eq!([keys.next(), keys.next()], [None, Some(5)]);
    }

    #[test]
    fn a_change_is_heard_on_the_last_key() {
        let mut keys = Keys::new(36);
        keys.changed();
        assert_eq!(keys.next(), Some(36));
        for _ in 0..AGAIN + IDLE {
            assert!(!keys.idle());
            keys.next();
        }
        assert!(keys.idle());
    }
}
