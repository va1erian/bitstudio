//! A row of settings that are numbers. Each is dragged up and down, typed, or
//! changed with the arrow keys.

use xui_core::backend::Event;
use xui_core::geometry::Rect;
use xui_core::message::{Key, MouseButton};

use super::SoundMsg;
use super::cell::{Cell, Kind};
use super::surface::{Area, Face, Frame, Reply, cancels, inside};
use crate::model::Origin;

/// The widest a setting is drawn, in dips.
const WIDEST: f32 = 76.0;
/// The pointer goes this far, in dips, from one end of a setting to the other.
const TRAVEL: f32 = 160.0;
/// But at least this far for a step.
const STEP: f32 = 3.0;

struct Drag {
    y: i32,
    /// The setting as it was: what is shown meanwhile is only tried.
    cell: Cell,
    /// The number it has come to.
    now: i16,
}

/// The settings of a row.
#[derive(Default)]
pub(super) struct Fields {
    cells: Vec<Cell>,
    /// The one that the keys change.
    at: usize,
    drag: Option<Drag>,
    /// The digits typed so far.
    typed: String,
    read_only: bool,
}

impl Fields {
    pub fn show(&mut self, cells: Vec<Cell>, read_only: bool) {
        let names = |cells: &[Cell]| cells.iter().map(|c| c.field.name).collect::<Vec<_>>();
        if names(&cells) != names(&self.cells) {
            (self.drag, self.at) = (None, 0);
            self.typed.clear();
        }
        (self.cells, self.read_only) = (cells, read_only);
    }

    fn place(&self, at: usize, area: Area) -> Rect {
        let count = self.cells.len().max(1) as i32;
        let width = (area.width / count).min(area.px(WIDEST));
        let left = width * at as i32;
        Rect::new(left, 0, left + width - area.px(3.0), area.height)
    }

    /// Changes the setting that the keys are at.
    fn set(&self, number: i16) -> Reply {
        let Some(cell) = self.cells.get(self.at) else {
            return Reply::none();
        };
        let number = cell.allowed(number);
        if number == cell.value.number && !cell.locked() {
            return Reply::redraw();
        }
        Reply::say(SoundMsg::edit(cell.edits(number), true))
    }

    fn press(&mut self, x: i32, y: i32, area: Area) -> Reply {
        self.typed.clear();
        let found = (0..self.cells.len()).find(|at| inside(self.place(*at, area), x, y));
        let Some(at) = found else {
            return Reply::none();
        };
        self.at = at;
        let cell = &self.cells[at];
        if self.read_only {
            return Reply::locked();
        }
        if cell.locked() {
            return Reply::redraw();
        }
        if matches!(cell.kind, Kind::Switch(_)) {
            return self.set(1 - cell.value.number);
        }
        self.drag = Some(Drag {
            y,
            cell: cell.clone(),
            now: cell.value.number,
        });
        Reply::redraw()
    }

    fn drag(&mut self, y: i32, area: Area) -> Reply {
        let Some(drag) = &mut self.drag else {
            return Reply::none();
        };
        let cell = &drag.cell;
        let (low, high) = (cell.field.low, cell.field.high);
        let step = (area.px(TRAVEL) as f32 / f32::from(high - low).max(1.0)).max(
            // Even a setting with few steps does not change at a touch.
            area.px(STEP) as f32,
        );
        let steps = ((drag.y - y) as f32 / step).round() as i32;
        let number = (i32::from(cell.value.number) + steps).clamp(low.into(), high.into()) as i16;
        if number == drag.now {
            return Reply::none();
        }
        drag.now = number;
        Reply::say(SoundMsg::edit(cell.edits(cell.allowed(number)), false))
    }

    fn release(&mut self) -> Reply {
        match self.drag.take() {
            Some(drag) if drag.now != drag.cell.value.number => {
                let cell = &drag.cell;
                Reply::say(SoundMsg::edit(cell.edits(cell.allowed(drag.now)), true))
            }
            // What was tried on the way is given up.
            Some(_) => Reply::say(SoundMsg::Revert),
            None => Reply::none(),
        }
    }

    fn key(&mut self, key: Key) -> Reply {
        let last = self.cells.len().saturating_sub(1);
        match key {
            Key::LEFT | Key::RIGHT => {
                let reply = self.enter();
                self.at = if key == Key::LEFT {
                    self.at.saturating_sub(1)
                } else {
                    (self.at + 1).min(last)
                };
                return Reply {
                    redraw: true,
                    ..reply
                };
            }
            Key::ESCAPE if !self.typed.is_empty() => {
                self.typed.clear();
                return Reply::redraw();
            }
            _ => {}
        }
        if self.read_only {
            return match key {
                Key::UP | Key::DOWN => Reply::locked(),
                _ => Reply::none(),
            };
        }
        let Some(cell) = self.cells.get(self.at) else {
            return Reply::none();
        };
        let (number, field) = (cell.value.number, cell.field);
        if cell.locked() {
            // Its number takes the place of the expression only when asked.
            return match key {
                Key::RETURN => self.set(number),
                _ => Reply::none(),
            };
        }
        let page = ((field.high - field.low) / 8).max(1);
        match key {
            Key::UP => self.set(number + 1),
            Key::DOWN => self.set(number - 1),
            Key::PAGE_UP => self.set(number.saturating_add(page)),
            Key::PAGE_DOWN => self.set(number.saturating_sub(page)),
            Key::HOME => self.set(field.low),
            Key::END => self.set(field.high),
            Key::SPACE if matches!(cell.kind, Kind::Switch(_)) => self.set(1 - number),
            Key::RETURN => self.enter(),
            Key::BACK if !self.typed.is_empty() => {
                self.typed.pop();
                Reply::redraw()
            }
            Key::DELETE | Key::BACK => match cell.unset() {
                Some(unset) => Reply::say(SoundMsg::edit(vec![unset], true)),
                None => Reply::none(),
            },
            _ => Reply::none(),
        }
    }

    /// Takes the number that was typed.
    fn enter(&mut self) -> Reply {
        let typed = std::mem::take(&mut self.typed);
        match typed.parse::<i16>() {
            Ok(number) => self.set(number),
            Err(_) => Reply::none(),
        }
    }

    fn character(&mut self, c: char) -> Reply {
        let Some(cell) = self.cells.get(self.at) else {
            return Reply::none();
        };
        let fits = c.is_ascii_digit() || c == '-' && self.typed.is_empty() && cell.field.low < 0;
        let can = cell.typed() && !cell.locked() && !self.read_only;
        if !fits || !can || self.typed.len() >= 4 {
            return Reply::none();
        }
        self.typed.push(c);
        Reply::redraw()
    }
}

impl Face for Fields {
    fn paint(&mut self, frame: &mut Frame<'_>) {
        let theme = frame.theme;
        let half = frame.area.height / 2;
        for (at, cell) in self.cells.iter().enumerate() {
            let place = self.place(at, frame.area);
            frame.round(place, theme.background);
            let bar = place.bottom - frame.px(3.0);
            let filled = place.left + (place.width() as f32 * cell.part()) as i32;
            let written = cell.value.origin != Origin::Default;
            let strong = if written && !self.read_only {
                theme.accent
            } else {
                theme.text_disabled
            };
            frame.fill(Rect::new(place.left, bar, filled, place.bottom), strong);
            let side = frame.px(3.0);
            let text =
                |top: i32, bottom: i32| Rect::new(place.left + side, top, place.right - 1, bottom);
            let name = frame.small(theme.text_secondary);
            frame.text(cell.field.name, text(0, half), &name);
            let current = at == self.at && frame.focused;
            let color = if written && !self.read_only {
                theme.text
            } else {
                theme.text_secondary
            };
            let value = match &cell.value.origin {
                _ if current && !self.typed.is_empty() => format!("{}_", self.typed),
                // How to replace it with its number.
                Origin::Computed(_) if current => format!("Enter: {}", cell.show()),
                Origin::Computed(text) => format!("{} = {text}", cell.show()),
                _ => cell.show(),
            };
            frame.text(&value, text(half - frame.px(2.0), bar), &frame.small(color));
            if current {
                frame.outline(place, theme.border_focused);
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
            Event::MouseDoubleClick { x, y, .. } => {
                let reply = self.press(x, y, area);
                let locked = self.cells.get(self.at).is_some_and(Cell::locked);
                match locked && !self.read_only {
                    true => self.key(Key::RETURN),
                    false => reply,
                }
            }
            Event::MouseMove { y, .. } => self.drag(y, area),
            Event::MouseUp { .. } => self.release(),
            Event::KeyDown {
                key,
                modifiers,
                system: false,
                ..
            } if !modifiers.ctrl => self.key(key),
            Event::Char(c) => self.character(c),
            _ if cancels(event) => {
                self.typed.clear();
                match self.drag.take() {
                    Some(_) => Reply::say(SoundMsg::Revert),
                    None => Reply::none(),
                }
            }
            _ => Reply::none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Value;
    use crate::text::{Edit, Item, Place};
    use xui_core::message::Modifiers;

    const AREA: Area = Area {
        width: 400,
        height: 40,
        dpi: 96,
    };

    fn fields(origin: Origin) -> Fields {
        let place = Place::of(Item::Piece("S".into()));
        let value = Value { number: 5, origin };
        let field = rivet_compiler::settings::VOLUME;
        let mut fields = Fields::default();
        let slide = rivet_compiler::settings::MANNER[1];
        let cells = [field, slide].map(|field| Cell::number(&place, field, &value));
        fields.show(cells.to_vec(), false);
        fields
    }

    /// The number an edit sets, and whether it is written to the text. Nothing
    /// if what was tried is given up.
    fn said(reply: Reply) -> Option<(String, bool)> {
        match reply.say? {
            SoundMsg::Edit { edits, done, .. } => match &edits[..] {
                [Edit::Set(_, _, value)] => Some((value.clone(), done)),
                [Edit::Unset(..)] => Some(("unset".to_owned(), done)),
                other => panic!("{other:?}"),
            },
            SoundMsg::Revert => None,
            other => panic!("{other:?}"),
        }
    }

    fn key(fields: &mut Fields, key: Key) -> Option<(String, bool)> {
        said(fields.handle(
            &Event::KeyDown {
                key,
                modifiers: Modifiers::NONE,
                repeat: 1,
                system: false,
            },
            AREA,
        ))
    }

    fn mouse(fields: &mut Fields, down: Option<bool>, y: i32) -> Option<(String, bool)> {
        let (x, button, modifiers) = (10, MouseButton::Left, Modifiers::NONE);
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
        said(fields.handle(&event, AREA))
    }

    #[test]
    fn a_drag_is_tried_on_the_way_and_written_once() {
        let mut fields = fields(Origin::Written);
        assert_eq!(mouse(&mut fields, None, 0), None);
        assert_eq!(mouse(&mut fields, Some(true), 30), None);
        assert_eq!(mouse(&mut fields, None, 29), None);
        assert_eq!(mouse(&mut fields, None, 8), Some(("7".into(), false)));
        assert_eq!(mouse(&mut fields, None, -900), Some(("15".into(), false)));
        assert_eq!(
            mouse(&mut fields, Some(false), 0),
            Some(("15".into(), true))
        );
        assert_eq!(mouse(&mut fields, Some(false), 0), None);
        // Back where it was, nothing is written and the text counts again.
        mouse(&mut fields, Some(true), 30);
        assert_eq!(mouse(&mut fields, None, 8), Some(("7".into(), false)));
        assert_eq!(mouse(&mut fields, None, 30), Some(("5".into(), false)));
        assert_eq!(mouse(&mut fields, Some(false), 30), None);
        mouse(&mut fields, Some(true), 30);
        assert!(matches!(
            fields.handle(&Event::CaptureChanged, AREA).say,
            Some(SoundMsg::Revert)
        ));
    }

    #[test]
    fn keys_change_type_and_leave_out() {
        let mut fields = fields(Origin::Written);
        assert_eq!(key(&mut fields, Key::UP), Some(("6".into(), true)));
        assert_eq!(key(&mut fields, Key::HOME), Some(("0".into(), true)));
        assert_eq!(key(&mut fields, Key::DELETE), Some(("unset".into(), true)));
        assert_eq!(key(&mut fields, Key::RIGHT), None);
        for c in "-1x20".chars() {
            fields.handle(&Event::Char(c), AREA);
        }
        assert_eq!(key(&mut fields, Key::RETURN), Some(("-120".into(), true)));
    }

    #[test]
    fn a_locked_setting_says_so() {
        let mut fields = fields(Origin::Written);
        fields.read_only = true;
        let press = Event::MouseDown {
            x: 10,
            y: 30,
            button: MouseButton::Left,
            modifiers: Modifiers::NONE,
        };
        assert_eq!(fields.handle(&press, AREA).say, Some(SoundMsg::Locked));
        assert_eq!(mouse(&mut fields, None, -900), None);
        assert_eq!(fields.key(Key::UP).say, Some(SoundMsg::Locked));
        // This one scrolls the panel.
        assert_eq!(fields.key(Key::PAGE_UP).say, None);
    }

    #[test]
    fn an_expression_is_replaced_only_when_asked() {
        let mut fields = fields(Origin::Computed("LOUD + 1".into()));
        assert_eq!(key(&mut fields, Key::UP), None);
        assert_eq!(mouse(&mut fields, Some(true), 30), None);
        assert_eq!(mouse(&mut fields, None, -900), None);
        assert_eq!(key(&mut fields, Key::RETURN), Some(("5".into(), true)));
    }
}
