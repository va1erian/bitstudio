//! What the multiplier does: products, quotients and fixed-point numbers.

use rivet_mir::{BinOp, Expr, Ty};

use super::{Gen, Need};
use crate::{Inst, MulDiv, Reg, Shift, ThreeReg};

/// How large a value can be, in bits, as far as its text tells.
fn width(ty: Ty, expr: &Expr) -> u32 {
    match expr {
        Expr::Const(value, _) => 32 - value.unsigned_abs().leading_zeros(),
        Expr::Cast(..) if ty == Ty::I32 => 16,
        _ => 8 * ty.bytes(),
    }
}

impl Gen<'_> {
    pub(super) fn muldiv(
        &mut self,
        op: BinOp,
        ty: Ty,
        a: &Expr,
        b: &Expr,
        need: Need,
        to: Option<Reg>,
    ) -> Reg {
        let product = matches!(op, BinOp::Mul | BinOp::FixMul);
        // The time of a product depends on its first factor (psx-spx,
        // `cpuspecifications.md`, "Multiply/Divide").
        let (a, b) = if product && width(ty, b) < width(ty, a) {
            (b, a)
        } else {
            (a, b)
        };
        let need_of_both = if op == BinOp::Mul {
            Need::Low
        } else {
            Need::Exact
        };
        let (x, y) = self.pair((a, need_of_both), (b, need_of_both));
        self.release(x);
        self.release(y);
        let to = self.target(to);
        match op {
            BinOp::Mul => {
                self.emit(Inst::MulDiv(MulDiv::Mult, x, y));
                self.emit(Inst::Mflo(to));
                self.wrapped(ty, to, need);
            }
            BinOp::FixMul => self.fix_mul(x, y, to),
            BinOp::FixDiv => self.fix_div(x, y, to),
            _ => {
                self.emit(Inst::MulDiv(MulDiv::Div, x, y));
                let fetch = if op == BinOp::Rem {
                    Inst::Mfhi
                } else {
                    Inst::Mflo
                };
                // Dividing by zero leaves something else than the 0 it should.
                if matches!(b, Expr::Const(..)) {
                    self.emit(fetch(to));
                } else {
                    self.emit(fetch(Reg::V1));
                    self.emit(Inst::ThreeReg(ThreeReg::Sltu, Reg::AT, Reg::ZERO, y));
                    self.emit(Inst::ThreeReg(ThreeReg::Subu, Reg::AT, Reg::ZERO, Reg::AT));
                    self.emit(Inst::ThreeReg(ThreeReg::And, to, Reg::V1, Reg::AT));
                }
                // The one quotient out of range is -32768 / -1.
                if op == BinOp::Div && ty.signed() {
                    self.wrapped(ty, to, need);
                }
            }
        }
        to
    }

    /// The middle 32 bits of the product.
    fn fix_mul(&mut self, x: Reg, y: Reg, to: Reg) {
        self.emit(Inst::MulDiv(MulDiv::Mult, x, y));
        self.emit(Inst::Mfhi(Reg::AT));
        self.emit(Inst::Mflo(Reg::V1));
        self.emit(Inst::Shift(Shift::Sll, Reg::AT, Reg::AT, 16));
        self.emit(Inst::Shift(Shift::Srl, Reg::V1, Reg::V1, 16));
        self.emit(Inst::ThreeReg(ThreeReg::Or, to, Reg::AT, Reg::V1));
    }

    fn fix_div(&mut self, x: Reg, y: Reg, to: Reg) {
        let [dividend, divisor] = Reg::DIVISION;
        self.emit(Inst::copy(dividend, x));
        self.emit(Inst::copy(divisor, y));
        self.call_label("__fix_div".into());
        self.emit(Inst::copy(to, dividend));
    }
}
