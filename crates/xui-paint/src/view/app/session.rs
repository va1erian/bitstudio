//! Moving an editor to another window: what one [`PaintApp`] leaves behind and
//! the next one takes up.
//!
//! A widget cannot change windows, so the host closes the app in one place and
//! builds it again in another. Everything the user would miss goes along: the
//! picture with its history, the colours, the clipboard and the view.

use std::path::PathBuf;
use std::rc::Rc;

use xui_core::app::{App, Ui};

use super::saved::Saved;
use super::{Msg, PaintApp};
use crate::model::{Bitmap, Model, Swatches};
use crate::view::SystemClipboard;
use crate::view::canvas::View;
use crate::view::preview::PreviewView;

/// An editor's state without its widgets, from [`PaintApp::leave`].
pub struct Session {
    pub(super) model: Model,
    pub(super) saved: Saved,
    pub(super) swatches: Swatches,
    pub(super) machine: usize,
    pub(super) current_path: Option<PathBuf>,
    pub(super) system: Option<Rc<dyn SystemClipboard>>,
    pub(super) outdated: Option<Bitmap>,
    pub(super) view: View,
    pub(super) preview: PreviewView,
}

impl PaintApp {
    /// Ends what is in progress (a stroke, a dialog) and gives up the state,
    /// for [`Setup::with_session`](super::Setup::with_session). The app is
    /// left with an empty picture; the host closes it.
    pub fn leave(&mut self, ui: &mut Ui<Msg>) -> Session {
        self.update(Msg::Move, ui);
        Session {
            view: self.canvas.view(),
            preview: self.preview.view(ui),
            model: std::mem::replace(&mut self.model, Model::new(1, 1)),
            saved: std::mem::take(&mut self.saved),
            swatches: std::mem::take(&mut self.colors.swatches),
            machine: self.colors.machine(),
            current_path: self.current_path.take(),
            system: self.system.take(),
            outdated: self.outdated.take(),
        }
    }

    /// Takes the place of the app that left `session`.
    pub(super) fn resume(&mut self, ui: &Ui<Msg>, session: Session) {
        self.model = session.model;
        self.saved = session.saved;
        self.colors.swatches = session.swatches;
        self.set_machine(session.machine);
        self.sidebar.choose_machine(session.machine);
        self.current_path = session.current_path;
        self.system = session.system;
        self.outdated = session.outdated;
        self.canvas.resume(session.view, &self.model);
        self.preview.resume(ui, session.preview);
    }
}
