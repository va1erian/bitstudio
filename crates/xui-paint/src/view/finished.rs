//! The panel under the palette: how many colours the finished picture has, and
//! the palettes they end up in on the host's machine.
//!
//! A click paints with the colour, and a double click changes it everywhere in
//! the picture. Entry 0 of a palette with a limit is the transparent one.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::backend::{Canvas, Event, NodeKind, NodeSpec, Result, TextStyle, WidgetId};
use xui_core::geometry::{Point, Rect, Size};
use xui_core::layout::Constraints;
use xui_core::message::MouseButton;
use xui_core::theme::look;
use xui_core::widget::{Control, Placeable};
use xui_core::{Dip, Theme};

use super::palette::fill_swatch;
use super::{Hint, Msg, color_of};
use crate::machine::FinalColors;
use crate::model::Side;

/// Padding around the panel's content and between palettes.
const PAD: Dip = Dip(8.0);
const GAP: Dip = Dip(4.0);
/// One colour, as large as those of the Colors panel above.
const CELL: Dip = Dip(18.0);
/// The line that says how many colours there are.
const LINE: Dip = Dip(20.0);
const FONT: Dip = Dip(12.0);
/// The most colours shown when they are not divided into palettes.
const MOST_LOOSE: usize = 32;

/// One cell of the panel: a colour, or the transparent entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// The line with the number of colours.
    Count,
    /// The transparent entry of a palette.
    Transparent,
    /// The colour at this place in [`FinalColors::colors`].
    Color(usize),
}

/// How many colours there are, and whether they fit.
fn summary(colors: &FinalColors) -> String {
    let count = colors.count;
    let noun = if count == 1 { "colour" } else { "colours" };
    match (&colors.problem, colors.limit, colors.palettes.len()) {
        (Some(_), ..) if count == 1 => "1 colour does not fit".to_string(),
        (Some(_), ..) => format!("{count} colours do not fit"),
        (None, Some(limit), 0 | 1) => format!("{count} of {limit} {noun}"),
        (None, Some(_), palettes) => format!("{count} {noun}, {palettes} palettes"),
        (None, None, _) => format!("{count} {noun}"),
    }
}

/// What the panel's cells hold, palette by palette.
fn rows(colors: &FinalColors) -> Vec<Vec<Part>> {
    if colors.palettes.is_empty() {
        let shown = colors.colors.len().min(MOST_LOOSE);
        return vec![(0..shown).map(Part::Color).collect()];
    }
    let transparent = colors.limit.map(|_| Part::Transparent);
    let palette = |palette: &Vec<usize>| {
        let entries = palette.iter().map(|&index| Part::Color(index));
        transparent.into_iter().chain(entries).collect()
    };
    colors.palettes.iter().map(palette).collect()
}

/// The parts of the panel with their places in a panel at `bounds`.
fn places(colors: &FinalColors, bounds: Rect, dpi: u32) -> Vec<(Rect, Part)> {
    let px = |dip: Dip| dip.to_px(dpi).value().max(1);
    let (pad, cell) = (px(PAD), px(CELL));
    let left = bounds.left + pad;
    let mut top = bounds.top + px(LINE);
    let columns = ((bounds.width() - 2 * pad) / cell).max(1);
    let line = Rect::new(left, bounds.top, bounds.right - pad, top);
    let mut parts = vec![(line, Part::Count)];
    for row in rows(colors) {
        let lines = (row.len() as i32 + columns - 1) / columns;
        for (index, part) in (0..).zip(row) {
            let (x, y) = (left + index % columns * cell, top + index / columns * cell);
            parts.push((Rect::new(x, y, x + cell, y + cell), part));
        }
        top += lines * cell + px(GAP);
    }
    parts
}

struct State {
    bounds: Cell<Rect>,
    dpi: Cell<u32>,
    colors: RefCell<Rc<FinalColors>>,
    hover: Cell<Option<Part>>,
}

impl State {
    fn places(&self, bounds: Rect) -> Vec<(Rect, Part)> {
        places(&self.colors.borrow(), bounds, self.dpi.get())
    }

    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        let bounds = self.bounds.get();
        let at = Point::new(bounds.left + x, bounds.top + y);
        let places = self.places(bounds);
        let found = places.into_iter().find(|(rect, _)| rect.contains(at));
        found.map(|(_, part)| part)
    }

    /// The height a panel `width` wide needs.
    fn height(&self, width: i32, dpi: u32) -> i32 {
        let places = places(&self.colors.borrow(), Rect::new(0, 0, width, 0), dpi);
        let bottom = places.iter().map(|(rect, _)| rect.bottom).max();
        bottom.unwrap_or(0) + PAD.to_px(dpi).value()
    }
}

/// The panel's node.
pub(super) struct FinishedPanel {
    control: Control<Msg>,
    state: Rc<State>,
}

impl FinishedPanel {
    pub(super) fn new(ui: &Ui<Msg>) -> Result<FinishedPanel> {
        let control = Control::new(ui, &NodeSpec::new(NodeKind::Custom, Rect::default()))?;
        let state = Rc::new(State {
            bounds: Cell::new(Rect::default()),
            dpi: Cell::new(ui.dpi()),
            colors: RefCell::default(),
            hover: Cell::new(None),
        });
        {
            let state = Rc::clone(&state);
            let theme = ui.theme_handle();
            control.set_painter(Rc::new(move |canvas| paint(canvas, &state, &theme.get())));
        }
        {
            let (state, ui, id) = (Rc::clone(&state), ui.clone(), control.id());
            control.on_events(move |event| handle(&ui, id, &state, event));
        }
        Ok(FinishedPanel { control, state })
    }

    /// Shows `colors`.
    pub(super) fn sync(&self, ui: &Ui<Msg>, colors: &Rc<FinalColors>) {
        if Rc::ptr_eq(&self.state.colors.borrow(), colors) {
            return;
        }
        let height = || {
            let width = self.state.bounds.get().width();
            self.state.height(width, self.state.dpi.get())
        };
        let before = height();
        *self.state.colors.borrow_mut() = Rc::clone(colors);
        if height() != before {
            ui.relayout();
        }
        self.control.invalidate();
    }
}

impl Placeable<Msg> for FinishedPanel {
    fn id(&self) -> WidgetId {
        self.control.id()
    }

    fn measure(&self, _ui: &Ui<Msg>, constraints: Constraints) -> Size {
        let width = constraints.max_width.unwrap_or(i32::MAX / 2);
        Size::new(0, self.state.height(width, constraints.dpi))
    }

    fn placed(&self, ui: &Ui<Msg>, rect: Rect) {
        self.state.bounds.set(rect);
        self.state.dpi.set(ui.dpi());
    }
}

fn handle(ui: &Ui<Msg>, id: WidgetId, state: &State, event: &Event) -> Option<Msg> {
    match event {
        Event::MouseMove { x, y, .. } => {
            let hit = state.hit(*x, *y);
            if state.hover.replace(hit) == hit {
                return None;
            }
            ui.invalidate(id);
            Some(Msg::Hint(hit.map(|part| match part {
                Part::Count => Hint::Count,
                Part::Transparent => Hint::Transparent,
                Part::Color(index) => Hint::Final(index),
            })))
        }
        Event::MouseLeave | Event::CaptureChanged => {
            let had = state.hover.take();
            ui.invalidate(id);
            had.map(|_| Msg::Hint(None))
        }
        Event::MouseDown { x, y, button, .. } => {
            let side = match button {
                MouseButton::Left => Side::Primary,
                MouseButton::Right => Side::Secondary,
                _ => return None,
            };
            let Some(Part::Color(index)) = state.hit(*x, *y) else {
                return None;
            };
            // The drawn colour, so that painting with it adds no other.
            let [r, g, b] = *state.colors.borrow().colors.get(index)?.sources.first()?;
            let color = [r, g, b, 255];
            Some(Msg::Palette { color, side })
        }
        Event::MouseDoubleClick {
            x,
            y,
            button: MouseButton::Left,
            ..
        } => match state.hit(*x, *y)? {
            Part::Color(index) => Some(Msg::EditFinal(index)),
            Part::Count | Part::Transparent => None,
        },
        _ => None,
    }
}

fn paint(canvas: &mut dyn Canvas, state: &State, theme: &Theme) {
    let bounds = canvas.bounds();
    look::band(canvas, theme);
    canvas.push_clip(bounds);
    let colors = state.colors.borrow();
    for (rect, part) in state.places(bounds) {
        let color = match part {
            Part::Count => {
                let ink = if colors.problem.is_some() {
                    theme.danger
                } else {
                    theme.text
                };
                let style = TextStyle::new(ink, FONT).middle();
                canvas.draw_text(&summary(&colors), rect, &style);
                continue;
            }
            Part::Transparent => [0; 4],
            Part::Color(index) => colors.colors[index].shown,
        };
        let swatch = rect.shrink(1);
        if color[3] == 255 {
            canvas.fill_rect(swatch, color_of(color));
        } else {
            fill_swatch(canvas, swatch, color);
        }
        let hovered = state.hover.get() == Some(part) && part != Part::Transparent;
        let ring = if hovered { theme.accent } else { theme.border };
        canvas.stroke_rect(swatch, ring, 1.0);
    }
    canvas.pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::FinalColor;

    fn colors(count: usize, palettes: Vec<Vec<usize>>, limit: Option<usize>) -> FinalColors {
        let color = |n: usize| FinalColor {
            shown: [n as u8, 0, 0, 255],
            sources: vec![[n as u8, 0, 0]],
        };
        FinalColors {
            count,
            colors: (0..count.min(60)).map(color).collect(),
            palettes,
            limit,
            problem: None,
        }
    }

    #[test]
    fn the_summary_says_how_many_and_how_they_fit() {
        assert_eq!(summary(&colors(1, vec![vec![0]], None)), "1 colour");
        let one = colors(12, vec![(0..12).collect()], Some(15));
        assert_eq!(summary(&one), "12 of 15 colours");
        let two = colors(20, vec![(0..15).collect(), (12..20).collect()], Some(15));
        assert_eq!(summary(&two), "20 colours, 2 palettes");
        let bad = FinalColors {
            problem: Some("too many".to_string()),
            ..colors(99, Vec::new(), Some(15))
        };
        assert_eq!(summary(&bad), "99 colours do not fit");
    }

    #[test]
    fn each_palette_starts_a_row_with_its_transparent_entry() {
        let two = colors(20, vec![(0..15).collect(), (12..20).collect()], Some(15));
        let parts = places(&two, Rect::new(0, 0, 160, 400), 96);
        let starts: Vec<_> = parts
            .iter()
            .filter(|(_, part)| *part == Part::Transparent)
            .map(|(rect, _)| (rect.left, rect.top))
            .collect();
        assert_eq!(starts, [(8, 20), (8, 20 + 2 * 18 + 4)]);
        assert!(parts.iter().all(|(rect, _)| rect.right <= 152));
    }

    #[test]
    fn colours_that_do_not_fit_are_shown_up_to_a_limit() {
        let bad = colors(99, Vec::new(), Some(15));
        assert_eq!(rows(&bad), [(0..32).map(Part::Color).collect::<Vec<_>>()]);
        assert_eq!(rows(&FinalColors::default()), [vec![]]);
    }
}
