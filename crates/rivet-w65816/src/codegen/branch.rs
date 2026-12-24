//! Conditions: comparisons and logic as jumps.

use rivet_mir::{BinOp, CmpOp, Expr, LogicOp, Ty, UnOp};

use super::{Gen, Operand};

/// The comparison that is true when `op` is false.
fn inverse(op: CmpOp) -> CmpOp {
    match op {
        CmpOp::Eq => CmpOp::Ne,
        CmpOp::Ne => CmpOp::Eq,
        CmpOp::Lt => CmpOp::Ge,
        CmpOp::Ge => CmpOp::Lt,
        CmpOp::Le => CmpOp::Gt,
        CmpOp::Gt => CmpOp::Le,
    }
}

impl Gen<'_> {
    /// Computes a condition into A as 0 or 1.
    pub(super) fn truth(&mut self, expr: &Expr) {
        let (no, done) = (self.out.label(), self.out.label());
        self.branch(expr, false, &no);
        self.out.with("lda", &Operand::Imm(1));
        self.out.jump("bra", &done);
        self.out.place(&no);
        self.out.with("lda", &Operand::Imm(0));
        self.out.place(&done);
    }

    /// Jumps to `target` when the truth of `expr` equals `when`.
    pub(super) fn branch(&mut self, expr: &Expr, when: bool, target: &str) {
        let mark = self.mark();
        match expr {
            Expr::Const(value, _) => {
                if (*value != 0) == when {
                    self.out.jump("jra", target);
                }
            }
            Expr::Unary(UnOp::IsZero, a) => self.nonzero(a, !when, target),
            Expr::Logic(op, a, b) => {
                // `a && b` jumps when true only if both do; `a || b` when false.
                if (*op == LogicOp::And) == when {
                    let skip = self.out.label();
                    self.branch(a, !when, &skip);
                    self.branch(b, when, target);
                    self.out.place(&skip);
                } else {
                    self.branch(a, when, target);
                    self.branch(b, when, target);
                }
            }
            Expr::Compare(op, ty, a, b) => {
                let op = if when { *op } else { inverse(*op) };
                if *ty == Ty::I32 {
                    self.compare32(op, a, b, target);
                } else {
                    self.compare16(op, *ty, a, b, target);
                }
            }
            _ => self.nonzero(expr, when, target),
        }
        self.release(mark);
    }

    /// Jumps when `expr != 0` equals `when`.
    fn nonzero(&mut self, expr: &Expr, when: bool, target: &str) {
        match expr {
            Expr::Compare(..) | Expr::Logic(..) | Expr::Unary(UnOp::IsZero, _) => {
                self.branch(expr, when, target);
                return;
            }
            _ if self.type_of(expr) == Ty::I32 => {
                let pair = self.value32(expr);
                let pair = self.separate_pair(pair.clone(), &pair[0]);
                self.load(&pair[0]);
                self.reach_keeping_a(&pair[1]);
                self.out.with("ora", &pair[1]);
            }
            // BIT leaves the value in A for what comes next.
            Expr::Binary(BinOp::And, _, a, mask) if let Expr::Const(mask, _) = **mask => {
                self.value16_into_a(a);
                self.out.with("bit", &Operand::Imm(mask as u16));
            }
            _ => {
                self.value16_into_a(expr);
                if !self.out.flags_from_a() {
                    self.out.with("cmp", &Operand::Imm(0));
                }
            }
        }
        self.out.jump(if when { "jne" } else { "jeq" }, target);
    }

    fn compare16(&mut self, op: CmpOp, ty: Ty, a: &Expr, b: &Expr, target: &str) {
        // Keep a constant on the right.
        let (op, a, b) = match (a, b) {
            (Expr::Const(..), _) => (swapped(op), b, a),
            _ => (op, a, b),
        };
        let signed = ty.signed();
        if let Expr::Const(value, _) = b {
            let (mut op, mut value) = (op, *value);
            // Turn `>` and `<=` into `>=` and `<` of the next value.
            if matches!(op, CmpOp::Gt | CmpOp::Le) {
                let max = match ty {
                    Ty::U8 => 0xFF,
                    Ty::U16 => 0xFFFF,
                    _ => 0x7FFF,
                };
                if value == max {
                    if op == CmpOp::Le {
                        self.out.jump("jra", target);
                    }
                    return;
                }
                value += 1;
                op = if op == CmpOp::Gt {
                    CmpOp::Ge
                } else {
                    CmpOp::Lt
                };
            }
            if value == 0 && matches!(op, CmpOp::Eq | CmpOp::Ne) {
                return self.nonzero(a, op == CmpOp::Ne, target);
            }
            self.value16_into_a(a);
            if value == 0 && signed {
                if !self.out.flags_from_a() {
                    self.out.with("cmp", &Operand::Imm(0));
                }
                let mnemonic = if op == CmpOp::Lt { "jmi" } else { "jpl" };
                self.out.jump(mnemonic, target);
            } else if signed && !matches!(op, CmpOp::Eq | CmpOp::Ne) {
                // Flipping both sign bits orders signed values as unsigned.
                self.out.with("eor", &Operand::Imm(0x8000));
                self.out.with("cmp", &Operand::Imm(value as u16 ^ 0x8000));
                self.jump_if(op, false, target);
            } else {
                self.out.with("cmp", &Operand::Imm(value as u16));
                self.jump_if(op, false, target);
            }
            return;
        }
        let (op, a, b) = match op {
            CmpOp::Gt | CmpOp::Le => (swapped(op), b, a),
            _ => (op, a, b),
        };
        let (left, right) = self.pair16(a, b);
        let right = self.separate(right, &left);
        self.load_beside(&left, &right);
        if signed && !matches!(op, CmpOp::Eq | CmpOp::Ne) {
            self.out.op("sec");
            self.out.with("sbc", &right);
            self.fix_overflow();
            self.jump_if(op, true, target);
        } else {
            self.out.with("cmp", &right);
            self.jump_if(op, false, target);
        }
    }

    /// After a signed subtraction, makes N the sign of the true difference.
    fn fix_overflow(&mut self) {
        let done = self.out.label();
        self.out.jump("bvc", &done);
        self.out.with("eor", &Operand::Imm(0x8000));
        self.out.place(&done);
    }

    /// Jumps when the flags of a comparison say `op` holds. `from_sign` when N
    /// carries the order instead of C.
    fn jump_if(&mut self, op: CmpOp, from_sign: bool, target: &str) {
        let mnemonic = match (op, from_sign) {
            (CmpOp::Eq, _) => "jeq",
            (CmpOp::Ne, _) => "jne",
            (CmpOp::Lt, false) => "jcc",
            (CmpOp::Lt, true) => "jmi",
            (_, false) => "jcs",
            (_, true) => "jpl",
        };
        self.out.jump(mnemonic, target);
    }

    fn compare32(&mut self, op: CmpOp, a: &Expr, b: &Expr, target: &str) {
        let (op, a, b) = match op {
            CmpOp::Gt | CmpOp::Le => (swapped(op), b, a),
            _ => (op, a, b),
        };
        let out = self.temp_pair();
        let (left, right) = self.pair32(a, b, &out);
        let right = self.separate_pair(right, &left[0]);
        if matches!(op, CmpOp::Eq | CmpOp::Ne) {
            let differ = self.out.label();
            for i in 0..2 {
                self.reach(&left[i]);
                self.reach(&right[i]);
                self.out.with("lda", &left[i]);
                self.out.with("cmp", &right[i]);
                match (i, op) {
                    (0, CmpOp::Eq) => self.out.jump("bne", &differ),
                    (_, CmpOp::Eq) => self.out.jump("jeq", target),
                    _ => self.out.jump("jne", target),
                }
            }
            self.out.place(&differ);
            return;
        }
        if right == [Operand::Imm(0), Operand::Imm(0)] {
            self.load(&left[1]);
            if !self.out.flags_from_a() {
                self.out.with("cmp", &Operand::Imm(0));
            }
            self.out
                .jump(if op == CmpOp::Lt { "jmi" } else { "jpl" }, target);
            return;
        }
        // A 32-bit subtraction; only the sign of the result is used.
        self.load(&left[0]);
        self.reach_keeping_a(&right[0]);
        self.out.with("cmp", &right[0]);
        self.reach(&left[1]);
        self.out.with("lda", &left[1]);
        self.reach_keeping_a(&right[1]);
        self.out.with("sbc", &right[1]);
        self.fix_overflow();
        self.jump_if(op, true, target);
    }
}

/// `a op b` is `b swapped(op) a`.
fn swapped(op: CmpOp) -> CmpOp {
    match op {
        CmpOp::Lt => CmpOp::Gt,
        CmpOp::Gt => CmpOp::Lt,
        CmpOp::Le => CmpOp::Ge,
        CmpOp::Ge => CmpOp::Le,
        CmpOp::Eq | CmpOp::Ne => op,
    }
}
