//! Debugging a PC program: breakpoints, stepping, watches and a look at its
//! variables, entities and systems.
//!
//! [`build_debug`] compiles a program with the table that says what its code
//! means, and a [`Debugger`] runs it. A *statement* is what follows a
//! [`Stmt::Line`](rivet_mir::Stmt::Line) in a function that the table
//! describes; the machine only ever stops between instructions, before one.
//! Everything that is inspected is returned as owned data, for another thread.

mod breakpoint;
mod check;
mod condition;
mod debugger;
mod image;
mod inspect;
#[cfg(test)]
mod interrupt_tests;
mod lookout;
mod path;
mod probe;
mod testing;
mod value;
mod view;
mod watch;
mod watched;
mod world;

pub use rivet_mir::debug::{DebugInfo, FuncKind};

pub use breakpoint::Breakpoint;
pub use condition::Condition;
pub use debugger::{Debugger, Go, Outcome, Reason};
pub use image::{DebugImage, build_debug};
pub use inspect::Frame;
pub use path::{Path, Subscript};
pub use testing::{Failure, Note, Report, Shot, TestImage, TestOptions, build_tests};
pub use value::Variable;
pub use watch::Watch;
pub use watched::Watched;
pub use world::{Entity, EntityComponent, Query, System};
