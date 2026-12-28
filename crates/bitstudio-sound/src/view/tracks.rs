//! The tracks of a song side by side: which one is edited, what plays its
//! notes, and which are heard.

use rivet_compiler::MAX_TRACKS;
use xui_core::backend::{Event, TextAlign};
use xui_core::geometry::Rect;
use xui_core::message::{Key, MouseButton};

use super::paint::color;
use super::surface::{Area, Face, Frame, Reply, inside};
use super::{Look, SoundMsg};
use crate::model::{Kind, Piece};

/// The widest a track is drawn, in dips, and the buttons in it.
const WIDEST: f32 = 200.0;
const BUTTON: f32 = 17.0;
/// The narrowest a track has a name and buttons, in dips.
const BOTH: f32 = 72.0;

/// Which tracks are heard while a song is edited. The text does not say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Heard {
    muted: [bool; MAX_TRACKS],
    solo: [bool; MAX_TRACKS],
}

impl Heard {
    pub fn mute(&mut self, track: usize) {
        if let Some(muted) = self.muted.get_mut(track) {
            *muted = !*muted;
        }
    }

    pub fn solo(&mut self, track: usize) {
        if let Some(solo) = self.solo.get_mut(track) {
            *solo = !*solo;
        }
    }

    /// Whether each track is silent.
    pub fn silent(&self) -> [bool; MAX_TRACKS] {
        let alone = self.solo.contains(&true);
        std::array::from_fn(|at| self.muted[at] || alone && !self.solo[at])
    }

    /// Follows two tracks that change places.
    pub fn swap(&mut self, a: usize, b: usize) {
        if a.max(b) < self.muted.len() {
            self.muted.swap(a, b);
            self.solo.swap(a, b);
        }
    }

    /// Follows a track that is taken out.
    pub fn remove(&mut self, track: usize) {
        for at in track..self.muted.len() {
            let next = |flags: &[bool; MAX_TRACKS]| flags.get(at + 1).copied().unwrap_or(false);
            (self.muted[at], self.solo[at]) = (next(&self.muted), next(&self.solo));
        }
    }
}

/// What a press means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Name,
    Mute,
    Solo,
}

#[derive(Default)]
pub(super) struct Tracks {
    names: Vec<String>,
    active: usize,
    heard: Heard,
    /// Effects have one track, which is always heard.
    song: bool,
}

impl Tracks {
    pub fn show(&mut self, piece: &Piece, active: usize, heard: Heard) {
        let name = |track: &crate::model::Track| match &track.instrument {
            Some(name) => name.clone(),
            None => "drums".to_owned(),
        };
        self.names = piece.tracks.iter().map(name).collect();
        (self.active, self.heard) = (active, heard);
        self.song = piece.kind == Kind::Song;
    }

    fn place(&self, at: usize, area: Area) -> Rect {
        let count = self.names.len().max(1) as i32;
        let width = (area.width / count).min(area.px(WIDEST));
        let left = width * at as i32;
        Rect::new(left, 0, left + width - area.px(3.0), area.height)
    }

    fn button(&self, at: usize, part: Part, area: Area) -> Rect {
        let place = self.place(at, area);
        let side = area.px(BUTTON);
        let right = place.right - area.px(3.0) - if part == Part::Mute { side } else { 0 };
        let top = (area.height - side) / 2;
        Rect::new(right - side + 1, top, right, top + side)
    }

    /// Whether a track has its buttons: of narrow ones only that which is edited, and the
    /// others have their names.
    fn has_buttons(&self, at: usize, area: Area) -> bool {
        let wide = self.place(at, area).width() >= area.px(BOTH);
        self.song && (wide || at == self.active)
    }

    fn at(&self, x: i32, y: i32, area: Area) -> Option<(usize, Part)> {
        let at = (0..self.names.len()).find(|at| inside(self.place(*at, area), x, y))?;
        let mut parts = [Part::Mute, Part::Solo].into_iter();
        let buttons = self.has_buttons(at, area);
        let part = parts.find(|part| buttons && inside(self.button(at, *part, area), x, y));
        Some((at, part.unwrap_or(Part::Name)))
    }

    fn look(&self, at: usize, part: Part) -> Reply {
        Reply::say(SoundMsg::Look(match part {
            Part::Mute => Look::Mute(at),
            Part::Solo => Look::Solo(at),
            // A second press on it asks for another instrument.
            Part::Name if at == self.active => Look::Instruments,
            Part::Name => Look::Track(at),
        }))
    }
}

impl Face for Tracks {
    fn paint(&mut self, frame: &mut Frame<'_>) {
        let theme = frame.theme;
        for (at, name) in self.names.iter().enumerate() {
            let place = self.place(at, frame.area);
            let active = at == self.active;
            frame.round(
                place,
                if active {
                    theme.surface
                } else {
                    theme.background
                },
            );
            let silent = self.song && self.heard.silent().get(at) == Some(&true);
            let strong = color(&theme, at);
            let faint = strong.lerp(theme.background, 0.7);
            let side = frame.px(4.0);
            let mark = Rect::new(place.left, place.top, place.left + side, place.bottom);
            frame.fill(mark, if silent { faint } else { strong });
            let buttons = self.has_buttons(at, frame.area);
            let right = match buttons {
                true => self.button(at, Part::Mute, frame.area).left,
                false => place.right,
            };
            let text = Rect::new(place.left + 2 * side, place.top, right, place.bottom);
            let ink = if silent {
                theme.text_disabled
            } else {
                theme.text
            };
            frame.text(name, text, &frame.small(ink));
            if buttons {
                self.buttons(frame, at);
            }
            if active {
                let ring = if frame.focused {
                    theme.border_focused
                } else {
                    theme.border
                };
                frame.outline(place, ring);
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
            } => match self.at(x, y, area) {
                Some((at, part)) => self.look(at, part),
                None => Reply::none(),
            },
            Event::KeyDown {
                key,
                modifiers,
                system: false,
                ..
            } if !modifiers.ctrl && !modifiers.alt => {
                let track = |at| Reply::say(SoundMsg::Look(Look::Track(at)));
                match key {
                    Key::LEFT if self.active > 0 => track(self.active - 1),
                    Key::RIGHT if self.active + 1 < self.names.len() => track(self.active + 1),
                    Key::M if self.song => self.look(self.active, Part::Mute),
                    Key::S if self.song => self.look(self.active, Part::Solo),
                    Key::RETURN | Key::SPACE => self.look(self.active, Part::Name),
                    _ => Reply::none(),
                }
            }
            _ => Reply::none(),
        }
    }
}

impl Tracks {
    fn buttons(&self, frame: &mut Frame<'_>, at: usize) {
        let theme = frame.theme;
        let buttons = [
            (Part::Mute, "M", self.heard.muted.get(at) == Some(&true)),
            (Part::Solo, "S", self.heard.solo.get(at) == Some(&true)),
        ];
        for (part, letter, on) in buttons {
            let place = self.button(at, part, frame.area);
            if on {
                frame.round(place, theme.accent);
            }
            let ink = if on {
                theme.text_on_accent
            } else {
                theme.text_secondary
            };
            let mut style = frame.small(ink);
            style.align = TextAlign::Center;
            frame.text(letter, place, &style);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_tracks_have_names_and_the_edited_one_its_buttons() {
        let tracks = |count: usize| Tracks {
            names: vec!["organ".into(); count],
            active: 1,
            song: true,
            ..Tracks::default()
        };
        let area = Area {
            width: 340,
            height: 24,
            dpi: 96,
        };
        let with = |tracks: Tracks| -> Vec<bool> {
            let all = 0..tracks.names.len();
            all.map(|at| tracks.has_buttons(at, area)).collect()
        };
        assert_eq!(with(tracks(4)), [true; 4]);
        let mut one = [false; 8];
        one[1] = true;
        assert_eq!(with(tracks(8)), one);
        let narrow = tracks(8);
        let place = narrow.button(0, Part::Solo, area);
        let pressed = narrow.at(place.left + 2, place.top + 2, area);
        assert_eq!(pressed, Some((0, Part::Name)));
    }

    #[test]
    fn solo_silences_the_others_and_flags_follow_their_tracks() {
        let first = |heard: Heard| [0, 1, 2, 3].map(|at| heard.silent()[at]);
        let mut heard = Heard::default();
        heard.mute(0);
        assert_eq!(first(heard), [true, false, false, false]);
        heard.solo(1);
        heard.solo(0);
        assert_eq!(first(heard), [true, false, true, true]);
        heard.swap(0, 1);
        assert_eq!(first(heard), [false, true, true, true]);
        heard.remove(0);
        assert_eq!(first(heard), [true, true, true, true]);
        heard.solo(0);
        assert_eq!(first(heard), [true, false, false, false]);
    }
}
