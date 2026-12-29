//! A game on its own thread.

use super::program::{Options, Program};
use super::runner::Order;
use super::shared::{Shared, Signal};
use crate::jobs::panic_message;
use rivet_machine::Pad;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{self, Sender};
use std::thread::JoinHandle;

/// What the window has of the thread. Dropping it stops the thread and waits for it.
pub(super) struct Link {
    orders: Option<Sender<Order>>,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Link {
    /// `notify` is called on the thread.
    pub(super) fn start(
        program: Program,
        options: Options,
        shared: Arc<Shared>,
        notify: impl Fn(Signal) + Send + 'static,
    ) -> Link {
        let (orders, inbox) = mpsc::channel();
        let theirs = shared.clone();
        let thread = std::thread::spawn(move || {
            let notify: Rc<dyn Fn(Signal)> = Rc::new(notify);
            contained(&*notify, || {
                match program.start(options, theirs, notify.clone()) {
                    Ok(runner) => runner.run(&inbox),
                    Err(error) => notify(Signal::Failed(error)),
                }
            });
        });
        Link {
            orders: Some(orders),
            shared,
            thread: Some(thread),
        }
    }

    pub(super) fn send(&self, order: Order) {
        if let Some(orders) = &self.orders {
            // It is refused when the thread has ended.
            let _ = orders.send(order);
            self.shared.interrupt();
        }
    }

    pub(super) fn set_pads(&self, shared: &Shared, pads: [Pad; 2]) {
        shared.set_pads(pads);
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        // Closing the channel is what ends the loop.
        self.orders = None;
        self.shared.interrupt();
        if let Some(thread) = self.thread.take() {
            // The thread only panics if `notify` does.
            let _ = thread.join();
        }
    }
}

/// Runs `work`, reporting a panic of the machine as a failure of the game.
pub(super) fn contained(notify: &dyn Fn(Signal), work: impl FnOnce()) {
    if let Err(panic) = catch_unwind(AssertUnwindSafe(work)) {
        let message = panic_message(panic.as_ref());
        notify(Signal::Failed(format!("the machine crashed: {message}")));
    }
}
