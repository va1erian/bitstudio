//! 8- and 16-bit expressions, computed into A.

use rivet_mir::{BinOp, Expr, Ty, UnOp};

use super::{Gen, Operand};

impl Gen<'_> {
    /// An operand holding the value of a 16-bit expression. X may still need
    /// loading ([`Gen::reach`]).
    pub(super) fn value16(&mut self, expr: &Expr) -> Operand {
        if self.is_leaf(expr) {
            return self.leaf(expr)[0].clone();
        }
        self.value16_into_a(expr);
        // Reserved afterwards, so nothing is held while computing.
        let at = Operand::Mem(self.temp(2));
        self.out.with("sta", &at);
        at
    }

    /// The operands of two expressions, the deeper one computed first.
    pub(super) fn pair16(&mut self, a: &Expr, b: &Expr) -> (Operand, Operand) {
        if Self::height(a) > Self::height(b) {
            let left = self.value16(a);
            (left, self.value16(b))
        } else {
            let right = self.value16(b);
            (self.value16(a), right)
        }
    }

    /// Computes a 16-bit (or `U8`, zero-extended) expression into A.
    pub(super) fn value16_into_a(&mut self, expr: &Expr) {
        let mark = self.mark();
        match expr {
            _ if self.is_leaf(expr) => {
                let operand = self.leaf(expr)[0].clone();
                self.load(&operand);
            }
            Expr::Unary(UnOp::Neg, a) => {
                self.value16_into_a(a);
                self.out.with("eor", &Operand::Imm(0xFFFF));
                self.out.op("inc");
                self.mask(self.type_of(a));
            }
            Expr::Unary(UnOp::Not, a) => {
                self.value16_into_a(a);
                let bits = if self.type_of(a) == Ty::U8 {
                    0xFF
                } else {
                    0xFFFF
                };
                self.out.with("eor", &Operand::Imm(bits));
            }
            Expr::Unary(UnOp::IsZero, _) | Expr::Compare(..) | Expr::Logic(..) => {
                self.truth(expr);
            }
            Expr::Binary(op, ty, a, b) => self.binary16(*op, *ty, a, b),
            Expr::Cast(ty, a) => {
                if self.type_of(a) == Ty::I32 {
                    if self.upper_word(a) {
                        self.mask(*ty);
                        return self.release(mark);
                    }
                    let pair = self.value32(a);
                    self.load(&pair[0]);
                } else if *ty == Ty::U8 && self.middle_byte(a) {
                    return self.release(mark);
                } else {
                    self.value16_into_a(a);
                }
                if *ty == Ty::U8 && !self.is_byte(a) {
                    self.mask(Ty::U8);
                }
            }
            _ => unreachable!("leaves are handled above"),
        }
        self.release(mark);
    }

    /// Truncates A to `ty`.
    fn mask(&mut self, ty: Ty) {
        if ty == Ty::U8 {
            self.out.with("and", &Operand::Imm(0xFF));
        }
    }

    fn binary16(&mut self, op: BinOp, ty: Ty, a: &Expr, b: &Expr) {
        let constant = match b {
            Expr::Const(value, _) => Some(*value as u16),
            _ => None,
        };
        match op {
            BinOp::Add | BinOp::Sub | BinOp::And | BinOp::Or | BinOp::Xor => {
                self.simple16(op, a, b);
                if matches!(op, BinOp::Add | BinOp::Sub) {
                    self.mask(ty);
                }
            }
            BinOp::Shl | BinOp::Shr => self.shift16(op, ty, a, b, constant),
            BinOp::Mul => self.multiply16(ty, a, b),
            BinOp::Div | BinOp::Rem => self.divide16(op, ty, a, b, constant),
            BinOp::FixMul | BinOp::FixDiv => unreachable!("fixed point is I32"),
        }
    }

    /// One ALU instruction per operation, using memory operands in place.
    fn simple16(&mut self, op: BinOp, a: &Expr, b: &Expr) {
        let commutes = op != BinOp::Sub;
        // Put the operand that is already somewhere on the right.
        let (a, b) = if commutes && self.is_leaf(a) && !self.is_leaf(b) {
            (b, a)
        } else {
            (a, b)
        };
        if self.is_leaf(a) && self.is_leaf(b) {
            let left = self.leaf(a)[0].clone();
            let right = self.leaf(b)[0].clone();
            let right = self.separate(right, &left);
            self.load_beside(&left, &right);
            self.alu(op, &right);
            return;
        }
        // A may be recomputed freely before the right operand's index is used.
        let right = if self.is_plain(b) {
            self.leaf(b)[0].clone()
        } else if op == BinOp::Sub && Self::height(a) > Self::height(b) {
            // `a - b` with `a` first: the held value minus A.
            let left = self.value16(a);
            self.value16_into_a(b);
            self.out.with("eor", &Operand::Imm(0xFFFF));
            // Loading X changes the carry, so do it first.
            self.reach_keeping_a(&left);
            self.out.op("sec");
            self.out.with("adc", &left);
            return;
        } else if commutes && Self::height(a) > Self::height(b) {
            let held = self.value16(a);
            self.value16_into_a(b);
            self.reach_keeping_a(&held);
            self.alu(op, &held);
            return;
        } else {
            self.value16(b)
        };
        self.value16_into_a(a);
        self.reach_keeping_a(&right);
        self.alu(op, &right);
    }

    fn alu(&mut self, op: BinOp, right: &Operand) {
        match op {
            BinOp::Add if *right == Operand::Imm(1) => self.out.op("inc"),
            BinOp::Sub if *right == Operand::Imm(1) => self.out.op("dec"),
            BinOp::Add => {
                self.out.op("clc");
                self.out.with("adc", right);
            }
            BinOp::Sub => {
                self.out.op("sec");
                self.out.with("sbc", right);
            }
            BinOp::And => self.out.with("and", right),
            BinOp::Or => self.out.with("ora", right),
            _ => self.out.with("eor", right),
        }
    }

    fn shift16(&mut self, op: BinOp, ty: Ty, a: &Expr, b: &Expr, constant: Option<u16>) {
        let operands = match constant {
            Some(_) => None,
            None => Some(self.pair16(a, b)),
        };
        let value = operands.as_ref().map(|(value, _)| value.clone());
        let count = operands.map(|(_, c)| {
            // LDX has no long or X-indexed mode, so keep the count in memory.
            if c.index().is_none() && matches!(c, Operand::Mem(_)) {
                return c;
            }
            let at = Operand::Mem(self.temp(2));
            self.load(&c);
            self.out.with("sta", &at);
            at
        });
        match value {
            Some(value) => self.load(&value),
            None => self.value16_into_a(a),
        }
        match count {
            None => self.shift_by(op, ty, constant.unwrap_or(0).min(16)),
            Some(count) => {
                let (top, done) = (self.out.label(), self.out.label());
                self.out.with("ldx", &count);
                self.out.jump("beq", &done);
                self.out.place_top(&top);
                self.shift_by(op, ty, 1);
                self.out.op("dex");
                self.out.jump("bne", &top);
                self.out.place(&done);
            }
        }
        if op == BinOp::Shl {
            self.mask(ty);
        }
    }

    /// Shifts A a fixed number of places.
    pub(super) fn shift_by(&mut self, op: BinOp, ty: Ty, mut count: u16) {
        if op == BinOp::Shr && ty.signed() && count >= 3 {
            self.shift_right_signed(count.min(15));
            return;
        }
        if count >= 8 {
            self.out.op("xba");
            let keep = if op == BinOp::Shl { 0xFF00 } else { 0x00FF };
            self.out.with("and", &Operand::Imm(keep));
            count -= 8;
        }
        for _ in 0..count {
            match op {
                BinOp::Shl => self.out.op("asl"),
                _ if ty.signed() => {
                    self.out.with("cmp", &Operand::Imm(0x8000));
                    self.out.op("ror");
                }
                _ => self.out.op("lsr"),
            }
        }
    }

    /// Shifts a signed A right by 3 to 15 places. Shifting in the sign takes two
    /// instructions a place, so zeros are shifted in and the sign put right.
    fn shift_right_signed(&mut self, count: u16) {
        if count == 7 {
            // One place left and a byte right; the carry keeps the sign.
            let positive = self.out.label();
            self.out.op("asl");
            self.out.op("xba");
            self.out.with("and", &Operand::Imm(0xFF));
            self.out.jump("bcc", &positive);
            self.out.with("ora", &Operand::Imm(0xFF00));
            self.out.place(&positive);
            return;
        }
        self.shift_by(BinOp::Shr, Ty::U16, count);
        let sign = Operand::Imm(0x8000 >> count);
        self.out.with("eor", &sign);
        self.out.op("sec");
        self.out.with("sbc", &sign);
    }

    /// Computes the low byte of `expr` if it is a word shifted right by a little
    /// less than a byte: swapping the bytes takes fewer shifts the other way.
    fn middle_byte(&mut self, expr: &Expr) -> bool {
        let Expr::Binary(BinOp::Shr, Ty::U16 | Ty::I16, a, count) = expr else {
            return false;
        };
        let Expr::Const(count @ 5..=7, _) = **count else {
            return false;
        };
        self.value16_into_a(a);
        self.shift_by(BinOp::Shl, Ty::U16, 8 - count as u16);
        self.out.op("xba");
        self.mask(Ty::U8);
        true
    }

    /// Whether `expr` is a byte in a word.
    fn is_byte(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Const(value, _) => (0..256).contains(value),
            Expr::Binary(BinOp::Shr, Ty::U16, _, count) => {
                matches!(**count, Expr::Const(8.., _))
            }
            Expr::Cast(_, a) => self.type_of(a) == Ty::U8 || self.is_byte(a),
            _ => self.type_of(expr) == Ty::U8,
        }
    }

    fn multiply16(&mut self, ty: Ty, a: &Expr, b: &Expr) {
        let (a, b) = if matches!(a, Expr::Const(..)) {
            (b, a)
        } else {
            (a, b)
        };
        if let Expr::Const(value, _) = b {
            let value = *value as u16;
            if value.count_ones() <= 3 {
                self.multiply_by_constant(a, value);
                self.mask(ty);
                return;
            }
        }
        let (left, right) = self.pair16(a, b);
        if self.is_byte(a) && self.is_byte(b) && !self.alloc.cartridge.has_sa1() {
            // Both factors fit the hardware multiplier: A = low, B = high.
            self.load(&right);
            self.out.op("xba");
            self.reach_keeping_a(&left);
            self.out.with("ora", &left);
            self.hardware_multiply();
        } else {
            self.load(&right);
            self.out.op("tax");
            self.out.forget_a();
            if let Some(index) = left.index() {
                // Keep the multiplier while X is used for the other factor.
                let at = Operand::Mem(self.temp(2));
                self.out.load_x(index);
                self.out.with("lda", &left);
                self.out.with("sta", &at);
                self.load(&right);
                self.out.op("tax");
                self.out.with("lda", &at);
            } else {
                self.out.with("lda", &left);
            }
            self.out.call("rt_mul16");
        }
        self.mask(ty);
    }

    /// Starts an 8 by 8 multiplication of A's two bytes and reads the result.
    fn hardware_multiply(&mut self) {
        // WRMPYA/B $4202, RDMPY $4216; 8 CPU cycles (snes-core memory.rs), of
        // which the load takes 4 before it reads.
        self.out.text.push_str("    sta.l $004202\n");
        self.out.op("nop");
        self.out.op("nop");
        self.out.text.push_str("    lda.l $004216\n");
        self.out.forget_a();
    }

    /// Divides A by a byte. The SA-1 has no way to the divider of the console, and one of its
    /// own that is best left to `runtime/sa1_math.s`.
    fn divide_by_byte(&mut self, divisor: u16, remainder: bool) {
        if !self.alloc.cartridge.has_sa1() {
            self.hardware_divide(divisor, remainder);
            return;
        }
        let load = format!("    ldx #${divisor:04X}\n");
        self.out.text.push_str(&load);
        self.out
            .call(if remainder { "rt_urem16" } else { "rt_udiv16" });
    }

    /// Divides A by a byte on the hardware divider: dividend `$4204`, divisor
    /// `$4206`, quotient `$4214`, remainder `$4216`; 16 CPU cycles.
    fn hardware_divide(&mut self, divisor: u16, remainder: bool) {
        let result = if remainder { "004216" } else { "004214" };
        let nops = "    nop\n".repeat(6);
        self.out.text.push_str(&format!(
            "    sta.l $004204\n    sep #$20\n    lda.b #${divisor:02X}\n    \
             sta.l $004206\n{nops}    rep #$20\n    lda.l ${result}\n"
        ));
        self.out.forget();
    }

    fn multiply_by_constant(&mut self, a: &Expr, value: u16) {
        if value == 0 {
            self.out.with("lda", &Operand::Imm(0));
            return;
        }
        if value.count_ones() == 1 {
            self.value16_into_a(a);
            self.shift_by(BinOp::Shl, Ty::U16, value.trailing_zeros() as u16);
            return;
        }
        // Horner's rule over the set bits, most significant first.
        let at = self.value16(a);
        self.load(&at);
        for bit in (0..15 - value.leading_zeros() as u16 + 1).rev().skip(1) {
            self.out.op("asl");
            if value & (1 << bit) != 0 {
                self.reach_keeping_a(&at);
                self.out.op("clc");
                self.out.with("adc", &at);
            }
        }
    }

    fn divide16(&mut self, op: BinOp, ty: Ty, a: &Expr, b: &Expr, constant: Option<u16>) {
        if let Some(value) = constant.filter(|v| !ty.signed() && v.is_power_of_two()) {
            self.value16_into_a(a);
            match op {
                BinOp::Div => self.shift_by(BinOp::Shr, ty, value.trailing_zeros() as u16),
                _ => self.out.with("and", &Operand::Imm(value - 1)),
            }
            return;
        }
        if let Some(value) = constant.filter(|v| !ty.signed() && (1..256).contains(v)) {
            self.value16_into_a(a);
            self.divide_by_byte(value, op == BinOp::Rem);
            return;
        }
        let (left, right) = self.pair16(a, b);
        let right = if right.index().is_some() {
            let at = Operand::Mem(self.temp(2));
            self.load(&right);
            self.out.with("sta", &at);
            at
        } else {
            right
        };
        self.load(&left);
        self.out.op("tay");
        self.out.with("lda", &right);
        self.out.op("tax");
        self.out.op("tya");
        let routine = match (ty.signed(), op) {
            (false, BinOp::Div) => "rt_udiv16",
            (false, _) => "rt_urem16",
            (true, BinOp::Div) => "rt_sdiv16",
            (true, _) => "rt_srem16",
        };
        self.out.call(routine);
    }
}
