//! 32-bit expressions, computed into a pair of words.

use rivet_mir::{BinOp, Expr, Ty, UnOp};

use super::{Gen, Operand, Pair};
use crate::alloc::{MATH_A, MATH_B, MATH_R};

/// The ALU operations that work a word at a time.
pub(super) fn wordwise(op: BinOp) -> bool {
    matches!(
        op,
        BinOp::Add | BinOp::Sub | BinOp::And | BinOp::Or | BinOp::Xor
    )
}

impl Gen<'_> {
    /// The words of an `I32` expression, computed into temporaries if needed.
    pub(super) fn value32(&mut self, expr: &Expr) -> Pair {
        if self.is_leaf(expr) {
            return self.leaf(expr);
        }
        let out = self.temp_pair();
        self.value32_into(expr, &out);
        out
    }

    /// Whether `expr` may be computed straight into a variable it reads.
    pub(super) fn safe_in_place(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Binary(op, _, a, b) => wordwise(*op) && self.is_leaf(a) && self.is_leaf(b),
            Expr::Unary(_, a) => self.is_leaf(a),
            Expr::Cast(_, a) => self.type_of(a) != Ty::I32,
            _ => self.is_leaf(expr),
        }
    }

    /// Computes `expr` into `out`. Unless [`Gen::safe_in_place`] holds, `out`
    /// must not be indexed and must not be read by `expr`.
    pub(super) fn value32_into(&mut self, expr: &Expr, out: &Pair) {
        let mark = self.mark();
        match expr {
            _ if self.is_leaf(expr) => {
                let from = self.leaf(expr);
                self.copy_pair(&from, out);
            }
            Expr::Cast(_, a) if self.type_of(a) == Ty::I32 => self.value32_into(a, out),
            Expr::Cast(_, a) => self.widen(a, out),
            Expr::Unary(op, a) => {
                let from = self.value32(a);
                let from = self.separate_pair(from, &out[0]);
                if *op == UnOp::Neg {
                    self.out.op("sec");
                }
                for (from, to) in from.iter().zip(out) {
                    self.reach(from);
                    if *op == UnOp::Neg {
                        self.out.with("lda", &Operand::Imm(0));
                        self.out.with("sbc", from);
                    } else {
                        self.out.with("lda", from);
                        self.out.with("eor", &Operand::Imm(0xFFFF));
                    }
                    self.reach_keeping_a(to);
                    self.out.with("sta", to);
                }
            }
            Expr::Binary(op, _, a, b) if wordwise(*op) => self.wordwise32(*op, a, b, out),
            Expr::Binary(op @ (BinOp::Shl | BinOp::Shr), _, a, b) => {
                self.shift32(*op, a, b, out);
            }
            Expr::Binary(op, _, a, b) => self.math32(*op, a, b, out),
            _ => unreachable!("no other expression is I32"),
        }
        self.release(mark);
    }

    /// Sign- or zero-extends a 16-bit expression.
    fn widen(&mut self, a: &Expr, out: &Pair) {
        let signed = self.type_of(a).signed();
        self.value16_into_a(a);
        self.reach_keeping_a(&out[0]);
        self.out.with("sta", &out[0]);
        if signed {
            // Carry = sign; 0 + $FFFF + C inverted gives the extension.
            self.out.op("asl");
            self.out.with("lda", &Operand::Imm(0));
            self.out.with("adc", &Operand::Imm(0xFFFF));
            self.out.with("eor", &Operand::Imm(0xFFFF));
            self.reach_keeping_a(&out[1]);
            self.out.with("sta", &out[1]);
        } else {
            self.reach(&out[1]);
            self.out.with("stz", &out[1]);
        }
    }

    fn wordwise32(&mut self, op: BinOp, a: &Expr, b: &Expr, out: &Pair) {
        let right = self.value32(b);
        let left = self.value32(a);
        let right = self.separate_pair(right, &out[0]);
        let left = self.separate_pair(left, &out[0]);
        let right = self.separate_pair(right, &left[0]);
        for i in 0..2 {
            self.reach(&left[i]);
            self.reach(&right[i]);
            self.out.with("lda", &left[i]);
            let mnemonic = match op {
                BinOp::Add => {
                    if i == 0 {
                        self.out.op("clc");
                    }
                    "adc"
                }
                BinOp::Sub => {
                    if i == 0 {
                        self.out.op("sec");
                    }
                    "sbc"
                }
                BinOp::And => "and",
                BinOp::Or => "ora",
                _ => "eor",
            };
            self.out.with(mnemonic, &right[i]);
            self.reach_keeping_a(&out[i]);
            self.out.with("sta", &out[i]);
        }
    }

    fn shift32(&mut self, op: BinOp, a: &Expr, b: &Expr, out: &Pair) {
        if let Expr::Const(count, _) = b {
            let mut count = (*count).clamp(0, 31);
            self.value32_into(a, out);
            let [low, high] = out.clone();
            if count >= 16 {
                count -= 16;
                if op == BinOp::Shl {
                    self.out.with("lda", &low);
                    self.out.with("sta", &high);
                    self.out.with("stz", &low);
                    for _ in 0..count {
                        self.out.with("asl", &high);
                    }
                    return;
                }
                self.out.with("lda", &high);
                self.out.with("sta", &low);
                self.out.op("asl");
                self.out.with("lda", &Operand::Imm(0));
                self.out.with("adc", &Operand::Imm(0xFFFF));
                self.out.with("eor", &Operand::Imm(0xFFFF));
                self.out.with("sta", &high);
            }
            for _ in 0..count {
                self.shift32_once(op, out);
            }
            return;
        }
        let count = self.value16(b);
        let at = Operand::Mem(self.temp(2));
        self.load(&count);
        self.out.with("sta", &at);
        self.value32_into(a, out);
        let (top, done) = (self.out.label(), self.out.label());
        self.out.with("ldx", &at);
        self.out.jump("beq", &done);
        self.out.place(&top);
        self.shift32_once(op, out);
        self.out.op("dex");
        self.out.jump("bne", &top);
        self.out.place(&done);
    }

    fn shift32_once(&mut self, op: BinOp, [low, high]: &Pair) {
        if op == BinOp::Shl {
            self.out.with("asl", low);
            self.out.with("rol", high);
        } else {
            self.out.with("lda", high);
            self.out.op("asl");
            self.out.with("ror", high);
            self.out.with("ror", low);
        }
    }

    /// Multiplication and division, by shifts for powers of two or through
    /// the runtime's routines.
    fn math32(&mut self, op: BinOp, a: &Expr, b: &Expr, out: &Pair) {
        let (a, b) = if matches!(op, BinOp::Mul | BinOp::FixMul) && matches!(a, Expr::Const(..)) {
            (b, a)
        } else {
            (a, b)
        };
        if let Expr::Const(value, _) = b
            && *value > 0
            && value.count_ones() == 1
        {
            let power = value.trailing_zeros() as i32;
            let shift = match op {
                BinOp::Mul => Some((BinOp::Shl, power)),
                BinOp::FixMul if power > 16 => Some((BinOp::Shl, power - 16)),
                BinOp::FixMul => Some((BinOp::Shr, 16 - power)),
                _ => None,
            };
            if let Some((shift, count)) = shift {
                self.shift32(shift, a, &Expr::Const(count, Ty::U16), out);
                return;
            }
        }
        let right = self.value32(b);
        let left = self.value32(a);
        let slot = |at: u16| [Operand::Mem(at), Operand::Mem(at + 2)];
        self.copy_pair(&left, &slot(MATH_A));
        self.copy_pair(&right, &slot(MATH_B));
        self.out.call(match op {
            BinOp::Mul => "rt_mul32",
            BinOp::Div => "rt_div32",
            BinOp::Rem => "rt_rem32",
            BinOp::FixMul => "rt_fixmul",
            _ => "rt_fixdiv",
        });
        self.copy_pair(&slot(MATH_R), out);
    }
}
