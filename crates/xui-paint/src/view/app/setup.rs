//! Everything a host chooses when it builds the app.

use std::cell::RefCell;
use std::rc::Rc;

use xui_core::widget::FileSystem;

use crate::machine::Machine;
use crate::model::text::TextRasterizer;
use crate::storage::{PaletteStore, Storage};
use crate::view::{Msg, Observer, Session};

/// The host's choices for [`PaintApp::build_with`](super::PaintApp::build_with).
pub struct Setup {
    /// Where Save and Open go without a dialog.
    pub storage: Rc<dyn Storage>,
    /// The file system behind the Open and Save As dialogs; they are wired
    /// when this is set and the storage supports paths.
    pub fs: Option<Rc<dyn FileSystem>>,
    /// Where the app reports its state.
    pub observer: Rc<RefCell<Observer>>,
    /// The Text tool's rasterizer, with the fonts the host registered on it.
    /// Without one the editor does not offer the tool.
    pub text: Option<Rc<dyn TextRasterizer>>,
    /// Where palettes are kept; without it they cannot be saved.
    pub palettes: Option<Rc<dyn PaletteStore>>,
    /// The machines the picture may end up on, the likeliest first.
    pub machines: Vec<Rc<dyn Machine>>,
    /// What the View menu calls moving the editor elsewhere ([`Msg::Move`]).
    /// Without it the menu has no such row.
    pub move_label: Option<&'static str>,
    /// The messages whose menu rows are off and whose keys are the host's.
    pub withheld: Vec<Msg>,
    /// The state of an editor this one takes the place of. It is taken once
    /// everything that can fail has worked, so a failure does not lose it.
    pub session: Rc<RefCell<Option<Session>>>,
}

impl Setup {
    /// A setup with only a storage.
    pub fn new(storage: Rc<dyn Storage>) -> Setup {
        Setup {
            storage,
            fs: None,
            observer: Rc::new(RefCell::new(Observer::default())),
            text: None,
            palettes: None,
            machines: Vec::new(),
            move_label: None,
            withheld: Vec::new(),
            session: Rc::default(),
        }
    }

    /// Adds the Open and Save As dialogs over `fs`.
    pub fn with_files(mut self, fs: Rc<dyn FileSystem>) -> Setup {
        self.fs = Some(fs);
        self
    }

    /// Reports to `observer`.
    pub fn with_observer(mut self, observer: Rc<RefCell<Observer>>) -> Setup {
        self.observer = observer;
        self
    }

    /// Keeps palettes in `palettes`.
    pub fn with_palettes(mut self, palettes: Rc<dyn PaletteStore>) -> Setup {
        self.palettes = Some(palettes);
        self
    }

    /// Shows the colours of the finished picture on `machines`.
    pub fn with_machines(mut self, machines: Vec<Rc<dyn Machine>>) -> Setup {
        self.machines = machines;
        self
    }

    /// Lets the user move the editor elsewhere: the View menu gets the row
    /// `label`, whose [`Msg::Move`] the host answers with
    /// [`PaintApp::leave`](super::PaintApp::leave).
    pub fn with_move(mut self, label: &'static str) -> Setup {
        self.move_label = Some(label);
        self
    }

    /// Turns the menu rows of `messages` off and leaves their keys to the host.
    pub fn without(mut self, messages: &[Msg]) -> Setup {
        self.withheld = messages.to_vec();
        self
    }

    /// Takes the place of the editor whose state is in `session`, if any is.
    pub fn with_session(mut self, session: Rc<RefCell<Option<Session>>>) -> Setup {
        self.session = session;
        self
    }

    /// Gives the Text tool a rasterizer.
    pub fn with_text(mut self, text: Rc<dyn TextRasterizer>) -> Setup {
        self.text = Some(text);
        self
    }
}
