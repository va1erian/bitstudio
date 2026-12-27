//! Arithmetic.

use rivet_mir::{BinOp, Expr, Ty};

use super::{Gen, Need};
use crate::{Immediate, Inst, Reg, Shift, ThreeReg};

/// What an operation with a constant comes down to.
enum Short {
    /// The result is 0.
    Zero,
    /// One instruction with a number.
    Immediate(Immediate, i32),
    /// A shift by a number.
    Shift(Shift, u8),
    /// A division by a power of two, of a value that may be negative.
    Power(u8),
}

/// The exponent of a power of two.
fn power(value: i32) -> Option<u8> {
    let is_one = value > 0 && value & (value - 1) == 0;
    is_one.then(|| value.trailing_zeros() as u8)
}

/// A shorter way to compute `a op value` with `ty`.
fn shorten(op: BinOp, ty: Ty, value: i32) -> Option<Short> {
    // Only the low bits of a sum count, so 65535 is as good as -1.
    let add = |value: i32| {
        let value = if ty.bytes() == 2 {
            Ty::I16.wrap(value.into())
        } else {
            value
        };
        let fits = i16::try_from(value).is_ok();
        fits.then_some(Short::Immediate(Immediate::Addiu, value))
    };
    let bits = |op| {
        (0..0x1_0000)
            .contains(&value)
            .then_some(Short::Immediate(op, value))
    };
    let left = |by| Short::Shift(Shift::Sll, by);
    let divide = |by| match by {
        0 => left(0),
        by if ty.signed() => Short::Power(by),
        by => Short::Shift(Shift::Srl, by),
    };
    match op {
        BinOp::Add => add(value),
        BinOp::Sub => add(value.wrapping_neg()),
        BinOp::And => bits(Immediate::Andi),
        BinOp::Or => bits(Immediate::Ori),
        BinOp::Xor => bits(Immediate::Xori),
        BinOp::Shl => Some(left(value as u8 & 31)),
        BinOp::Shr if ty.signed() => Some(Short::Shift(Shift::Sra, value as u8 & 31)),
        BinOp::Shr => Some(Short::Shift(Shift::Srl, value as u8 & 31)),
        _ if value == 0 => Some(Short::Zero),
        BinOp::Mul => power(value).map(left),
        BinOp::Div => power(value).map(divide),
        BinOp::Rem if ty.signed() => None,
        BinOp::Rem => power(value).map(|_| Short::Immediate(Immediate::Andi, value - 1)),
        BinOp::FixMul => power(value).map(|by| match by {
            0..16 => Short::Shift(Shift::Sra, 16 - by),
            _ => left(by - 16),
        }),
        BinOp::FixDiv => power(value).map(|by| match by {
            0..16 => left(16 - by),
            _ => divide(by - 16),
        }),
    }
}

const fn commutes(op: BinOp) -> bool {
    use BinOp::{Add, And, FixMul, Mul, Or, Xor};
    matches!(op, Add | Mul | And | Or | Xor | FixMul)
}

impl Gen<'_> {
    pub(super) fn binary(
        &mut self,
        op: BinOp,
        ty: Ty,
        [a, b]: [&Expr; 2],
        need: Need,
        to: Option<Reg>,
    ) -> Reg {
        let (a, b) = match a {
            Expr::Const(..) if commutes(op) => (b, a),
            _ => (a, b),
        };
        if let Expr::Const(value, _) = b
            && let Some(short) = shorten(op, ty, *value)
        {
            return self.short(short, ty, a, need, to);
        }
        let plain = match op {
            BinOp::Add => ThreeReg::Addu,
            BinOp::Sub => ThreeReg::Subu,
            BinOp::And => ThreeReg::And,
            BinOp::Or => ThreeReg::Or,
            BinOp::Xor => ThreeReg::Xor,
            BinOp::Shl => ThreeReg::Sllv,
            BinOp::Shr if ty.signed() => ThreeReg::Srav,
            BinOp::Shr => ThreeReg::Srlv,
            _ => return self.muldiv(op, ty, a, b, need, to),
        };
        let may_leave = matches!(op, BinOp::Add | BinOp::Sub | BinOp::Shl);
        let need_of_a = match op {
            BinOp::Shr => Need::Exact,
            _ if may_leave => Need::Low,
            _ => need,
        };
        // Of a count, the processor only looks at the lowest bits.
        let is_shift = matches!(op, BinOp::Shl | BinOp::Shr);
        let need_of_b = if is_shift { Need::Low } else { need_of_a };
        let (x, y) = self.pair((a, need_of_a), (b, need_of_b));
        self.release(x);
        self.release(y);
        let to = self.target(to);
        self.emit(Inst::ThreeReg(plain, to, x, y));
        if may_leave {
            self.wrapped(ty, to, need);
        }
        to
    }

    fn short(&mut self, short: Short, ty: Ty, a: &Expr, need: Need, to: Option<Reg>) -> Reg {
        let need_of_a = match short {
            Short::Zero => return self.constant(0, to),
            Short::Shift(Shift::Sll, 0) => return self.compute(a, need, to),
            Short::Immediate(Immediate::Ori | Immediate::Xori, _) => need,
            Short::Immediate(..) | Short::Shift(Shift::Sll, _) => Need::Low,
            Short::Shift(..) | Short::Power(_) => Need::Exact,
        };
        let from = self.value(a, need_of_a);
        self.release(from);
        let to = self.target(to);
        match short {
            Short::Zero => {}
            Short::Immediate(op, value) => {
                self.emit(Inst::Immediate(op, to, from, value.into()));
                if op == Immediate::Addiu {
                    self.wrapped(ty, to, need);
                }
            }
            Short::Shift(op, by) => {
                self.emit(Inst::Shift(op, to, from, by));
                if op == Shift::Sll {
                    self.wrapped(ty, to, need);
                }
            }
            Short::Power(by) => self.divide_by_power(from, by, to),
        }
        to
    }

    /// Divides by `1 << by`, towards zero: a shift alone rounds down.
    fn divide_by_power(&mut self, from: Reg, by: u8, to: Reg) {
        let at = Reg::AT;
        self.emit(Inst::Shift(Shift::Sra, at, from, 31));
        self.emit(Inst::Shift(Shift::Srl, at, at, 32 - by));
        self.emit(Inst::ThreeReg(ThreeReg::Addu, at, at, from));
        self.emit(Inst::Shift(Shift::Sra, to, at, by));
    }
}
