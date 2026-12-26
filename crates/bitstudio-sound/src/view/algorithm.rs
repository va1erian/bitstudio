//! The ways to connect the four operators of an FM voice, as pictures to choose
//! from.

use rivet_mir::instruments::{bent_by, carriers};
use xui_core::backend::Event;
use xui_core::geometry::Rect;
use xui_core::message::{Key, MouseButton};

use super::SoundMsg;
use super::surface::{Area, Face, Frame, Reply, inside};
use crate::model::{OPERATORS, Origin, Value};
use crate::text::{Edit, Place};

const ALGORITHMS: u8 = 8;

/// How many operators there are from each to what is heard.
fn depths(algorithm: u8) -> [i32; OPERATORS] {
    let bent_by = bent_by(algorithm);
    let mut depths = [0; OPERATORS];
    // An operator is only bent by those before it.
    for operator in (0..OPERATORS).rev() {
        let bends = (0..OPERATORS).filter(|other| bent_by[*other] >> operator & 1 == 1);
        depths[operator] = bends.map(|other| depths[other] + 1).max().unwrap_or(0);
    }
    depths
}

/// Where the operators are in a picture: the column, in halves of one counted
/// from the middle, and the row from the bottom.
fn places(algorithm: u8) -> [(i32, i32); OPERATORS] {
    let depths = depths(algorithm);
    std::array::from_fn(|operator| {
        let row = depths[operator];
        let beside = depths.iter().filter(|depth| **depth == row).count() as i32;
        let before = depths[..operator].iter().filter(|d| **d == row).count() as i32;
        (2 * before - (beside - 1), row)
    })
}

/// The pictures.
#[derive(Default)]
pub(super) struct Algorithms {
    shown: Option<(Place, Value)>,
    read_only: bool,
}

impl Algorithms {
    pub fn show(&mut self, place: &Place, value: &Value, read_only: bool) {
        self.shown = Some((place.clone(), value.clone()));
        self.read_only = read_only;
    }

    fn place(algorithm: u8, area: Area) -> Rect {
        let width = (area.width / i32::from(ALGORITHMS)).min(area.px(64.0));
        let left = width * i32::from(algorithm);
        Rect::new(left, 0, left + width - area.px(3.0), area.height)
    }

    fn choose(&self, algorithm: i16) -> Reply {
        let Some((place, value)) = &self.shown else {
            return Reply::none();
        };
        if algorithm == value.number || !(0..ALGORITHMS.into()).contains(&algorithm) {
            return Reply::none();
        }
        if self.read_only {
            return Reply::locked();
        }
        if matches!(value.origin, Origin::Computed(_)) {
            return Reply::none();
        }
        let edit = Edit::number(place.clone(), "algorithm", algorithm);
        Reply::say(SoundMsg::edit(vec![edit], true))
    }
}

impl Face for Algorithms {
    fn paint(&mut self, frame: &mut Frame<'_>) {
        let theme = frame.theme;
        let Some((_, value)) = &self.shown else {
            return;
        };
        for algorithm in 0..ALGORITHMS {
            let place = Self::place(algorithm, frame.area);
            let chosen = value.number == i16::from(algorithm);
            frame.round(
                place,
                if chosen {
                    theme.raised
                } else {
                    theme.background
                },
            );
            picture(frame, place, algorithm);
            if chosen {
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
            } => {
                let hit = |algorithm: &u8| inside(Self::place(*algorithm, area), x, y);
                let found = (0..ALGORITHMS).find(hit);
                found.map_or_else(Reply::none, |found| self.choose(found.into()))
            }
            Event::KeyDown { key, .. } => {
                let now = self.shown.as_ref().map_or(0, |(_, value)| value.number);
                match key {
                    Key::LEFT => self.choose(now - 1),
                    Key::RIGHT => self.choose(now + 1),
                    _ => Reply::none(),
                }
            }
            _ => Reply::none(),
        }
    }
}

fn picture(frame: &mut Frame<'_>, place: Rect, algorithm: u8) {
    let theme = frame.theme;
    let places = places(algorithm);
    let heard = carriers(algorithm);
    let middle = (place.left + place.right) / 2;
    let step = ((place.width() - 4) / 8).min(frame.px(7.0));
    let row = (place.height() - frame.px(10.0)) / 4;
    let bottom = place.bottom - frame.px(5.0) - row / 2;
    let at = |operator: usize| {
        let (column, up) = places[operator];
        (middle + column * step, bottom - up * row)
    };
    for (operator, bits) in bent_by(algorithm).into_iter().enumerate() {
        for other in (0..OPERATORS).filter(|other| bits >> other & 1 == 1) {
            frame.line(at(other), at(operator), theme.text_secondary);
        }
    }
    for operator in 0..OPERATORS {
        let color = if heard >> operator & 1 == 1 {
            theme.accent
        } else {
            theme.text_secondary
        };
        frame.dot(at(operator), 3.5, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_heard_is_at_the_bottom_and_nothing_overlaps() {
        assert_eq!(places(0).map(|(_, row)| row), [3, 2, 1, 0]);
        assert_eq!(places(5), [(0, 1), (-2, 0), (0, 0), (2, 0)]);
        assert_eq!(places(7).map(|(_, row)| row), [0; 4]);
        for algorithm in 0..ALGORITHMS {
            let places = places(algorithm);
            for operator in 0..OPERATORS {
                let heard = carriers(algorithm) >> operator & 1 == 1;
                assert_eq!(places[operator].1 == 0, heard);
                assert!(!places[..operator].contains(&places[operator]));
            }
        }
    }
}
