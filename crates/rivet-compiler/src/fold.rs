//! Builds MIR expressions, computing what is already known.

use rivet_mir::{BinOp, CmpOp, Expr, LocalId, LogicOp, Target, Ty, UnOp, interp};

use crate::types::ONE;

/// The value of a constant expression.
pub fn constant(expr: &Expr) -> Option<i32> {
    match expr {
        Expr::Const(value, _) => Some(*value),
        _ => None,
    }
}

/// A `U16` constant.
pub fn u16(value: u16) -> Expr {
    Expr::Const(i32::from(value), Ty::U16)
}

/// A truth value.
pub fn bool(value: bool) -> Expr {
    Expr::Const(i32::from(value), Ty::U8)
}

/// `op a`, where `a` has the type `ty`.
pub fn unary(op: UnOp, ty: Ty, a: Expr) -> Expr {
    match (op, &a) {
        (UnOp::IsZero, Expr::Const(value, _)) => bool(*value == 0),
        (_, Expr::Const(value, _)) => Expr::Const(interp::unary(op, ty, *value), ty),
        (UnOp::IsZero, Expr::Compare(..)) => negate(a),
        _ => Expr::Unary(op, Box::new(a)),
    }
}

fn negate(compare: Expr) -> Expr {
    let Expr::Compare(op, ty, a, b) = compare else {
        return compare;
    };
    let opposite = match op {
        CmpOp::Eq => CmpOp::Ne,
        CmpOp::Ne => CmpOp::Eq,
        CmpOp::Lt => CmpOp::Ge,
        CmpOp::Ge => CmpOp::Lt,
        CmpOp::Gt => CmpOp::Le,
        CmpOp::Le => CmpOp::Gt,
    };
    Expr::Compare(opposite, ty, a, b)
}

/// `a op b` on operands of type `ty`.
pub fn binary(op: BinOp, ty: Ty, a: Expr, b: Expr) -> Expr {
    if let (Some(x), Some(y)) = (constant(&a), constant(&b)) {
        return Expr::Const(interp::binary(op, ty, x, y), ty);
    }
    let commutes = matches!(
        op,
        BinOp::Add | BinOp::Mul | BinOp::And | BinOp::Or | BinOp::Xor | BinOp::FixMul
    );
    // Constants go right, where the machines have immediate operands.
    let (a, b) = if commutes && constant(&a).is_some() {
        (b, a)
    } else {
        (a, b)
    };
    match constant(&b) {
        Some(value) => with_constant(op, ty, a, value),
        None => Expr::Binary(op, ty, Box::new(a), Box::new(b)),
    }
}

/// `a op value`, as something cheaper when there is one with the same result.
fn with_constant(op: BinOp, ty: Ty, a: Expr, value: i32) -> Expr {
    let power = (value > 0 && value & (value - 1) == 0).then(|| value.trailing_zeros() as u16);
    let build = |op, a, b| Expr::Binary(op, ty, Box::new(a), Box::new(b));
    let again = Expr::Const(value, ty);
    match (op, power) {
        (BinOp::Add | BinOp::Sub | BinOp::Or | BinOp::Xor, _) if value == 0 => a,
        (BinOp::Shl | BinOp::Shr, _) if value == 0 => a,
        (BinOp::Shl | BinOp::Shr, _) => build(op, a, Expr::Const(value, Ty::U16)),
        (BinOp::And | BinOp::Mul | BinOp::FixMul, _) if value == 0 => Expr::Const(0, ty),
        (BinOp::Mul, Some(0)) | (BinOp::Div, Some(0)) => a,
        (BinOp::Mul, Some(shift)) => build(BinOp::Shl, a, u16(shift)),
        (BinOp::Div, Some(shift)) if !ty.signed() => build(BinOp::Shr, a, u16(shift)),
        (BinOp::Rem, Some(_)) if !ty.signed() => build(BinOp::And, a, Expr::Const(value - 1, ty)),
        // (a * 2^n) >> 16 is a shift by the difference, exactly.
        (BinOp::FixMul, Some(16)) => a,
        (BinOp::FixMul, Some(shift)) if shift > 16 => build(BinOp::Shl, a, u16(shift - 16)),
        (BinOp::FixMul, Some(shift)) => build(BinOp::Shr, a, u16(16 - shift)),
        (BinOp::FixMul, None) if value % ONE == 0 => {
            build(BinOp::Mul, a, Expr::Const(value / ONE, ty))
        }
        (BinOp::FixDiv, _) if value != 0 && value % ONE == 0 => {
            binary(BinOp::Div, ty, a, Expr::Const(value / ONE, ty))
        }
        _ => build(op, a, again),
    }
}

/// `a op b` compared as `ty`.
pub fn compare(op: CmpOp, ty: Ty, a: Expr, b: Expr) -> Expr {
    match (constant(&a), constant(&b)) {
        (Some(x), Some(y)) => bool(interp::compare(op, x, y)),
        _ => Expr::Compare(op, ty, Box::new(a), Box::new(b)),
    }
}

/// `a && b` or `a || b`.
pub fn logic(op: LogicOp, a: Expr, b: Expr) -> Expr {
    let neutral = i32::from(op == LogicOp::And);
    match (constant(&a), constant(&b)) {
        (Some(x), _) if x == neutral => b,
        (_, Some(y)) if y == neutral => a,
        (Some(x), _) => bool(x != 0),
        _ => Expr::Logic(op, Box::new(a), Box::new(b)),
    }
}

/// The value of `a op b` if `b` alone decides it and `a` need not be worked
/// out. Expressions are pure, but the PC reports an index out of range, so
/// there `a` stays if it reads an array.
pub fn decided(op: LogicOp, a: &Expr, b: &Expr, target: Target) -> Option<bool> {
    let decides = i32::from(op == LogicOp::Or);
    let checked =
        !target.is_console() && any(a, &mut |e| matches!(e, Expr::Elem(..) | Expr::Table(..)));
    (constant(b) == Some(decides) && !checked).then_some(decides == 1)
}

/// Converts `a` from `from` to `to`.
pub fn cast(from: Ty, to: Ty, a: Expr) -> Expr {
    match constant(&a) {
        Some(value) => Expr::Const(to.wrap(i64::from(value)), to),
        None if from == to => a,
        None => Expr::Cast(to, Box::new(a)),
    }
}

/// Whether `test` holds for `expr` or a part of it.
pub fn any(expr: &Expr, test: &mut impl FnMut(&Expr) -> bool) -> bool {
    test(expr)
        || match expr {
            Expr::Const(..) | Expr::Local(_) | Expr::Global(_) => false,
            Expr::Elem(_, a) | Expr::Table(_, a) | Expr::Unary(_, a) | Expr::Cast(_, a) => {
                any(a, test)
            }
            Expr::Binary(_, _, a, b) | Expr::Compare(_, _, a, b) | Expr::Logic(_, a, b) => {
                any(a, test) || any(b, test)
            }
        }
}

/// Nodes and levels of the largest expression that is put together from several.
const MOST_NODES: usize = 40;
const MOST_LEVELS: usize = 8;

/// Whether an expression put together from several is small enough for a backend,
/// which has only so much room for what it has to keep while it computes the rest.
pub fn fits(expr: &Expr) -> bool {
    nodes(expr) <= MOST_NODES && levels(expr) <= MOST_LEVELS
}

/// The number of nodes of `expr`.
pub fn nodes(expr: &Expr) -> usize {
    let mut nodes = 0;
    any(expr, &mut |_| {
        nodes += 1;
        false
    });
    nodes
}

/// How many operands may wait for others at a time: what has a single one keeps nothing.
fn levels(expr: &Expr) -> usize {
    match expr {
        Expr::Const(..) | Expr::Local(_) | Expr::Global(_) => 0,
        Expr::Elem(_, a) | Expr::Table(_, a) | Expr::Unary(_, a) | Expr::Cast(_, a) => levels(a),
        Expr::Binary(_, _, a, b) | Expr::Compare(_, _, a, b) | Expr::Logic(_, a, b) => {
            1 + levels(a).max(levels(b))
        }
    }
}

/// About how much code `expr` takes, where a simple node is 1. What has 32 bits
/// takes many instructions on a machine of 16.
pub fn weight(expr: &Expr) -> usize {
    let mut weight = 0;
    any(expr, &mut |e| {
        weight += match e {
            Expr::Binary(_, Ty::I32, ..) => 4,
            _ => 1,
        };
        false
    });
    weight
}

/// Adds how often `expr` reads each local.
pub fn count_reads(expr: &Expr, reads: &mut [usize]) {
    any(expr, &mut |e| {
        if let Expr::Local(id) = e {
            reads[id.index()] += 1;
        }
        false
    });
}

/// `expr` with `value` of each local in its place, and what is known then computed.
pub fn with_locals(expr: &Expr, value: &impl Fn(LocalId) -> Expr) -> Expr {
    let again = |a: &Expr| with_locals(a, value);
    match expr {
        Expr::Local(id) => value(*id),
        Expr::Const(..) | Expr::Global(_) => expr.clone(),
        Expr::Elem(id, a) => Expr::Elem(*id, Box::new(again(a))),
        Expr::Table(id, a) => Expr::Table(*id, Box::new(again(a))),
        Expr::Unary(op, a) => match again(a) {
            Expr::Const(value, ty) => unary(*op, ty, Expr::Const(value, ty)),
            a => Expr::Unary(*op, Box::new(a)),
        },
        Expr::Cast(to, a) => match again(a) {
            Expr::Const(value, from) => cast(from, *to, Expr::Const(value, from)),
            a => Expr::Cast(*to, Box::new(a)),
        },
        Expr::Binary(op, ty, a, b) => binary(*op, *ty, again(a), again(b)),
        Expr::Compare(op, ty, a, b) => compare(*op, *ty, again(a), again(b)),
        Expr::Logic(op, a, b) => logic(*op, again(a), again(b)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every shortcut must agree with the operation it replaces.
    #[test]
    fn shortcuts_do_not_change_results() {
        let samples = [
            i32::MIN,
            -65537,
            -65536,
            -3,
            -1,
            0,
            1,
            2,
            7,
            65535,
            65536,
            i32::MAX,
        ];
        let factors = [
            0,
            1,
            2,
            64,
            3,
            0x8000,
            0x4000,
            0x1_0000,
            0x3_0000,
            0x40_0000,
            1 << 30,
            -2,
        ];
        let ops = [
            BinOp::Add,
            BinOp::Sub,
            BinOp::Mul,
            BinOp::Div,
            BinOp::Rem,
            BinOp::And,
            BinOp::Or,
            BinOp::Xor,
            BinOp::FixMul,
            BinOp::FixDiv,
        ];
        for ty in [Ty::U8, Ty::U16, Ty::I16, Ty::I32] {
            for op in ops {
                if ty != Ty::I32 && matches!(op, BinOp::FixMul | BinOp::FixDiv) {
                    continue;
                }
                for a in samples.map(|v| ty.wrap(i64::from(v))) {
                    for b in factors.map(|v| ty.wrap(i64::from(v))) {
                        let quick = with_constant(op, ty, Expr::Local(LocalId(0)), b);
                        assert_eq!(
                            run(&quick, a),
                            interp::binary(op, ty, a, b),
                            "{op:?} {a} {b}"
                        );
                    }
                }
            }
        }
    }

    fn run(expr: &Expr, local: i32) -> i32 {
        match expr {
            Expr::Const(value, _) => *value,
            Expr::Local(_) => local,
            Expr::Binary(op, ty, a, b) => interp::binary(*op, *ty, run(a, local), run(b, local)),
            other => panic!("{other:?}"),
        }
    }
}
