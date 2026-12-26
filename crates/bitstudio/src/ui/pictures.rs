//! Pictures in the tabs, and moving them to a window and back.

use super::form::Form;
use super::msg::Msg;
use super::state::Studio;
use super::tab::{Page, PicturePage, title};
use crate::assets::AssetFile;
use bitstudio_editors::{OnMove, Picture, PictureTab, TabHooks};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use xui::Ui;
use xui::arrange::{Handle, LayoutExt, build, column};
use xui::backend::BackendError;

/// Where a picture was when its user moved it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// The tab with this number.
    Tab(u64),
    Window,
}

/// The pictures given up by their editors and not yet shown again. Messages
/// must be able to cross threads and pictures cannot, so they wait here.
pub(super) type Moving = Rc<RefCell<Vec<(Place, Picture)>>>;

impl Studio {
    /// Opens a picture of the project in a tab, or selects its tab.
    pub(super) fn open_picture(&mut self, file: AssetFile) -> Result<(), String> {
        let path = file.project.join(&file.name);
        if let Some(index) = self.tabs.iter().position(|t| t.name() == file.name) {
            self.select_tab(index);
            return Ok(());
        }
        if self.asset_editors.is_open(&path) {
            return Err(format!(
                "{} is open in its own window. Choose View > Attach as a Tab there to have it here.",
                file.name
            ));
        }
        let saved = file.saved;
        let picture =
            Picture::open(path, file.target, move |_| saved()).map_err(|e| e.to_string())?;
        self.show_picture(&file.name, &picture)
    }

    /// Adds a tab for `picture`, the project's file `name`.
    fn show_picture(&mut self, name: &str, picture: &Picture) -> Result<(), String> {
        let id = self.new_tab_id();
        let hooks = TabHooks {
            on_move: self.on_move(Place::Tab(id)),
            on_dirty: Box::new(move || Msg::PictureChanged(id)),
            on_close: Box::new(move || Msg::PictureClosed(id)),
        };
        let shown = picture.clone();
        let editor: Handle<PictureTab<Msg>> = Handle::new();
        let layout = column().child(
            build(move |ui| {
                shown
                    .in_widget(ui, hooks)
                    .map_err(|error| BackendError::Other(error.to_string()))
            })
            .bind(&editor)
            .fill(1),
        );
        let page = PicturePage {
            name: name.to_owned(),
            editor,
        };
        // Its state is known once its widgets are there.
        self.add_tab(id, title(name, false), layout, || Page::Picture(page))
            .map_err(|error| error.to_string())
    }

    /// The picture in the tab numbered `id` got or lost unsaved changes.
    pub(super) fn picture_changed(&mut self, id: u64) {
        if let Some(index) = self.tabs.iter().position(|t| t.id == id) {
            self.retitle(index);
        }
    }

    /// The editor in the tab numbered `id` closed itself, having asked about
    /// unsaved changes.
    pub(super) fn picture_closed(&mut self, id: u64) {
        if let Some(index) = self.tabs.iter().position(|t| t.id == id) {
            self.close_tab(index);
        }
    }

    /// The user dragged the tab at `index` out of the strip.
    pub(super) fn tab_pulled(&mut self, index: usize) {
        match self.tabs.get(index).map(|tab| &tab.page) {
            Some(Page::Picture(picture)) => {
                let editor = picture.editor.get();
                editor.run(bitstudio_editors::PictureCommand::Move);
            }
            Some(Page::Guide(_)) => self.detach_guide(index),
            _ => self.say("Only pictures and the guide can have a window of their own"),
        }
    }

    pub(super) fn detach_tab(&mut self) {
        if let Some(index) = self.current_index() {
            self.tab_pulled(index);
        }
    }

    /// What an editor in `place` calls to have its picture moved.
    fn on_move(&self, place: Place) -> OnMove {
        let (moving, ui) = (Rc::clone(&self.moving), self.ui.clone());
        Rc::new(move |picture| {
            moving.borrow_mut().push((place, picture));
            ui.emit(Msg::PicturesMoved);
        })
    }

    /// Shows the pictures given up by their editors in the other place.
    pub(super) fn pictures_moved(&mut self, ui: &Ui<Msg>) {
        for (place, picture) in self.moving.take() {
            let outcome = match place {
                Place::Tab(id) => {
                    self.picture_closed(id);
                    self.detach(&picture, ui)
                        .or_else(|problem| self.attach(&picture).and(Err(problem)))
                }
                Place::Window => self
                    .attach(&picture)
                    .or_else(|problem| self.detach(&picture, ui).and(Err(problem))),
            };
            if let Err(problem) = outcome {
                self.open_form(Form::message("Cannot move the picture", &problem), ui);
            }
        }
    }

    fn detach(&mut self, picture: &Picture, ui: &Ui<Msg>) -> Result<(), String> {
        let on_move = self.on_move(Place::Window);
        self.asset_editors.show_picture(ui, picture, on_move)
    }

    fn attach(&mut self, picture: &Picture) -> Result<(), String> {
        let name = self.name_of(picture.path());
        let name = name.ok_or("Its project is not open.")?;
        self.show_picture(&name, picture)
    }

    /// The project's name for the file at `path`, if it is in the project.
    fn name_of(&self, path: &Path) -> Option<String> {
        let inside = path.strip_prefix(self.project.as_ref()?.root()).ok()?;
        Some(inside.to_string_lossy().replace('\\', "/"))
    }

    /// Whether a tab edits the picture at `name`, or one in that folder.
    pub(super) fn picture_open_in(&self, name: &str) -> bool {
        let inside = |file: &str| {
            file.strip_prefix(name)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        };
        let mut pictures = self.tabs.iter().filter_map(|tab| tab.picture());
        pictures.any(|picture| inside(&picture.name))
    }
}
