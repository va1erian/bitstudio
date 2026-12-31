//! Everything a host chooses when it builds the app.

use std::cell::RefCell;
use std::rc::Rc;

use crate::machine::Machine;
use crate::storage::{PaletteStore, Storage};
use crate::view::{Observer, Session};

/// The host's choices for [`PaintApp::build_with`](super::PaintApp::build_with).
pub struct Setup {
    /// The file that is edited.
    pub storage: Rc<dyn Storage>,
    /// Where the app reports its state.
    pub observer: Rc<RefCell<Observer>>,
    /// Where palettes are kept; without it they cannot be saved.
    pub palettes: Option<Rc<dyn PaletteStore>>,
    /// The machines the picture may end up on, the likeliest first.
    pub machines: Vec<Rc<dyn Machine>>,
    /// What the View menu calls moving the editor elsewhere ([`Msg::Move`](crate::Msg::Move)).
    /// Without it the menu has no such row.
    pub move_label: Option<&'static str>,
    /// The state of an editor this one takes the place of. It is taken once
    /// everything that can fail has worked, so a failure does not lose it.
    pub session: Rc<RefCell<Option<Session>>>,
}

impl Setup {
    /// A setup with only a storage.
    pub fn new(storage: Rc<dyn Storage>) -> Setup {
        Setup {
            storage,
            observer: Rc::new(RefCell::new(Observer::default())),
            palettes: None,
            machines: Vec::new(),
            move_label: None,
            session: Rc::default(),
        }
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
    /// `label`, whose [`Msg::Move`](crate::Msg::Move) the host answers with
    /// [`PaintApp::leave`](super::PaintApp::leave).
    pub fn with_move(mut self, label: &'static str) -> Setup {
        self.move_label = Some(label);
        self
    }

    /// Takes the place of the editor whose state is in `session`, if any is.
    pub fn with_session(mut self, session: Rc<RefCell<Option<Session>>>) -> Setup {
        self.session = session;
        self
    }
}
