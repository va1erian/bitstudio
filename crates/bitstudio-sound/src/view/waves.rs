//! The harmonics of the waves of an instrument, as bars to draw.

use rivet_mir::instruments::{MAX_HARMONICS, MAX_LEVEL};
use xui_core::backend::{Event, TextAlign};
use xui_core::geometry::Rect;
use xui_core::message::{Key, MouseButton};

use super::msg::Shape;
use super::surface::{Area, Face, Frame, Reply, cancels, inside};
use super::{Look, SoundMsg};
use crate::model::waves_text;
use crate::text::{Edit, Place};

/// The harmonics that the Super Nintendo plays; the PC plays more.
pub(super) const SNES_HARMONICS: usize = 31;
/// The height of the numbers of the waves, in dips.
const TABS: f32 = 20.0;

impl Shape {
    /// The levels of its harmonics.
    pub(super) fn levels(self) -> Vec<u8> {
        let top = f32::from(MAX_LEVEL);
        let level = |harmonic: usize| {
            let odd = harmonic % 2 == 1;
            let n = harmonic as f32;
            match self {
                Shape::Sine if harmonic == 1 => top,
                Shape::Saw => top / n,
                Shape::Square if odd => top / n,
                Shape::Triangle if odd => top / (n * n),
                Shape::Organ if matches!(harmonic, 1 | 2 | 3 | 4 | 6 | 8) => top / n.sqrt(),
                _ => 0.0,
            }
        };
        let levels = (1..=SNES_HARMONICS).map(|harmonic| level(harmonic).round() as u8);
        trimmed(levels.collect())
    }
}

/// Without the silent harmonics at the end; one is always left.
fn trimmed(mut levels: Vec<u8>) -> Vec<u8> {
    let count = levels.iter().rposition(|level| *level > 0).unwrap_or(0) + 1;
    levels.truncate(count);
    levels
}

/// The change that gives an instrument these waves.
pub(super) fn edit(place: &Place, waves: &[Vec<u8>]) -> Edit {
    Edit::string(place.clone(), "waves", &waves_text(waves))
}

/// The waves of an instrument, one of them with its harmonics.
#[derive(Default)]
pub(super) struct Harmonics {
    place: Option<Place>,
    waves: Vec<Vec<u8>>,
    /// The wave that is shown.
    at: usize,
    /// The harmonic that the keys change.
    cursor: usize,
    /// The waves as drawn so far, and the harmonic under the pointer.
    drawn: Option<(Vec<Vec<u8>>, usize)>,
    read_only: bool,
}

impl Harmonics {
    pub fn show(&mut self, place: &Place, waves: &[Vec<u8>], at: usize, read_only: bool) {
        self.place = Some(place.clone());
        self.waves = waves.to_vec();
        (self.at, self.read_only) = (at, read_only);
    }

    fn tab(&self, at: usize, area: Area) -> Rect {
        let count = self.waves.len().max(1) as i32;
        let width = (area.width / count).min(area.px(28.0));
        let left = width * at as i32;
        Rect::new(left, 0, left + width - 2, area.px(TABS) - 2)
    }

    /// Where the bars are, above the line with their numbers.
    fn body(area: Area) -> Rect {
        Rect::new(0, area.px(TABS), area.width, area.height - area.px(14.0))
    }

    fn column(harmonic: usize, area: Area) -> (i32, i32) {
        let x = |at: usize| (at as i32 * area.width) / MAX_HARMONICS as i32;
        (x(harmonic), x(harmonic + 1))
    }

    fn harmonic(x: i32, area: Area) -> usize {
        let at = |harmonic: &usize| x < Self::column(*harmonic, area).1;
        (0..MAX_HARMONICS).find(at).unwrap_or(MAX_HARMONICS - 1)
    }

    fn level(y: i32, area: Area) -> u8 {
        let body = Self::body(area);
        let part = (body.bottom - y) as f32 / body.height().max(1) as f32;
        (part.clamp(0.0, 1.0) * f32::from(MAX_LEVEL)).round() as u8
    }

    /// The waves with other levels for some harmonics of the one shown.
    fn with(&self, harmonics: std::ops::RangeInclusive<usize>, level: u8) -> Vec<Vec<u8>> {
        let drawn = self.drawn.as_ref().map(|(waves, _)| waves);
        let mut waves = drawn.unwrap_or(&self.waves).clone();
        if let Some(wave) = waves.get_mut(self.at) {
            wave.resize(wave.len().max(harmonics.end() + 1), 0);
            wave[harmonics].fill(level);
            *wave = trimmed(std::mem::take(wave));
        }
        waves
    }

    fn say(&self, waves: &[Vec<u8>], done: bool) -> Reply {
        match &self.place {
            Some(place) => Reply::say(SoundMsg::edit(vec![edit(place, waves)], done)),
            None => Reply::none(),
        }
    }

    fn draw(&mut self, x: i32, y: i32, area: Area) -> Reply {
        let harmonic = Self::harmonic(x, area);
        // A quick pointer leaves harmonics out.
        let from = self.drawn.as_ref().map_or(harmonic, |(_, last)| *last);
        let range = from.min(harmonic)..=from.max(harmonic);
        let waves = self.with(range, Self::level(y, area));
        let same = self.drawn.as_ref().is_some_and(|(old, _)| *old == waves);
        self.cursor = harmonic;
        self.drawn = Some((waves.clone(), harmonic));
        if same {
            return Reply::none();
        }
        self.say(&waves, false)
    }

    fn press(&mut self, x: i32, y: i32, area: Area) -> Reply {
        let tab = (0..self.waves.len()).find(|at| inside(self.tab(*at, area), x, y));
        if let Some(at) = tab {
            return Reply::say(SoundMsg::Look(Look::Wave(at)));
        }
        if self.read_only || !inside(Self::body(area), x, y) {
            return Reply::none();
        }
        self.draw(x, y, area)
    }

    fn key(&mut self, key: Key) -> Reply {
        let wave = self.waves.get(self.at);
        let level = wave.and_then(|w| w.get(self.cursor)).copied().unwrap_or(0);
        let level = match key {
            Key::LEFT => {
                self.cursor = self.cursor.saturating_sub(1);
                return Reply::redraw();
            }
            Key::RIGHT => {
                self.cursor = (self.cursor + 1).min(MAX_HARMONICS - 1);
                return Reply::redraw();
            }
            Key::TAB => return Reply::none(),
            Key::PAGE_UP => return self.other(self.at.saturating_sub(1)),
            Key::PAGE_DOWN => return self.other(self.at + 1),
            Key::UP => level.saturating_add(3).min(MAX_LEVEL),
            Key::DOWN => level.saturating_sub(3),
            Key::HOME => MAX_LEVEL,
            Key::END | Key::DELETE => 0,
            _ => return Reply::none(),
        };
        if self.read_only {
            return Reply::none();
        }
        let waves = self.with(self.cursor..=self.cursor, level);
        self.say(&waves, true)
    }

    fn other(&self, wave: usize) -> Reply {
        Reply::say(SoundMsg::Look(Look::Wave(wave)))
    }
}

impl Face for Harmonics {
    fn paint(&mut self, frame: &mut Frame<'_>) {
        let theme = frame.theme;
        for at in 0..self.waves.len() {
            let tab = self.tab(at, frame.area);
            let chosen = at == self.at;
            frame.round(
                tab,
                if chosen {
                    theme.accent
                } else {
                    theme.background
                },
            );
            let color = if chosen {
                theme.text_on_accent
            } else {
                theme.text_secondary
            };
            let mut style = frame.small(color);
            style.align = TextAlign::Center;
            frame.text(&(at + 1).to_string(), tab, &style);
        }
        let body = Self::body(frame.area);
        frame.fill(body, theme.background);
        let levels = self.waves.get(self.at).map_or(&[][..], Vec::as_slice);
        for harmonic in 0..MAX_HARMONICS {
            let (left, right) = Self::column(harmonic, frame.area);
            let level = i32::from(levels.get(harmonic).copied().unwrap_or(0));
            let top = body.bottom - level * body.height() / i32::from(MAX_LEVEL);
            // Dimmed is what only the PC plays.
            let color = if harmonic < SNES_HARMONICS {
                theme.accent
            } else {
                theme.accent.lerp(theme.background, 0.6)
            };
            frame.fill(Rect::new(left, top, right - 1, body.bottom), color);
            if frame.focused && harmonic == self.cursor {
                frame.outline(
                    Rect::new(left, body.top, right, body.bottom),
                    theme.border_focused,
                );
            }
        }
        let numbers = Rect::new(0, body.bottom, frame.area.width, frame.area.height);
        let style = frame.small(theme.text_secondary);
        for harmonic in [0, 7, 15, 23, SNES_HARMONICS] {
            let (left, _) = Self::column(harmonic, frame.area);
            let text = match harmonic {
                SNES_HARMONICS => "only on PC".to_owned(),
                _ => (harmonic + 1).to_string(),
            };
            frame.text(
                &text,
                Rect::new(left, numbers.top, numbers.right, numbers.bottom),
                &style,
            );
        }
    }

    fn handle(&mut self, event: &Event, area: Area) -> Reply {
        match *event {
            Event::MouseDown {
                x,
                y,
                button: MouseButton::Left,
                ..
            } => self.press(x, y, area),
            Event::MouseMove { x, y, .. } if self.drawn.is_some() => self.draw(x, y, area),
            Event::MouseUp { .. } => match self.drawn.take() {
                Some((waves, _)) => self.say(&waves, true),
                None => Reply::none(),
            },
            Event::KeyDown {
                key,
                system: false,
                modifiers,
                ..
            } if !modifiers.ctrl => self.key(key),
            _ if cancels(event) && self.drawn.take().is_some() => Reply::say(SoundMsg::Revert),
            _ => Reply::none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::Item;
    use xui_core::message::Modifiers;

    const AREA: Area = Area {
        width: 630,
        height: 134,
        dpi: 96,
    };

    fn mouse(harmonics: &mut Harmonics, x: i32, y: i32, down: Option<bool>) -> Option<String> {
        let (button, modifiers) = (MouseButton::Left, Modifiers::NONE);
        let event = match down {
            Some(true) => Event::MouseDown {
                x,
                y,
                button,
                modifiers,
            },
            Some(false) => Event::MouseUp {
                x,
                y,
                button,
                modifiers,
            },
            None => Event::MouseMove { x, y, modifiers },
        };
        match harmonics.handle(&event, AREA).say? {
            SoundMsg::Edit { edits, done, .. } => match &edits[..] {
                [Edit::Set(_, _, text)] => Some(format!("{text} {done}")),
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_line_is_drawn_across_the_harmonics() {
        let mut harmonics = Harmonics::default();
        let place = Place::of(Item::Instrument("I".into())).block(0);
        harmonics.show(&place, &[vec![9], vec![50, 20, 10]], 1, false);
        let drawn = mouse(&mut harmonics, 5, 20, Some(true));
        assert_eq!(drawn.unwrap(), "\"9 | 99 20 10\" false");
        // From the first to the fourth without anything between.
        let drawn = mouse(&mut harmonics, 35, 70, None);
        assert_eq!(drawn.unwrap(), "\"9 | 50 50 50 50\" false");
        assert_eq!(mouse(&mut harmonics, 36, 70, None), None);
        let drawn = mouse(&mut harmonics, 35, 119, None);
        assert_eq!(drawn.unwrap(), "\"9 | 50 50 50 1\" false");
        let drawn = mouse(&mut harmonics, 35, 119, Some(false));
        assert_eq!(drawn.unwrap(), "\"9 | 50 50 50 1\" true");
    }

    #[test]
    fn shapes_are_waves_that_every_machine_plays() {
        use Shape::{Organ, Saw, Sine, Square, Triangle};
        for shape in [Sine, Saw, Square, Triangle, Organ] {
            let levels = shape.levels();
            assert_eq!(levels[0], MAX_LEVEL);
            assert!(levels.len() <= SNES_HARMONICS && levels.last() != Some(&0));
        }
        assert_eq!(Sine.levels(), [99]);
        assert_eq!(Square.levels()[..4], [99, 0, 33, 0]);
    }
}
