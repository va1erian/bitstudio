//! What is known of the tests of a program, beside its MIR.
//!
//! A program with tests has two threads: the game, which begins at
//! [`Program::entry`](crate::Program::entry), and one of the tests. They share the
//! variables outside functions and take turns with
//! [`HalOp::TestTurn`](crate::HalOp::TestTurn). No function is in both, as each
//! function has one place for its locals.

use std::collections::HashMap;

use crate::debug::Kind;
use crate::{FuncId, SourceLine};

/// The tests of a program.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tests {
    /// In source order.
    pub tests: Vec<Test>,
    /// What they expect, as [`HalOp::TestFail`](crate::HalOp::TestFail) counts them.
    pub checks: Vec<Check>,
    /// The texts of the program by their value, to show them.
    pub texts: HashMap<i32, String>,
}

/// A test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Test {
    /// What it says that holds.
    pub name: String,
    /// The line with its name.
    pub at: SourceLine,
    /// Its function, which takes and gives nothing.
    pub func: FuncId,
}

/// An `expect`, or a part of one that is joined with `&&`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// Where it is.
    pub at: SourceLine,
    /// What must hold, as it is written.
    pub text: String,
    /// The two sides of a comparison; none for anything else.
    pub sides: Vec<Side>,
}

/// One side of a comparison.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Side {
    /// As it is written.
    pub text: String,
    /// The type of its value.
    pub kind: Kind,
    /// How many numbers that is: three for a `vec`.
    pub parts: usize,
}
