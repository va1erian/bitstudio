//! Makes the table a debugger reads ([`rivet_mir::debug`]).
//!
//! It only exists in a debug compile: the lowering of each of the program's own
//! functions fills a [`FunctionRecorder`], and [`assemble`] puts those together
//! with the declarations once the program's numbers are final.

mod function;
mod table;

pub use function::{FunctionRecorder, Recorded};
pub use table::{assemble, kind};
