//! Pictures, maps, levels, meshes and figures in the tabs, and moving them to a window and back.

use super::form::Form;
use super::msg::Msg;
use super::state::Studio;
use super::tab::{AssetPage, Page, Tab, title};
use bitstudio_editors::{Asset, EditorCommand, EditorTab, OnMove, TabHooks};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use xui::Ui;
use xui::arrange::{Handle, LayoutExt, build, column};
use xui::backend::BackendError;

/// Where an editor was when its user moved it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// The tab with this number.
    Tab(u64),
    Window,
}

/// What editors gave up and is not yet shown again. Messages must be able to
/// cross threads and assets cannot, so they wait here.
pub(super) type Moving = Rc<RefCell<Vec<(Place, Asset)>>>;

impl Studio {
    /// Selects the tab of the editor of the file `name`, if there is one, and
    /// shows there what is on `line`.
    pub(super) fn select_asset(&mut self, name: &str, line: Option<usize>) -> bool {
        let Some(index) = self.asset_tab(name) else {
            return false;
        };
        self.select_tab(index);
        if let (Some(line), Some(page)) = (line, self.tabs[index].asset()) {
            page.editor.get().show_line(line);
        }
        true
    }

    /// The tab in which the file `name` has the editor for its kind.
    pub(super) fn asset_tab(&self, name: &str) -> Option<usize> {
        let is_it = |tab: &Tab| tab.asset().is_some_and(|page| page.name == name);
        self.tabs.iter().position(is_it)
    }

    /// Adds a tab for `asset`, the project's file `name`.
    pub(super) fn show_asset(&mut self, name: &str, asset: &Asset) -> Result<(), String> {
        let id = self.new_tab_id();
        let hooks = TabHooks {
            on_move: self.on_move(Place::Tab(id)),
            on_dirty: Box::new(move || Msg::AssetChanged(id)),
            on_close: Box::new(move || Msg::AssetClosed(id)),
        };
        let shown = asset.clone();
        let editor: Handle<EditorTab<Msg>> = Handle::new();
        let layout = column().child(
            build(move |ui| {
                shown
                    .in_widget(ui, hooks)
                    .map_err(|error| BackendError::Other(error.to_string()))
            })
            .bind(&editor)
            .fill(1),
        );
        let page = AssetPage {
            name: name.to_owned(),
            editor,
        };
        // Its state is known once its widgets are there.
        self.add_tab(id, title(name, false), layout, || Page::Asset(page))
            .map_err(|error| error.to_string())
    }

    /// Has every editor of an asset read the other files that it shows again.
    pub(super) fn reload_assets(&mut self) {
        self.asset_editors.reload_assets();
        for page in self.tabs.iter().filter_map(Tab::asset) {
            page.editor.get().reload_assets();
        }
    }

    /// The asset in the tab numbered `id` got or lost unsaved changes.
    pub(super) fn asset_changed(&mut self, id: u64) {
        if let Some(index) = self.tabs.iter().position(|t| t.id == id) {
            self.retitle(index);
        }
    }

    /// The editor in the tab numbered `id` closed itself, having asked about
    /// unsaved changes.
    pub(super) fn asset_closed(&mut self, id: u64) {
        if let Some(index) = self.tabs.iter().position(|t| t.id == id) {
            self.close_tab(index);
        }
    }

    /// The user dragged the tab at `index` out of the strip.
    pub(super) fn tab_pulled(&mut self, index: usize) {
        match self.tabs.get(index).map(|tab| &tab.page) {
            Some(Page::Asset(asset)) => asset.editor.get().run(EditorCommand::Move),
            Some(Page::Guide(_)) => self.detach_guide(index),
            _ => self.say("Text and recordings stay in the main window"),
        }
    }

    pub(super) fn detach_tab(&mut self) {
        if let Some(index) = self.current_index() {
            self.tab_pulled(index);
        }
    }

    /// What an editor in `place` calls to have its file moved.
    fn on_move(&self, place: Place) -> OnMove {
        let (moving, ui) = (Rc::clone(&self.moving), self.ui.clone());
        Rc::new(move |asset| {
            moving.borrow_mut().push((place, asset));
            ui.emit(Msg::AssetsMoved);
        })
    }

    /// Shows what editors gave up in the other place.
    pub(super) fn assets_moved(&mut self, ui: &Ui<Msg>) {
        for (place, asset) in self.moving.take() {
            let outcome = match place {
                Place::Tab(id) => {
                    self.asset_closed(id);
                    self.detach(&asset, ui)
                        .or_else(|problem| self.attach(&asset).and(Err(problem)))
                }
                Place::Window => self
                    .attach(&asset)
                    .or_else(|problem| self.detach(&asset, ui).and(Err(problem))),
            };
            if let Err(problem) = outcome {
                self.open_form(Form::message("Cannot move the editor", &problem), ui);
            }
        }
    }

    fn detach(&mut self, asset: &Asset, ui: &Ui<Msg>) -> Result<(), String> {
        let on_move = self.on_move(Place::Window);
        self.asset_editors.show(ui, asset, on_move)
    }

    fn attach(&mut self, asset: &Asset) -> Result<(), String> {
        let name = self.name_of(asset.path());
        let name = name.ok_or("Its project is not open.")?;
        self.show_asset(&name, asset)
    }

    /// The project's name for the file at `path`, if it is in the project.
    fn name_of(&self, path: &Path) -> Option<String> {
        let inside = path.strip_prefix(self.project.as_ref()?.root()).ok()?;
        Some(inside.to_string_lossy().replace('\\', "/"))
    }

    /// Whether a tab has the editor of the file at `name`, or of one in that folder.
    pub(super) fn asset_open_in(&self, name: &str) -> bool {
        let inside = |file: &str| {
            file.strip_prefix(name)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        };
        let mut assets = self.tabs.iter().filter_map(Tab::asset);
        assets.any(|page| inside(&page.name))
    }
}
