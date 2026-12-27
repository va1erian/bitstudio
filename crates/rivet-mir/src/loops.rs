//! Loops in two halves.

use crate::{BinOp, CmpOp, Expr, LocalId, Stmt};

/// Whether a loop with this body is the outer half of one that goes on in steps: all it
/// does is to test whether a step is wanted, and then to go through that in an inner loop,
/// from where the step begins. That is how a query goes through groups of slots: from
/// `group << n`, and `1 << n` of them.
///
/// Backends guess from the depth of loops what a program uses most. These two are not
/// deeper than one that goes through everything. An `if` with a loop in a loop, as for
/// each pair of things, is.
pub fn is_outer_half(body: &[Stmt]) -> bool {
    let mut body = body.iter().filter(|s| !matches!(s, Stmt::Line(_)));
    let (Some(Stmt::If(_, then, other)), None) = (body.next(), body.next()) else {
        return false;
    };
    let [
        Stmt::SetLocal(end, past),
        Stmt::SetLocal(slot, first),
        Stmt::Loop { cond, .. },
    ] = &then[..]
    else {
        return false;
    };
    other.is_empty()
        && steps(first).is_some_and(|count| goes_past(past, first, count))
        && cond
            .as_ref()
            .is_some_and(|cond| is_below(cond, *slot, *end))
}

/// The length of the steps, if this is where one begins.
fn steps(first: &Expr) -> Option<i32> {
    match first {
        Expr::Binary(BinOp::Shl, _, at, shift) => match (&**at, &**shift) {
            (Expr::Local(_), Expr::Const(shift, _)) => 1_i32.checked_shl(*shift as u32),
            _ => None,
        },
        _ => None,
    }
}

/// Whether `past` is `first + count`.
fn goes_past(past: &Expr, first: &Expr, count: i32) -> bool {
    matches!(past, Expr::Binary(BinOp::Add, _, from, by)
        if **from == *first && matches!(**by, Expr::Const(by, _) if by == count))
}

/// Whether `cond` is `slot < end`.
fn is_below(cond: &Expr, slot: LocalId, end: LocalId) -> bool {
    matches!(cond, Expr::Compare(CmpOp::Lt, _, a, b)
        if **a == Expr::Local(slot) && **b == Expr::Local(end))
}
