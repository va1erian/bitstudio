//! Work done off the user interface's thread.

mod build;
mod check;
mod measure;
mod worker;

pub use build::{BuildOutcome, BuildRequest, Export, run as build, run_debug as build_debug};
pub use check::{CheckRequest, CheckResult, run as check, sources};
pub use measure::{Measured, run as measure};
pub use worker::Worker;

use rivet_project::Problem;
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Runs `work`, turning a panic into a problem so that one bad source cannot
/// take the window down.
fn guarded<T>(work: impl FnOnce() -> Result<T, Vec<Problem>>) -> Result<T, Vec<Problem>> {
    catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|panic| {
        let message = panic_message(panic.as_ref());
        Err(vec![Problem::general(format!(
            "internal error in the compiler: {message}"
        ))])
    })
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
