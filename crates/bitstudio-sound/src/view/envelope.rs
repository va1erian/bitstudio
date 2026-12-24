//! Pictures of envelopes, whose corners can be dragged. They are diagrams of the
//! settings, without a scale of time: what a note does is seen on the scope.

use rivet_compiler::settings::Field;
use xui_core::backend::Event;
use xui_core::geometry::Rect;
use xui_core::message::{Key, MouseButton};

use super::surface::{Area, Face, Frame, Reply, cancels, inside};
use super::{Look, SoundMsg};
use crate::model::{Origin, Value};
use crate::text::{Edit, Place};

/// The settings of an envelope, in the order of the tables of settings.
const ATTACK: usize = 0;
const DECAY: usize = 1;
const SUSTAIN: usize = 2;
const FADE: usize = 3;
const RELEASE: usize = 4;

/// What dragging a corner sideways and up changes.
const CORNERS: [(Option<usize>, Option<usize>); 4] = [
    (Some(ATTACK), None),
    (Some(DECAY), Some(SUSTAIN)),
    (None, Some(FADE)),
    (Some(RELEASE), None),
];

/// How near the pointer must be to a corner, in dips.
const REACH: f32 = 10.0;

/// An envelope to show.
#[derive(Clone)]
pub(super) struct Shape {
    pub title: String,
    pub place: Place,
    pub fields: [Field; 5],
    pub values: [Value; 5],
    /// Whether `sustain` counts from the top, and a rate of 0 stands still, as
    /// on the FM chip.
    pub fm: bool,
    /// Whether it is heard itself, instead of bending another.
    pub heard: bool,
}

impl Shape {
    /// How far a setting is between its limits.
    fn part(&self, setting: usize) -> f32 {
        let field = self.fields[setting];
        let (low, high) = (f32::from(field.low), f32::from(field.high));
        ((f32::from(self.values[setting].number) - low) / (high - low)).clamp(0.0, 1.0)
    }

    /// The setting for a part of the way between its limits.
    fn number(&self, setting: usize, part: f32) -> i16 {
        let field = self.fields[setting];
        let (low, high) = (f32::from(field.low), f32::from(field.high));
        (low + part.clamp(0.0, 1.0) * (high - low)).round() as i16
    }

    /// The corners within 0 to 1, up and to the right.
    fn corners(&self) -> [(f32, f32); 4] {
        // A quarter of the width for each section; high rates are quick.
        let slow = |setting| 0.25 * (1.0 - self.part(setting));
        let still = self.fm && self.values[DECAY].number == 0;
        let sustain = match (still, self.fm) {
            (true, _) => 1.0,
            (false, true) => 1.0 - self.part(SUSTAIN),
            (false, false) => self.part(SUSTAIN),
        };
        let top = slow(ATTACK);
        let level = top + slow(DECAY);
        let let_go = level + 0.25;
        let fallen = sustain * (1.0 - self.part(FADE));
        [
            (top, 1.0),
            (level, sustain),
            (let_go, fallen),
            (let_go + slow(RELEASE), 0.0),
        ]
    }

    /// The settings for a corner that is dragged to `x`, `y`.
    fn dragged(&self, corner: usize, (x, y): (f32, f32)) -> Vec<(usize, i16)> {
        let corners = self.corners();
        let before = match corner {
            0 => 0.0,
            _ => corners[corner - 1].0,
        };
        let (across, up) = CORNERS[corner];
        let rate = across.map(|setting| (setting, 1.0 - (x - before) / 0.25));
        let level = up.map(|setting| {
            let part = match setting {
                FADE => 1.0 - y / corners[1].1.max(0.01),
                _ if self.fm => 1.0 - y,
                _ => y,
            };
            (setting, part)
        });
        let parts = rate.into_iter().chain(level);
        let numbers = parts.map(|(setting, part)| (setting, self.number(setting, part)));
        let free = |(setting, _): &(usize, i16)| {
            !matches!(self.values[*setting].origin, Origin::Computed(_))
        };
        numbers.filter(free).collect()
    }
}

struct Drag {
    corner: usize,
    /// The settings it has come to.
    now: Vec<(usize, i16)>,
}

/// Envelopes side by side.
#[derive(Default)]
pub(super) struct Envelopes {
    shapes: Vec<Shape>,
    /// The one whose settings are shown.
    at: usize,
    drag: Option<Drag>,
    read_only: bool,
}

impl Envelopes {
    pub fn show(&mut self, shapes: Vec<Shape>, at: usize, read_only: bool) {
        (self.shapes, self.at, self.read_only) = (shapes, at, read_only);
    }

    fn place(&self, at: usize, area: Area) -> Rect {
        let count = self.shapes.len().max(1) as i32;
        let width = (area.width / count).min(area.px(200.0));
        let left = width * at as i32;
        Rect::new(left, 0, left + width - area.px(3.0), area.height)
    }

    /// Where the lines of a picture are, below its title.
    fn body(&self, at: usize, area: Area) -> Rect {
        let place = self.place(at, area);
        let side = area.px(6.0);
        Rect::new(
            place.left + side,
            place.top + area.px(18.0),
            place.right - side,
            place.bottom - side,
        )
    }

    fn corners(&self, at: usize, area: Area) -> [(i32, i32); 4] {
        let body = self.body(at, area);
        self.shapes[at].corners().map(|(x, y)| {
            (
                body.left + (x * body.width() as f32) as i32,
                body.bottom - (y * body.height() as f32) as i32,
            )
        })
    }

    fn press(&mut self, x: i32, y: i32, area: Area) -> Reply {
        let hit = (0..self.shapes.len()).find(|at| inside(self.place(*at, area), x, y));
        let Some(at) = hit else {
            return Reply::none();
        };
        let reach = area.px(REACH);
        let near = |(cx, cy): &(i32, i32)| (cx - x).pow(2) + (cy - y).pow(2);
        let corners = self.corners(at, area);
        // The later one, where corners meet: it can be pulled away.
        let found = (0..corners.len()).rev().min_by_key(|c| near(&corners[*c]));
        let found = found.filter(|c| near(&corners[*c]) <= reach * reach && !self.read_only);
        self.drag = found.map(|corner| Drag {
            corner,
            now: Vec::new(),
        });
        if at == self.at {
            return Reply::redraw();
        }
        self.at = at;
        Reply::say(SoundMsg::Look(Look::Operator(at)))
    }

    fn edit(&self, numbers: &[(usize, i16)], done: bool) -> Reply {
        let shape = &self.shapes[self.at];
        let edit = |(setting, number): &(usize, i16)| {
            Edit::number(shape.place.clone(), shape.fields[*setting].name, *number)
        };
        Reply::say(SoundMsg::edit(numbers.iter().map(edit).collect(), done))
    }

    fn drag(&mut self, x: i32, y: i32, area: Area) -> Reply {
        let (Some(drag), Some(shape)) = (&self.drag, self.shapes.get(self.at)) else {
            return Reply::none();
        };
        let body = self.body(self.at, area);
        let to = (
            (x - body.left) as f32 / body.width().max(1) as f32,
            (body.bottom - y) as f32 / body.height().max(1) as f32,
        );
        let numbers = shape.dragged(drag.corner, to);
        let same = numbers
            .iter()
            .all(|(setting, number)| shape.values[*setting].number == *number);
        if numbers == drag.now || drag.now.is_empty() && same {
            return Reply::none();
        }
        let reply = self.edit(&numbers, false);
        if let Some(drag) = &mut self.drag {
            drag.now = numbers;
        }
        reply
    }
}

impl Face for Envelopes {
    fn paint(&mut self, frame: &mut Frame<'_>) {
        let theme = frame.theme;
        for (at, shape) in self.shapes.iter().enumerate() {
            let place = self.place(at, frame.area);
            frame.round(place, theme.background);
            let title = Rect::new(
                place.left + frame.px(6.0),
                place.top,
                place.right,
                place.top + frame.px(18.0),
            );
            frame.text(&shape.title, title, &frame.small(theme.text_secondary));
            let color = if shape.heard {
                theme.accent
            } else {
                theme.text_secondary
            };
            let body = self.body(at, frame.area);
            let mut from = (body.left, body.bottom);
            let corners = self.corners(at, frame.area);
            for corner in corners {
                frame.line(from, corner, color);
                from = corner;
            }
            for corner in corners.into_iter().filter(|_| !self.read_only) {
                frame.dot(corner, 2.5, color);
            }
            if at == self.at && self.shapes.len() > 1 {
                let color = if frame.focused {
                    theme.border_focused
                } else {
                    theme.accent
                };
                frame.outline(place, color);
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
            } => self.press(x, y, area),
            Event::MouseMove { x, y, .. } => self.drag(x, y, area),
            Event::MouseUp { .. } => match self.drag.take() {
                Some(drag) if !drag.now.is_empty() => self.edit(&drag.now, true),
                _ => Reply::none(),
            },
            Event::KeyDown {
                key: key @ (Key::LEFT | Key::RIGHT),
                ..
            } if self.shapes.len() > 1 => {
                let last = self.shapes.len() - 1;
                self.at = match key {
                    Key::LEFT => self.at.saturating_sub(1),
                    _ => (self.at + 1).min(last),
                };
                Reply::say(SoundMsg::Look(Look::Operator(self.at)))
            }
            _ if cancels(event) && self.drag.take().is_some_and(|d| !d.now.is_empty()) => {
                Reply::say(SoundMsg::Revert)
            }
            _ => Reply::none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::Item;
    use rivet_compiler::settings::{ENVELOPE, OPERATOR};

    fn shape(fm: bool, numbers: [i16; 5]) -> Shape {
        let fields = if fm {
            std::array::from_fn(|at| OPERATOR[at])
        } else {
            ENVELOPE
        };
        Shape {
            title: String::new(),
            place: Place::of(Item::Instrument("I".into())),
            fields,
            values: numbers.map(Value::default),
            fm,
            heard: true,
        }
    }

    #[test]
    fn a_corner_dragged_to_where_it_is_changes_nothing() {
        for (fm, numbers) in [(true, [20, 12, 4, 9, 8]), (false, [9, 3, 5, 13, 20])] {
            let shape = shape(fm, numbers);
            for (corner, at) in shape.corners().into_iter().enumerate() {
                for (setting, number) in shape.dragged(corner, at) {
                    assert_eq!(number, numbers[setting], "{fm} {corner} {setting}");
                }
            }
        }
    }

    #[test]
    fn far_drags_stay_within_the_limits() {
        for fm in [true, false] {
            let shape = shape(fm, [10, 5, 5, 5, 5]);
            for to in [(-9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)] {
                for corner in 0..4 {
                    for (setting, number) in shape.dragged(corner, to) {
                        let field = shape.fields[setting];
                        assert!((field.low..=field.high).contains(&number));
                    }
                }
            }
        }
        // Further right is slower, and higher is louder.
        let wave = shape(false, [10, 5, 5, 5, 5]);
        let (x, _) = wave.corners()[1];
        assert!(wave.dragged(1, (x + 0.05, 1.0)) == [(DECAY, 4), (SUSTAIN, 7)]);
    }
}
