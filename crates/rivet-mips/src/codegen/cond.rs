//! Comparisons and conditions.

use rivet_mir::{CmpOp, Expr, LogicOp, UnOp};

use super::{Gen, Need};
use crate::{Branch, Immediate, Inst, Reg, ThreeReg};

/// `a op b` as something the processor can tell, and whether that is the opposite.
#[derive(Clone, Copy)]
enum Test<'e> {
    Equal(&'e Expr, &'e Expr),
    /// Every type fits in 32 bits with a sign, so there is only one kind of less.
    Less(&'e Expr, &'e Expr),
    /// Less than a constant.
    LessThan(&'e Expr, i32),
}

fn test<'e>(op: CmpOp, a: &'e Expr, b: &'e Expr) -> (Test<'e>, bool) {
    let small = |expr: &Expr, add: i32| match expr {
        Expr::Const(value, _) => {
            let value = value.checked_add(add)?;
            i16::try_from(value).is_ok().then_some(value)
        }
        _ => None,
    };
    let less = |a: &'e Expr, b: &'e Expr| match (small(a, 1), small(b, 0)) {
        (_, Some(limit)) => (Test::LessThan(a, limit), false),
        // `4 < b` is `not b < 5`.
        (Some(limit), None) => (Test::LessThan(b, limit), true),
        _ => (Test::Less(a, b), false),
    };
    let opposite = |(test, is_opposite): (Test<'e>, bool)| (test, !is_opposite);
    match op {
        CmpOp::Eq => (Test::Equal(a, b), false),
        CmpOp::Ne => (Test::Equal(a, b), true),
        CmpOp::Lt => less(a, b),
        CmpOp::Ge => opposite(less(a, b)),
        CmpOp::Gt => less(b, a),
        CmpOp::Le => opposite(less(b, a)),
    }
}

impl Gen<'_> {
    fn exact_pair(&mut self, a: &Expr, b: &Expr) -> (Reg, Reg) {
        let (x, y) = self.pair((a, Need::Exact), (b, Need::Exact));
        self.release(x);
        self.release(y);
        (x, y)
    }

    fn exact(&mut self, a: &Expr) -> Reg {
        let x = self.value(a, Need::Exact);
        self.release(x);
        x
    }

    /// 1 or 0 for a comparison.
    pub(super) fn comparison(&mut self, op: CmpOp, a: &Expr, b: &Expr, to: Option<Reg>) -> Reg {
        let (test, is_opposite) = test(op, a, b);
        let flip = |to| Inst::Immediate(Immediate::Xori, to, to, 1.into());
        match test {
            Test::Equal(a, b) => {
                let (x, y) = self.exact_pair(a, b);
                let to = self.target(to);
                let mut difference = x;
                if y != Reg::ZERO {
                    self.emit(Inst::ThreeReg(ThreeReg::Xor, to, x, y));
                    difference = to;
                }
                self.emit(if is_opposite {
                    Inst::ThreeReg(ThreeReg::Sltu, to, Reg::ZERO, difference)
                } else {
                    Inst::Immediate(Immediate::Sltiu, to, difference, 1.into())
                });
                to
            }
            Test::Less(a, b) => {
                let (x, y) = self.exact_pair(a, b);
                let to = self.target(to);
                self.emit(Inst::ThreeReg(ThreeReg::Slt, to, x, y));
                if is_opposite {
                    self.emit(flip(to));
                }
                to
            }
            Test::LessThan(a, limit) => {
                let x = self.exact(a);
                let to = self.target(to);
                self.emit(Inst::Immediate(Immediate::Slti, to, x, limit.into()));
                if is_opposite {
                    self.emit(flip(to));
                }
                to
            }
        }
    }

    /// 1 or 0 for `and` and `or`, whose second operand may not be looked at.
    pub(super) fn truth(&mut self, expr: &Expr, to: Option<Reg>) -> Reg {
        let (no, end) = (self.label(), self.label());
        self.branch(expr, &no, false);
        let to = self.target(to);
        self.constant(1, Some(to));
        self.emit(Inst::Jump(end.clone()));
        self.place(no);
        self.constant(0, Some(to));
        self.place(end);
        to
    }

    /// Goes to `to` if `expr` is true, or, with `when` false, if it is not.
    pub(super) fn branch(&mut self, expr: &Expr, to: &str, when: bool) {
        match expr {
            Expr::Const(value, _) => {
                if (*value != 0) == when {
                    self.emit(Inst::Jump(to.into()));
                }
            }
            Expr::Compare(op, _, a, b) => self.branch_on(*op, a, b, to, when),
            Expr::Unary(UnOp::IsZero, a) => self.branch(a, to, !when),
            Expr::Logic(op, a, b) => {
                // `a and b` is false, and `a or b` true, as soon as one is.
                if (*op == LogicOp::Or) == when {
                    self.branch(a, to, when);
                    self.branch(b, to, when);
                } else {
                    let skip = self.label();
                    self.branch(a, &skip, !when);
                    self.branch(b, to, when);
                    self.place(skip);
                }
            }
            _ => {
                let x = self.exact(expr);
                let op = if when { Branch::Ne } else { Branch::Eq };
                self.emit(Inst::Branch(op, x, Reg::ZERO, to.into()));
            }
        }
    }

    fn branch_on(&mut self, op: CmpOp, a: &Expr, b: &Expr, to: &str, when: bool) {
        let (test, is_opposite) = test(op, a, b);
        let when = when != is_opposite;
        let (yes, no, x, y) = match test {
            Test::Equal(a, b) => {
                let (x, y) = self.exact_pair(a, b);
                (Branch::Eq, Branch::Ne, x, y)
            }
            Test::Less(a, b) => {
                let (x, y) = self.exact_pair(a, b);
                self.emit(Inst::ThreeReg(ThreeReg::Slt, Reg::AT, x, y));
                (Branch::Ne, Branch::Eq, Reg::AT, Reg::ZERO)
            }
            Test::LessThan(a, 0) => (Branch::Ltz, Branch::Gez, self.exact(a), Reg::ZERO),
            Test::LessThan(a, 1) => (Branch::Lez, Branch::Gtz, self.exact(a), Reg::ZERO),
            Test::LessThan(a, limit) => {
                let x = self.exact(a);
                self.emit(Inst::Immediate(Immediate::Slti, Reg::AT, x, limit.into()));
                (Branch::Ne, Branch::Eq, Reg::AT, Reg::ZERO)
            }
        };
        self.emit(Inst::Branch(if when { yes } else { no }, x, y, to.into()));
    }
}
