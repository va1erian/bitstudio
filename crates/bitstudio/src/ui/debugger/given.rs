//! The breakpoints the running game was given.

use rivet_pc::debug::Breakpoint;

/// The list last sent, whose numbers snapshots use, and which of the window's
/// breakpoints each entry is.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Given {
    pub ids: Vec<u64>,
    pub list: Vec<Breakpoint>,
}

impl Given {
    /// This list without those `kept` no longer knows: what a game gets whose
    /// code is older than the editors'. One that goes names no file, which no
    /// statement is in, so that the others keep their numbers.
    pub fn without_removed(&self, kept: impl Fn(u64) -> bool) -> Given {
        let mut list = self.list.clone();
        for (&id, breakpoint) in self.ids.iter().zip(&mut list) {
            if !kept(id) {
                breakpoint.file.clear();
            }
        }
        Given {
            ids: self.ids.clone(),
            list,
        }
    }
}
