//! Putting what is known into the panel. A widget is only touched when what it
//! shows changed, so that nothing flickers or loses its place six times a
//! second.

use super::layout::STATE_LINES;
use super::{DebuggerMsg, Shown};
use crate::model::debugger::{self, Node, SystemRow, resumable};
use crate::ui::form::wrap;
use crate::ui::msg::Msg;
use crate::ui::state::Studio;
use xui::arrange::{LayoutExt, column, combo_box};
use xui::icon::{IconRef, Lucide};
use xui::widget::{CheckState, HasText, ListModel, TreeRow, TreeView};

/// The width of a character of a label, about.
const CHARACTER: f32 = 6.6;
/// The characters in one line of the game's state: those of the panel as it
/// is first, and the fewest and most that a resized one is given.
const WIDTH: (usize, usize, usize) = (50, 24, 100);

/// What is said when code was edited since the build.
const STALE: &str = "The running game is older than the code: debug again";

struct Systems(Vec<SystemRow>);

impl ListModel for Systems {
    fn rows(&self) -> usize {
        self.0.len()
    }

    fn cell(&self, row: usize, column: usize) -> Option<&str> {
        let row = self.0.get(row)?;
        let cells = [&row.name, &row.query, &row.matches, &row.instructions];
        cells.get(column).map(|cell| cell.as_str())
    }

    fn icon(&self, row: usize) -> Option<IconRef> {
        let ticked = self.0.get(row)?.breaks;
        ticked.then_some(IconRef::Lucide(Lucide::CircleDot))
    }
}

/// Replaces the rows of a tree that changed, keeping its place and the row
/// that was selected.
fn fill_tree(tree: &TreeView<Msg>, shown: &mut Vec<Node>, nodes: Vec<Node>) {
    if *shown == nodes {
        return;
    }
    let selected = tree.selected().and_then(|row| shown.get(row));
    let row = selected.and_then(|old| nodes.iter().position(|n| n.key == old.key));
    let rows: Vec<TreeRow> = nodes
        .iter()
        .map(|node| {
            let checked = match node.checked {
                true => CheckState::Checked,
                false => CheckState::Unchecked,
            };
            TreeRow::new(node.label.clone(), node.depth)
                .expandable(node.expandable)
                .expanded(node.open)
                .checked(checked)
        })
        .collect();
    tree.refresh_rows(&rows);
    tree.select(row);
    *shown = nodes;
}

impl Studio {
    /// Brings the panel up to date.
    pub(in crate::ui) fn draw_debugger(&mut self) {
        self.draw_state();
        self.draw_variables();
        self.draw_watches();
        self.draw_entities();
        self.draw_systems();
    }

    /// How many characters fit in a line of the state.
    fn state_width(&self) -> usize {
        let label = self.widgets.debugger.state[0].get().id();
        let pixels = self.ui.bounds(label).width() as f32;
        let characters = pixels * 96.0 / self.ui.dpi() as f32 / CHARACTER;
        let (first, fewest, most) = WIDTH;
        // A panel that was never open has no size yet.
        match characters as usize {
            0 => first,
            fits => fits.clamp(fewest, most),
        }
    }

    fn draw_state(&mut self) {
        let debugger = &self.debugger;
        let widgets = &self.widgets.debugger;
        let mut text = Vec::new();
        // First, so that a long error cannot push it out of sight.
        if debugger.stale {
            text.push(STALE.to_owned());
        }
        match &debugger.snapshot {
            Some(snapshot) => {
                let breakpoints = debugger.breakpoints.borrow();
                let state = debugger::state_line(snapshot, &breakpoints, &debugger.watches);
                text.push(state);
            }
            None if debugger.active => text.push("Starting…".to_owned()),
            None => text.push("Not debugging".to_owned()),
        }
        let width = self.state_width();
        let mut lines: Vec<String> = text.iter().flat_map(|t| wrap(t, width)).collect();
        if lines.len() > STATE_LINES {
            lines.truncate(STATE_LINES);
            lines[STATE_LINES - 1].push('…');
        }
        let snapshot = debugger.snapshot.as_ref();
        let buttons = (
            snapshot.is_some_and(resumable),
            snapshot.is_some_and(|s| s.stopped.is_none()),
        );
        let shown = &mut self.debugger.shown;
        if shown.state != lines {
            for (index, label) in widgets.state.iter().enumerate() {
                label
                    .get()
                    .set_text(lines.get(index).map_or("", String::as_str));
            }
            shown.state = lines;
        }
        if shown.buttons != Some(buttons) {
            for button in &widgets.go {
                button.get().set_enabled(buttons.0);
            }
            widgets.pause.get().set_enabled(buttons.1);
            shown.buttons = Some(buttons);
        }
    }

    fn draw_variables(&mut self) {
        let debugger = &mut self.debugger;
        let widgets = &self.widgets.debugger;
        let snapshot = debugger.snapshot.as_ref();
        let calls = snapshot.map(debugger::calls).unwrap_or_default();
        let selected = snapshot
            .map(|s| s.selected)
            .filter(|&row| row < calls.len());
        let shown: &mut Shown = &mut debugger.shown;
        let list = widgets.calls.get();
        if shown.calls != calls {
            let rows: Vec<Vec<String>> = calls
                .iter()
                .map(|call| vec![call.name.clone(), call.place.clone()])
                .collect();
            list.refresh_model(rows);
            list.select(selected);
            shown.calls = calls;
        } else if shown.call != selected {
            list.select(selected);
        }
        shown.call = selected;
        let opened = &debugger.variables_opened;
        let nodes = snapshot.map(|s| debugger::variables(s, opened));
        fill_tree(
            &widgets.variables.get(),
            &mut shown.variables,
            nodes.unwrap_or_default(),
        );
    }

    fn draw_watches(&mut self) {
        let debugger = &mut self.debugger;
        let widgets = &self.widgets.debugger;
        let snapshot = debugger.snapshot.as_ref();
        let values = snapshot.map_or(&[][..], |s| &s.watches);
        let nodes = debugger::watch_list(&debugger.watches, values);
        fill_tree(&widgets.watches.get(), &mut debugger.shown.watches, nodes);
        if debugger.shown.problem != debugger.problem {
            widgets.problem.get().set_text(&debugger.problem);
            debugger.shown.problem.clone_from(&debugger.problem);
        }
    }

    fn draw_entities(&mut self) {
        let snapshot = self.debugger.snapshot.as_ref();
        // Between runs the chooser stays as it was.
        let names = match snapshot {
            Some(snapshot) => snapshot.components.clone(),
            None => self.debugger.shown.components.clone().unwrap_or_default(),
        };
        if self.debugger.shown.components.as_ref() != Some(&names) {
            self.make_filter(&names);
            self.debugger.shown.components = Some(names);
        }
        let debugger = &mut self.debugger;
        let nodes = debugger.snapshot.as_ref().map(|snapshot| {
            let filter = debugger.filter.as_deref();
            debugger::entities(snapshot, filter, &debugger.entities_opened)
        });
        fill_tree(
            &self.widgets.debugger.entities.get(),
            &mut debugger.shown.entities,
            nodes.unwrap_or_default(),
        );
    }

    /// Makes the chooser of components, which cannot take other names.
    fn make_filter(&mut self, names: &[String]) {
        let filter = self.debugger.filter.as_ref();
        let chosen = filter.and_then(|f| names.iter().position(|n| n == f));
        if chosen.is_none() {
            self.debugger.filter = None;
        }
        let chosen = chosen.map_or(0, |index| index + 1);
        let mut items = vec!["All components"];
        items.extend(names.iter().map(String::as_str));
        let layout = column().child(
            combo_box(&items)
                .on_select(|row| Msg::Debugger(DebuggerMsg::EntityFilter(row)))
                .then(move |combo| {
                    combo.select(chosen);
                    combo
                })
                .height(28),
        );
        if let Err(error) = self.widgets.debugger.filter.get().set_layout(layout) {
            self.log(format!("cannot show the components: {error}"));
        }
    }

    fn draw_systems(&mut self) {
        let debugger = &mut self.debugger;
        let widgets = &self.widgets.debugger;
        let snapshot = debugger.snapshot.as_ref();
        let rows = snapshot.map(debugger::systems).unwrap_or_default();
        let list = widgets.systems.get();
        if debugger.shown.systems != rows {
            list.refresh_model(Systems(rows.clone()));
            debugger.shown.systems = rows;
        }
        let row = list.selected().and_then(|r| debugger.shown.systems.get(r));
        let system = row.and_then(|r| snapshot?.systems.get(r.system));
        let wanted = match system {
            Some(system) => (
                format!("Stop when `{}` begins", system.name),
                system.breaks,
                true,
            ),
            None => ("Choose a system to stop at it".to_owned(), false, false),
        };
        if debugger.shown.system_box.as_ref() != Some(&wanted) {
            let checkbox = widgets.system_box.get();
            checkbox.set_text(&wanted.0);
            checkbox.set_checked(wanted.1);
            checkbox.set_enabled(wanted.2);
            debugger.shown.system_box = Some(wanted);
        }
    }
}
