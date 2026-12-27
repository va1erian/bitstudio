//! Loops in two halves.

use crate::{Expr, Stmt};

/// Whether a loop with this body is the outer half of one that goes on in steps: all it
/// does is to test whether a step is wanted, and then to go through that in an inner loop,
/// from where the step begins. That is how a query goes through groups of slots.
///
/// Backends guess from the depth of loops what a program uses most. These two are not
/// deeper than one that goes through everything.
pub fn is_outer_half(body: &[Stmt]) -> bool {
    let mut body = body.iter().filter(|s| !matches!(s, Stmt::Line(_)));
    let (Some(Stmt::If(_, then, other)), None) = (body.next(), body.next()) else {
        return false;
    };
    let [before @ .., Stmt::SetLocal(_, from), Stmt::Loop { .. }] = &then[..] else {
        return false;
    };
    let only_sets = before.iter().all(|s| matches!(s, Stmt::SetLocal(..)));
    other.is_empty() && only_sets && !matches!(from, Expr::Const(..))
}
