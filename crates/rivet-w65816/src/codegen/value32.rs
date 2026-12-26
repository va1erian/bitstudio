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
                let from = if self.is_leaf(a) {
                    self.value32(a)
                } else {
                    self.value32_into(a, out);
                    out.clone()
                };
                let from = self.separate_pair(from, &out[0]);
                // Loading X changes the carry, so do it first.
                self.reach(&from[0]);
                self.reach(&out[0]);
                if *op == UnOp::Neg {
                    self.out.op("sec");
                }
                for (from, to) in from.iter().zip(out) {
                    if *op == UnOp::Neg {
                        self.out.with("lda", &Operand::Imm(0));
                        self.out.with("sbc", from);
                    } else {
                        self.out.with("lda", from);
                        self.out.with("eor", &Operand::Imm(0xFFFF));
                    }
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

    /// The words of two `I32` operands. A computed one, the deeper if both
    /// are, goes straight into `out` (which the caller overwrites anyway), so
    /// that a chain of operations needs no more temporaries than one.
    pub(super) fn pair32(&mut self, a: &Expr, b: &Expr, out: &Pair) -> (Pair, Pair) {
        if !self.is_leaf(a) && (self.is_leaf(b) || Self::height(a) >= Self::height(b)) {
            self.value32_into(a, out);
            (out.clone(), self.value32(b))
        } else if !self.is_leaf(b) {
            self.value32_into(b, out);
            (self.value32(a), out.clone())
        } else {
            let right = self.value32(b);
            (self.value32(a), right)
        }
    }

    fn wordwise32(&mut self, op: BinOp, a: &Expr, b: &Expr, out: &Pair) {
        let (left, right) = self.pair32(a, b, out);
        let right = self.separate_pair(right, &out[0]);
        let left = self.separate_pair(left, &out[0]);
        let right = self.separate_pair(right, &left[0]);
        // One index serves all three; load it before the carry is in use.
        for operand in [&left[0], &right[0], &out[0]] {
            self.reach(operand);
        }
        match op {
            BinOp::Add => self.out.op("clc"),
            BinOp::Sub => self.out.op("sec"),
            _ => {}
        }
        let mnemonic = match op {
            BinOp::Add => "adc",
            BinOp::Sub => "sbc",
            BinOp::And => "and",
            BinOp::Or => "ora",
            _ => "eor",
        };
        for i in 0..2 {
            self.out.with("lda", &left[i]);
            self.out.with(mnemonic, &right[i]);
            self.out.with("sta", &out[i]);
        }
    }

    fn shift32(&mut self, op: BinOp, a: &Expr, b: &Expr, out: &Pair) {
        if let Expr::Const(count, _) = b {
            let count = (*count).clamp(0, 31) as u16;
            self.value32_into(a, out);
            self.shift32_constant(op, count, out);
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
        self.out.place_top(&top);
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

    /// `out = out >> count` or `<< count`, moving whole words and bytes first.
    fn shift32_constant(&mut self, op: BinOp, mut count: u16, out: &Pair) {
        let [low, high] = out.clone();
        // A word read one byte up gives the middle of the value.
        let middle = match (&low, &high) {
            (Operand::Mem(l), Operand::Mem(h)) if *h == l + 2 => Some(Operand::Mem(l + 1)),
            _ => None,
        };
        if count >= 16 {
            count -= 16;
            if op == BinOp::Shl {
                self.out.with("lda", &low);
                self.shift_by(BinOp::Shl, Ty::U16, count);
                self.out.with("sta", &high);
                self.out.with("stz", &low);
            } else {
                self.out.with("lda", &high);
                self.shift_by(BinOp::Shr, Ty::I16, count);
                self.out.with("sta", &low);
                self.out.with("lda", &high);
                self.sign_of_a();
                self.out.with("sta", &high);
            }
            return;
        }
        if op == BinOp::Shr && count >= 12 {
            // Shifting left `16 - count` places into the words above is
            // shorter; the result is then the upper two words.
            let above = self.temp(4);
            let [middle, top] = [Operand::Mem(above), Operand::Mem(above + 2)];
            self.out.with("lda", &high);
            self.out.with("sta", &middle);
            self.sign_of_a();
            self.out.with("sta", &top);
            for _ in count..16 {
                self.out.with("asl", &low);
                self.out.with("rol", &middle);
                self.out.with("rol", &top);
            }
            self.out.with("lda", &middle);
            self.out.with("sta", &low);
            self.out.with("lda", &top);
            self.out.with("sta", &high);
            return;
        }
        if count >= 8
            && let Some(middle) = middle
        {
            count -= 8;
            if op == BinOp::Shl {
                self.out.with("lda", &middle);
                self.out.with("sta", &high);
                self.out.with("lda", &low);
                self.out.op("xba");
                self.out.with("and", &Operand::Imm(0xFF00));
                self.out.with("sta", &low);
            } else {
                self.out.with("lda", &middle);
                self.out.with("sta", &low);
                let positive = self.out.label();
                self.out.with("lda", &high);
                self.out.op("xba");
                self.out.with("and", &Operand::Imm(0xFF));
                self.out.with("cmp", &Operand::Imm(0x80));
                self.out.jump("bcc", &positive);
                self.out.with("ora", &Operand::Imm(0xFF00));
                self.out.place(&positive);
                self.out.with("sta", &high);
            }
        }
        for _ in 0..count {
            self.shift32_once(op, out);
        }
    }

    /// Computes the low word of `expr` into A if it is a value shifted right by one
    /// byte or two: that is a word in memory, and no others are needed.
    pub(super) fn upper_word(&mut self, expr: &Expr) -> bool {
        let shifted = |expr: &Expr, wanted| match expr {
            Expr::Binary(op, _, a, b) if *op == wanted => match **b {
                Expr::Const(count, _) => Some(((**a).clone(), count)),
                _ => None,
            },
            _ => None,
        };
        let Some((mut a, mut right)) = shifted(expr, BinOp::Shr) else {
            return false;
        };
        // To the left before means less to the right, but for bits above the word.
        if let Some((inner, left @ 0..=16)) = shifted(&a, BinOp::Shl)
            && right == 16
        {
            (a, right) = (inner, right - left);
        }
        if right != 8 && right != 16 {
            return false;
        }
        let [low, high] = self.value32(&a);
        match (&low, &high) {
            _ if right == 16 => self.load(&high),
            (Operand::Mem(l), Operand::Mem(h)) if *h == l + 2 => {
                self.load(&Operand::Mem(l + 1));
            }
            _ => {
                let at = Operand::Mem(self.temp(2));
                self.load(&high);
                self.shift_by(BinOp::Shl, Ty::U16, 8);
                self.out.with("sta", &at);
                self.load(&low);
                self.shift_by(BinOp::Shr, Ty::U16, 8);
                self.out.with("ora", &at);
            }
        }
        true
    }

    /// Replaces A by 0 or `$FFFF` according to its sign.
    fn sign_of_a(&mut self) {
        self.out.op("asl");
        self.out.with("lda", &Operand::Imm(0));
        self.out.with("adc", &Operand::Imm(0xFFFF));
        self.out.with("eor", &Operand::Imm(0xFFFF));
    }

    /// The word a `I32` expression was widened from, if it was, and whether
    /// that word is signed.
    fn narrow<'e>(&self, expr: &'e Expr) -> Option<(std::borrow::Cow<'e, Expr>, bool)> {
        use std::borrow::Cow;
        match expr {
            Expr::Cast(Ty::I32, a) if self.type_of(a) != Ty::I32 => {
                Some((Cow::Borrowed(a), self.type_of(a).signed()))
            }
            Expr::Const(value, _) if (-0x8000..0x1_0000).contains(value) => {
                let ty = if *value < 0 { Ty::I16 } else { Ty::U16 };
                Some((Cow::Owned(Expr::Const(*value, ty)), ty.signed()))
            }
            _ => None,
        }
    }

    /// A product of two widened words needs only a 16 by 16 multiplication.
    fn multiply_wide(&mut self, a: &Expr, b: &Expr, out: &Pair) -> bool {
        let (Some((mut a, mut signed_a)), Some((mut b, mut signed_b))) =
            (self.narrow(a), self.narrow(b))
        else {
            return false;
        };
        if signed_b && !signed_a {
            std::mem::swap(&mut a, &mut b);
            std::mem::swap(&mut signed_a, &mut signed_b);
        }
        let (left, right) = self.pair16(&a, &b);
        self.load(&left);
        self.out.with("sta", &Operand::Mem(MATH_A));
        self.load(&right);
        self.out.with("sta", &Operand::Mem(MATH_B));
        self.out.call(match (signed_a, signed_b) {
            (false, _) => "rt_mul_uu",
            (true, false) => "rt_mul_su",
            (true, true) => "rt_mul_ss",
        });
        self.copy_pair(&[Operand::Mem(MATH_R), Operand::Mem(MATH_R + 2)], out);
        true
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
        if op == BinOp::Mul && self.multiply_wide(a, b, out) {
            return;
        }
        let (left, right) = self.pair32(a, b, out);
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
