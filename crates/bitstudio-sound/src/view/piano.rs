//! A piano, played with the mouse or with the computer's keyboard.

use xui_core::backend::{Event, TextAlign};
use xui_core::geometry::Rect;
use xui_core::message::{Key, MouseButton};

use super::SoundMsg;
use super::surface::{Area, Face, Frame, Reply, cancels, inside};
use crate::model::{KEYS, LOWEST_KEY, word};

/// The width of a white key, in dips.
const WHITE: f32 = 16.0;
/// The white keys of an octave, in semitones from its C.
const WHITES: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];
const OCTAVES: u8 = KEYS / 12;

/// The keys of the computer that play, from a C upwards: the lowest row of
/// letters with the one above it for the black keys, and the same again an
/// octave higher in the upper two rows.
const LOWER: [Key; 12] = [
    Key::Z,
    Key::S,
    Key::X,
    Key::D,
    Key::C,
    Key::V,
    Key::G,
    Key::B,
    Key::H,
    Key::N,
    Key::J,
    Key::M,
];
const UPPER: [Key; 17] = [
    Key::Q,
    Key::DIGIT2,
    Key::W,
    Key::DIGIT3,
    Key::E,
    Key::R,
    Key::DIGIT5,
    Key::T,
    Key::DIGIT6,
    Key::Y,
    Key::DIGIT7,
    Key::U,
    Key::I,
    Key::DIGIT9,
    Key::O,
    Key::DIGIT0,
    Key::P,
];

/// The octave that the computer's keys play first: from C3.
pub(super) const OCTAVE: u8 = 2;

/// The key of the piano that a key of the computer plays, if its lowest row is
/// in `octave`.
pub(super) fn played(key: Key, octave: u8) -> Option<u8> {
    let at = |keys: &[Key]| keys.iter().position(|other| *other == key);
    let semitones = at(&LOWER).or_else(|| at(&UPPER).map(|at| at + 12))?;
    let key = octave * 12 + semitones as u8;
    (key < KEYS).then_some(key)
}

/// The octave after a key that changes it.
pub(super) fn moved(key: Key, octave: u8) -> Option<u8> {
    match key {
        Key::PAGE_UP => Some((octave + 1).min(OCTAVES - 1)),
        Key::PAGE_DOWN => Some(octave.saturating_sub(1)),
        _ => None,
    }
}

pub(super) struct Piano {
    octave: u8,
    held: Option<u8>,
    /// The key of the computer that holds it, unless it is the mouse.
    by: Option<Key>,
    /// Whether there is an instrument to play.
    enabled: bool,
}

impl Default for Piano {
    fn default() -> Piano {
        Piano {
            octave: OCTAVE,
            held: None,
            by: None,
            enabled: false,
        }
    }
}

impl Piano {
    pub fn enable(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn whites(area: Area) -> i32 {
        (area.width / area.px(WHITE)).clamp(1, i32::from(OCTAVES) * 7)
    }

    /// The first octave in view, so that the one that is played is near the
    /// middle.
    fn first(&self, area: Area) -> u8 {
        let shown = (Self::whites(area) / 7) as u8;
        let most = OCTAVES.saturating_sub(shown);
        self.octave
            .saturating_sub(shown.saturating_sub(2) / 2)
            .min(most)
    }

    /// Where a key is, and whether it is black.
    fn place(&self, key: u8, area: Area) -> Option<(Rect, bool)> {
        let octave = i32::from(key / 12) - i32::from(self.first(area));
        let semitone = key % 12;
        let (whites, white) = (Self::whites(area), area.px(WHITE));
        let before = WHITES.iter().filter(|w| **w < semitone).count() as i32;
        let column = octave * 7 + before;
        if octave < 0 || column >= whites {
            return None;
        }
        let left = column * white;
        if WHITES.contains(&semitone) {
            return Some((Rect::new(left, 0, left + white - 1, area.height), false));
        }
        let half = white * 3 / 10;
        let rect = Rect::new(left - half, 0, left + half, area.height * 3 / 5);
        Some((rect, true))
    }

    /// The keys in view, the black ones last, as they lie on top.
    fn keys(&self, area: Area) -> Vec<(u8, Rect, bool)> {
        let keys = (0..KEYS).filter_map(|key| {
            let (rect, black) = self.place(key, area)?;
            Some((key, rect, black))
        });
        let mut keys: Vec<_> = keys.collect();
        keys.sort_by_key(|(_, _, black)| *black);
        keys
    }

    fn hold(&mut self, key: Option<u8>, by: Option<Key>) -> Reply {
        if self.held == key || !self.enabled {
            return Reply::none();
        }
        (self.held, self.by) = (key, by);
        Reply::say(SoundMsg::Key(key))
    }

    fn at(&self, x: i32, y: i32, area: Area) -> Option<u8> {
        let mut keys = self.keys(area).into_iter().rev();
        keys.find(|(_, rect, _)| inside(*rect, x, y)).map(|k| k.0)
    }
}

impl Face for Piano {
    fn paint(&mut self, frame: &mut Frame<'_>) {
        let theme = frame.theme;
        frame.fill(frame.all(), theme.border);
        let (ivory, ebony) = (
            xui_core::Color::hex(0xf4f4f4),
            xui_core::Color::hex(0x26282c),
        );
        for (key, rect, black) in self.keys(frame.area) {
            let plain = if black { ebony } else { ivory };
            let color = match (self.held == Some(key), self.enabled) {
                (true, _) => theme.accent,
                (false, true) => plain,
                (false, false) => plain.lerp(theme.background, 0.6),
            };
            frame.fill(rect, color);
            if key % 12 == 0 {
                let name = Rect::new(
                    rect.left,
                    rect.bottom - frame.px(16.0),
                    rect.right,
                    rect.bottom,
                );
                let mut style = frame.small(ebony);
                style.align = TextAlign::Center;
                frame.text(&word(LOWEST_KEY + key), name, &style);
            }
        }
        if frame.focused {
            // What the computer's keys play.
            let first = self.place(self.octave * 12, frame.area);
            if let Some((rect, _)) = first {
                let right = rect.left + frame.px(WHITE) * 17;
                let line = Rect::new(
                    rect.left,
                    frame.area.height - frame.px(3.0),
                    right.min(frame.area.width),
                    frame.area.height,
                );
                frame.fill(line, theme.accent);
            }
        }
    }

    fn handle(&mut self, event: &Event, area: Area) -> Reply {
        match *event {
            Event::MouseDown {
                x,
                y,
                button: MouseButton::Left,
                ..
            } => self.hold(self.at(x, y, area), None),
            Event::MouseMove { x, y, .. } if self.held.is_some() && self.by.is_none() => {
                match self.at(x, y, area) {
                    Some(key) => self.hold(Some(key), None),
                    None => Reply::none(),
                }
            }
            Event::MouseUp { .. } if self.by.is_none() => self.hold(None, None),
            Event::KeyDown {
                key,
                modifiers,
                repeat,
                system: false,
            } if !modifiers.ctrl && !modifiers.alt => {
                if let Some(octave) = moved(key, self.octave) {
                    self.octave = octave;
                    return Reply::redraw();
                }
                match played(key, self.octave) {
                    Some(played) if repeat <= 1 && self.by != Some(key) => {
                        self.hold(Some(played), Some(key))
                    }
                    _ => Reply::none(),
                }
            }
            Event::KeyUp { key, .. } if self.by == Some(key) => self.hold(None, None),
            _ if cancels(event) => self.hold(None, None),
            _ => Reply::none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xui_core::message::Modifiers;

    const AREA: Area = Area {
        width: 340,
        height: 50,
        dpi: 96,
    };

    #[test]
    fn every_key_is_found_where_it_is() {
        for octave in 0..OCTAVES {
            let piano = Piano {
                octave,
                enabled: true,
                ..Piano::default()
            };
            let keys = piano.keys(AREA);
            assert!(keys.iter().any(|k| k.0 == octave * 12), "{octave}");
            for (key, rect, _) in keys {
                let found = piano.at((rect.left + rect.right) / 2, rect.bottom - 1, AREA);
                // Half of a black key at the edge may be out of view.
                assert_eq!(found, Some(key));
            }
        }
    }

    #[test]
    fn the_computers_keys_play_until_they_are_let_go() {
        let mut piano = Piano::default();
        piano.enable(true);
        let mut send = |key, down: bool, repeat| {
            let modifiers = Modifiers::NONE;
            let event = if down {
                Event::KeyDown {
                    key,
                    modifiers,
                    repeat,
                    system: false,
                }
            } else {
                Event::KeyUp {
                    key,
                    modifiers,
                    system: false,
                }
            };
            piano.handle(&event, AREA).say
        };
        assert_eq!(send(Key::Z, true, 1), Some(SoundMsg::Key(Some(24))));
        assert_eq!(send(Key::Z, true, 2), None);
        assert_eq!(send(Key::W, true, 1), Some(SoundMsg::Key(Some(38))));
        // The one before is let go only now, which ends nothing.
        assert_eq!(send(Key::Z, false, 1), None);
        assert_eq!(send(Key::W, false, 1), Some(SoundMsg::Key(None)));
        send(Key::PAGE_UP, true, 1);
        assert_eq!(send(Key::Z, true, 1), Some(SoundMsg::Key(Some(36))));
        assert_eq!(
            piano.handle(&Event::KillFocus, AREA).say,
            Some(SoundMsg::Key(None))
        );
    }
}
