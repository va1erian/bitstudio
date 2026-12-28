//! Work done off the user interface's thread.
//!
//! What can be asked is a [`Job`]: data in, data out. [`start`] makes a [`Worker`] for
//! one kind of it, which is a thread on a PC and a web worker in a page.

mod build;
mod check;
mod measure;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(not(target_arch = "wasm32"))]
mod worker;

pub use build::{BuildOutcome, BuildRequest, Export};
pub use check::{CheckRequest, CheckResult, sources};
pub use measure::{MeasureRequest, Measured};
#[cfg(target_arch = "wasm32")]
pub use web::{Worker, start};
#[cfg(not(target_arch = "wasm32"))]
pub use worker::{Worker, start};

use rivet_project::Problem;
use serde::{Serialize, de::DeserializeOwned};
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Something a [`Worker`] can be asked to do.
pub trait Job: Serialize + DeserializeOwned + Send + 'static {
    /// What comes of it.
    type Outcome: Serialize + DeserializeOwned + Send;

    /// What a page calls the worker that does it.
    const ROLE: &'static str;

    /// Does it.
    fn run(&self) -> Self::Outcome;

    /// What to say when that broke off with the panic `why`. On a PC [`Job::run`] itself
    /// catches it, which cannot be done in a page.
    fn broken(&self, why: &str) -> Self::Outcome;
}

/// What the web worker called `name` does, if it is one that does jobs.
#[cfg(target_arch = "wasm32")]
pub(crate) fn role(name: &str) -> Option<Box<dyn bitstudio_page::Role>> {
    Some(match name {
        CheckRequest::ROLE => web::serving::<CheckRequest>(),
        MeasureRequest::ROLE => web::serving::<MeasureRequest>(),
        BuildRequest::ROLE => web::serving::<BuildRequest>(),
        _ => return None,
    })
}

/// The problem that a panic with this message is.
fn internal(message: &str) -> Problem {
    Problem::general(format!("internal error in the compiler: {message}"))
}

/// Runs `work`, turning a panic into a problem so that one bad source cannot
/// take the window down.
fn guarded<T>(work: impl FnOnce() -> Result<T, Vec<Problem>>) -> Result<T, Vec<Problem>> {
    catch_unwind(AssertUnwindSafe(work))
        .unwrap_or_else(|panic| Err(vec![internal(&panic_message(panic.as_ref()))]))
}

/// What a caught panic said.
pub(crate) fn panic_message(panic: &(dyn Any + Send)) -> String {
    panic
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| panic.downcast_ref::<String>().cloned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panic_becomes_a_problem() {
        let outcome: Result<(), _> = guarded(|| panic!("boom {}", 1));
        assert!(outcome.unwrap_err()[0].message.ends_with("boom 1"));
    }
}
