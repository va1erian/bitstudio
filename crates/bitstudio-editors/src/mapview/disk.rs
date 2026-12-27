//! Writing the map and reading it again, without destroying what another
//! program wrote to the file in the meantime.

use rivet_assets::{Map, Thing};
use xui_core::app::Ui;

use super::file::read;
use super::view::MapView;
use crate::EditorError;
use crate::map::Document;
use crate::project::{changed_on_disk, write_atomic};

impl<M: 'static> MapView<M> {
    /// Writes the file and tells the save hook. The failure is also shown in
    /// the status bar.
    ///
    /// A file that changed since it was read or written here is left alone:
    /// [`take_conflict`](MapView::take_conflict) then tells the host to ask
    /// whether to [`overwrite`](MapView::overwrite) or
    /// [`reload`](MapView::reload).
    pub fn save(&mut self) -> Result<(), EditorError> {
        let changed = changed_on_disk(&self.path, &self.disk).inspect_err(|error| {
            self.state.borrow_mut().message = Some(format!("Save failed: {error}"));
        })?;
        if changed {
            self.conflict = true;
            let what = "another program changed the file; it was not overwritten";
            self.state.borrow_mut().message = Some(format!("Save failed: {what}"));
            return Err(EditorError::file(&self.path, what));
        }
        self.overwrite()
    }

    /// Writes the file whatever it holds now.
    pub fn overwrite(&mut self) -> Result<(), EditorError> {
        let result = {
            let mut state = self.state.borrow_mut();
            state.finish_drag();
            state.editor.document.end_stroke();
            let text = state.editor.document.map().to_text().into_bytes();
            let result = write_atomic(&self.path, &text);
            match &result {
                Ok(()) => {
                    self.disk = text;
                    state.editor.document.mark_saved();
                    state.message = Some("Saved".to_string());
                }
                Err(error) => state.message = Some(format!("Save failed: {error}")),
            }
            result
        };
        if result.is_ok() {
            (self.on_saved)(&self.path);
        }
        result
    }

    /// Whether a save was refused since the last call because the file had
    /// changed.
    pub fn take_conflict(&mut self) -> bool {
        std::mem::take(&mut self.conflict)
    }

    /// Takes up the file as it is now, giving up the changes made here and
    /// their history. A file that cannot be read leaves everything as it was.
    pub fn reload(&mut self, ui: &Ui<M>) -> Result<(), EditorError> {
        let outcome = read(&self.path).map(|(disk, map)| self.adopt(disk, map));
        if let Err(error) = &outcome {
            self.state.borrow_mut().message = Some(format!("Reload failed: {error}"));
        }
        self.sync(ui);
        outcome
    }

    /// Reads the map again if another program changed its file and nothing
    /// here would be lost. A host that embeds a [`MapView`] calls this every
    /// so often, as a map window does.
    pub fn check_file(&mut self, ui: &Ui<M>) {
        if self.take_up_changes(ui) {
            self.sync(ui);
        }
    }

    /// [`check_file`](MapView::check_file) without bringing the widgets up to
    /// date. True when the map was read again.
    ///
    /// Unsaved changes and a drag keep the map as it is; saving then asks what
    /// to do. A file that is gone or cannot be read is left for later, as
    /// another program may still be writing it.
    pub(super) fn take_up_changes(&mut self, ui: &Ui<M>) -> bool {
        {
            let state = self.state.borrow();
            if state.editor.is_dragging() || state.level.placing.is_dragging() {
                return false;
            }
        }
        let Ok((disk, map)) = read(&self.path) else {
            return false;
        };
        if disk == self.disk {
            return false;
        }
        // A number typed and not yet taken is a change like any other. A field
        // that only has the keyboard is none.
        self.finish_typing(ui);
        if self.state.borrow().editor.document.is_dirty() {
            return false;
        }
        // The same map written differently keeps the history.
        if map == *self.state.borrow().editor.document.map() {
            self.disk = disk;
            return false;
        }
        // What is typed next must not go to whatever the fields then show.
        if self.is_typing(ui)
            && let Some(canvas) = self.handles.canvas.try_get()
        {
            ui.focus(canvas.id());
        }
        self.adopt(disk, map);
        let mut state = self.state.borrow_mut();
        state
            .message
            .get_or_insert_with(|| "Read again: the file changed".to_string());
        true
    }

    /// Edits `map`, read from `disk`, from now on. The history goes: undoing
    /// into the old map would save over what the other program did. The view
    /// stays where it is, and so does the choice of a thing that still exists.
    fn adopt(&mut self, disk: Vec<u8>, map: Map) {
        self.disk = disk;
        let mut state = self.state.borrow_mut();
        state.finish_drag();
        let state = &mut *state;
        let old = state.editor.document.map();
        let selected = state.level.placing.selected(old);
        let chosen = selected.and_then(|index| Some((index, old.things.get(index)?)));
        let kept = chosen.and_then(|(index, thing)| same_thing(&map, index, thing));
        let tiles_change = (&old.tiles, old.block) != (&map.tiles, map.block);
        state.editor.document = Document::new(map);
        state.level.placing.select(kept);
        state.level.hover = None;
        let map = state.editor.document.map();
        state.map.cells = (u32::from(map.width), u32::from(map.height));
        // A smaller map may leave the view outside it.
        state.map.scroll((0, 0));
        if tiles_change {
            state.chosen = None;
        }
        state.reload_tiles();
        state.touch_level();
        self.sized = (0, 0);
    }
}

/// Where `thing`, which was at `index`, is in `map`, if it is there unchanged.
pub(super) fn same_thing(map: &Map, index: usize, thing: &Thing) -> Option<usize> {
    let same = |other: &Thing| {
        (&other.kind, other.x, other.y, &other.values, other.life)
            == (&thing.kind, thing.x, thing.y, &thing.values, thing.life)
    };
    if map.things.get(index).is_some_and(same) {
        return Some(index);
    }
    map.things.iter().position(same)
}
