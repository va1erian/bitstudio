//! Building between the frames that are played, in a web worker, which has no threads.

use super::super::Command;
use super::{Job, Work};
use rivet_files::time::Instant;
use std::cell::RefCell;
use std::sync::mpsc::Sender;

/// What is built.
pub(in super::super) struct Builder {
    work: RefCell<Option<Work>>,
    done: Sender<Command>,
}

impl Builder {
    /// Its results go to `done`.
    pub fn new(done: Sender<Command>) -> Builder {
        Builder {
            work: RefCell::new(None),
            done,
        }
    }

    /// Does `job` next, instead of any that is not done.
    pub fn start(&self, job: Job) {
        self.work.replace(Some(Work::new(job)));
    }

    /// Builds until then, but a little in any case. Whether there is more to do.
    pub fn work(&self, until: Instant) -> bool {
        let mut work = self.work.borrow_mut();
        while let Some(going) = &mut *work {
            if !going.step(&self.done) {
                *work = None;
            }
            if Instant::now() >= until {
                break;
            }
        }
        work.is_some()
    }
}
