//! Temporaries that turn out not to be needed.
//!
//! An intermediate result is stored as soon as it is computed, because what
//! follows may need A. Often it is still in A when it is used, and then the
//! store was for nothing.

use std::ops::Range;

use crate::alloc::{TEMPS, TEMPS_SIZE};

/// The stores into temporaries in use, in the order of the text.
#[derive(Default)]
pub(super) struct Temps {
    stores: Vec<Store>,
}

struct Store {
    at: u16,
    text: Range<usize>,
    read: bool,
}

impl Temps {
    /// Notes the instruction at `text` storing a word at `at`.
    pub fn stored(&mut self, at: u16, text: Range<usize>) {
        if (TEMPS..TEMPS + TEMPS_SIZE).contains(&at) {
            let read = false;
            self.stores.push(Store { at, text, read });
        }
    }

    /// Notes a use of the word at `at`, which may overlap two others.
    pub fn read(&mut self, at: u16) {
        for store in &mut self.stores {
            store.read |= store.at.abs_diff(at) < 2;
        }
    }

    /// Forgets the temporaries from `first` up, and removes the stores into
    /// those nothing has read.
    pub fn release(&mut self, first: u16, text: &mut String) {
        for i in (0..self.stores.len()).rev() {
            if self.stores[i].at < first {
                continue;
            }
            let store = self.stores.remove(i);
            if store.read {
                continue;
            }
            text.replace_range(store.text.clone(), "");
            for later in &mut self.stores[i..] {
                later.text.start -= store.text.len();
                later.text.end -= store.text.len();
            }
        }
    }
}
