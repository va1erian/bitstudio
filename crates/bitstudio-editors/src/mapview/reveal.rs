//! Showing the thing that is on a line of the map's file, for a problem found
//! there.

use rivet_assets::{Map, Thing};
use xui_core::app::Ui;

use super::disk::same_thing;
use super::view::MapView;
use crate::map::Tool;

impl<M: 'static> MapView<M> {
    /// Chooses the thing on `line` of the file, counting from 1, with the
    /// things tool, and scrolls to it. The status bar says when it cannot.
    pub(super) fn show_line(&mut self, line: usize, ui: &Ui<M>) {
        // A map without changes of its own shows the file the line is of.
        self.take_up_changes(ui);
        let thing = thing_on(self.file.path(), line);
        let mut state = self.state.borrow_mut();
        state.finish_drag();
        let map = state.editor.document.map();
        let found = thing.and_then(|(index, thing)| same_thing(map, index, &thing));
        let Some(index) = found else {
            state.message = Some(format!("The thing on line {line} is not in this map"));
            return;
        };
        state.set_tool(Tool::Things);
        state.show_thing(index);
    }
}

/// The thing on `line` of the map in `path`, and its place among the things.
fn thing_on(path: &std::path::Path, line: usize) -> Option<(usize, Thing)> {
    let text = rivet_files::fs::read_to_string(path).ok()?;
    let (map, lines) = Map::parse_with_lines(&text).ok()?;
    let index = lines.iter().position(|&at| at == line)?;
    Some((index, map.things.into_iter().nth(index)?))
}
