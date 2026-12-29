//! Web workers for work that only matters while it is new.

use super::Job;
use bitstudio_page::{self as page, Heard, Role, wire};
use std::cell::RefCell;
use std::marker::PhantomData;
use std::rc::{Rc, Weak};
use std::time::Duration;

struct State<J> {
    doing: Option<J>,
    /// What waits; only the newest does.
    next: Option<J>,
    /// Started for the first job, and again after one that broke it.
    worker: Option<page::Worker>,
}

struct Shared<J: Job> {
    state: RefCell<State<J>>,
    deliver: Box<dyn Fn(J::Outcome)>,
}

/// One worker of the page that keeps only the newest request. Dropping this stops it.
pub struct Worker<J: Job>(Rc<Shared<J>>);

/// Gets ready to do one kind of job; `deliver` is called with what comes of each.
pub fn start<J: Job>(deliver: impl Fn(J::Outcome) + 'static) -> Worker<J> {
    Worker(Rc::new(Shared {
        state: RefCell::new(State {
            doing: None,
            next: None,
            worker: None,
        }),
        deliver: Box::new(deliver),
    }))
}

impl<J: Job> Worker<J> {
    /// Does `request` next, in place of any that is still waiting.
    pub fn request(&self, request: J) {
        self.0.state.borrow_mut().next = Some(request);
        self.0.go_on();
    }
}

impl<J: Job> Shared<J> {
    /// Hands over the job that waits, unless one is being done.
    fn go_on(self: &Rc<Self>) {
        let state = &mut *self.state.borrow_mut();
        if state.doing.is_some() {
            return;
        }
        let Some(job) = state.next.take() else {
            return;
        };
        let worker = state.worker.get_or_insert_with(|| {
            let shared = Rc::downgrade(self);
            page::Worker::start(J::ROLE, move |heard| heard_by(&shared, heard))
        });
        worker.send(&job);
        state.doing = Some(job);
    }
}

fn heard_by<J: Job>(shared: &Weak<Shared<J>>, heard: Heard) {
    let Some(shared) = shared.upgrade() else {
        return;
    };
    if matches!(heard, Heard::Died(_)) {
        // Also when it had nothing to do: the next job needs another one.
        shared.state.borrow_mut().worker = None;
    }
    let Some(job) = shared.state.borrow_mut().doing.take() else {
        return;
    };
    let outcome = match heard {
        Heard::Said(bytes) => wire::decode(&bytes),
        Heard::Died(why) => Err(why),
    };
    (shared.deliver)(outcome.unwrap_or_else(|why| job.broken(&why)));
    shared.go_on();
}

/// The worker's side: does every job it is sent.
struct Serving<J>(PhantomData<J>);

/// The role of doing every job of one kind.
pub(super) fn serving<J: Job>() -> Box<dyn Role> {
    Box::new(Serving::<J>(PhantomData))
}

impl<J: Job> Role for Serving<J> {
    fn asked(&mut self, message: &[u8]) -> Result<(), String> {
        page::say(&wire::decode::<J>(message)?.run());
        Ok(())
    }

    fn turn(&mut self) -> Option<Duration> {
        None
    }
}
