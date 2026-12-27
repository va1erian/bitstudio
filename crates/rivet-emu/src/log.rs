//! What PlayStation programs print.
//!
//! The starpsx core hands it over as events of the `tracing` crate, one for each line,
//! with the text in a field named `[TTY]` (`check_for_tty_output` in its
//! `core/src/lib.rs`).

use std::sync::{Arc, Mutex, PoisonError};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Dispatch, Event, Level, Metadata, Subscriber};

/// Lines beyond this many are dropped until someone takes the log.
const LIMIT: usize = 1000;

type Lines = Arc<Mutex<Vec<String>>>;

/// The lines printed while [`Log::listen`] runs something.
pub(crate) struct Log {
    lines: Lines,
    dispatch: Dispatch,
}

impl Log {
    pub(crate) fn new() -> Log {
        let lines = Lines::default();
        let dispatch = Dispatch::new(Listener(Arc::clone(&lines)));
        Log { lines, dispatch }
    }

    /// Runs `work`, and keeps what it prints on this thread.
    pub(crate) fn listen<T>(&self, work: impl FnOnce() -> T) -> T {
        tracing::dispatcher::with_default(&self.dispatch, work)
    }

    pub(crate) fn take(&self) -> Vec<String> {
        // A line is pushed whole, so a panic cannot leave half of one.
        let mut lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut *lines)
    }
}

struct Listener(Lines);

impl Subscriber for Listener {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.is_event()
            && *metadata.level() == Level::INFO
            && metadata.fields().field("[TTY]").is_some()
    }

    // Spans are never enabled, but have to have a number.
    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        event.record(&mut Printed(&self.0));
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

struct Printed<'a>(&'a Lines);

impl Visit for Printed<'_> {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "[TTY]" {
            let mut lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            if lines.len() < LIMIT {
                lines.push(format!("{value:?}"));
            }
        }
    }
}
