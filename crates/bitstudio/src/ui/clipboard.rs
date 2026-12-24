//! The clipboard for notes.

use std::cell::RefCell;
use std::rc::Rc;

use super::msg::Msg;
use xui::Ui;

/// Where copied notes go.
pub enum Clipboard {
    /// The computer's, which other programs see too.
    System,
    /// One of the window's own, so that a test leaves the user's alone.
    Private(Rc<RefCell<String>>),
}

impl Clipboard {
    pub(super) fn get(&self, ui: &Ui<Msg>) -> String {
        match self {
            Clipboard::System => ui.clipboard_text().unwrap_or_default(),
            Clipboard::Private(text) => text.borrow().clone(),
        }
    }

    pub(super) fn set(&self, ui: &Ui<Msg>, new: &str) {
        match self {
            Clipboard::System => ui.set_clipboard_text(new),
            Clipboard::Private(text) => new.clone_into(&mut text.borrow_mut()),
        }
    }
}
