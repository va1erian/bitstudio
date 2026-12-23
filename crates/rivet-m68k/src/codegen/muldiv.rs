//! Multiplication, division and remainder.

use rivet_mir::{BinOp, Expr, Ty};

use super::Gen;
use super::binary::Accepts;
use super::operand::move_size;

/// `log2(value)` when `value` is a power of two.
pub(super) fn power_of_two(value: i32) -> Option<u32> {
    (value > 0 && value & (value - 1) == 0).then(|| value.trailing_zeros())
}

impl Gen<'_> {
    /// Calls a runtime routine taking `d0` and `d1` and answering in `d0`,
    /// keeping whatever else is in the temporaries.
    pub(super) fn helper(&mut self, routine: &str, a: &Expr, b: &Expr, d: u8) {
        let live: Vec<u8> = (0..3)
            .filter(|&r| r != d && self.free & (1 << r) == 0)
            .collect();
        for r in &live {
            self.asm(format_args!("move.l d{r},-(sp)"));
        }
        if let Some(source) = self.direct(b, move_size(self.type_of(b))) {
            self.eval(a, d);
            if d != 0 {
                self.asm(format_args!("move.l d{d},d0"));
            }
            self.asm(format_args!("move.l {},d1", source.text()));
        } else {
            self.eval(b, d);
            self.asm(format_args!("move.l d{d},-(sp)"));
            self.eval(a, d);
            if d != 0 {
                self.asm(format_args!("move.l d{d},d0"));
            }
            self.asm("move.l (sp)+,d1");
        }
        self.asm(format_args!("jsr {routine}"));
        if d != 0 {
            self.asm(format_args!("move.l d0,d{d}"));
        }
        for r in live.iter().rev() {
            self.asm(format_args!("move.l (sp)+,d{r}"));
        }
    }

    pub(super) fn multiply(&mut self, ty: Ty, a: &Expr, b: &Expr, d: u8) {
        let (a, b) = if self.constant(a).is_some() {
            (b, a)
        } else {
            (a, b)
        };
        if let Some(value) = self.constant(b) {
            if value == 0 {
                return self.load_constant(0, ty, d);
            }
            if let Some(shift) = power_of_two(value) {
                self.eval(a, d);
                let size = super::operand::op_size(ty);
                return self.shift_by("lsl", size, shift, d);
            }
        }
        if ty == Ty::I32 {
            return self.helper("__mul32", a, b, d);
        }
        // The low 16 bits of the product do not depend on the signs.
        let name = if ty.signed() { "muls" } else { "mulu" };
        self.with_source(a, b, d, 'w', Accepts::Anything, |g, source| {
            g.asm(format_args!("{name}.w {source},d{d}"));
        });
        if ty == Ty::U8 {
            self.asm(format_args!("andi.w #$ff,d{d}"));
        }
    }

    pub(super) fn divide(&mut self, rem: bool, ty: Ty, a: &Expr, b: &Expr, d: u8) {
        if let Some(value) = self.constant(b) {
            if value == 0 || (rem && (value == 1 || (ty.signed() && value == -1))) {
                return self.load_constant(0, ty, d);
            }
            if let Some(shift) = power_of_two(value) {
                return self.divide_by_power(rem, ty, a, shift, d);
            }
        }
        if ty == Ty::I32 {
            let routine = if rem { "__rems32" } else { "__divs32" };
            return self.helper(routine, a, b, d);
        }
        self.divide_word(rem, ty, a, b, d);
    }

    fn divide_by_power(&mut self, rem: bool, ty: Ty, a: &Expr, shift: u32, d: u8) {
        let size = super::operand::op_size(ty);
        let mask = (1u32 << shift) - 1;
        self.eval(a, d);
        if !ty.signed() {
            if rem {
                self.with_constant(BinOp::And, size, mask as i32, &format!("d{d}"));
            } else {
                self.shift_by("lsr", size, shift, d);
            }
            return;
        }
        // Signed division rounds towards zero, shifting rounds down.
        let positive = self.label();
        self.asm(format_args!("tst.{size} d{d}"));
        self.asm(format_args!("bpl {positive}"));
        if rem {
            let done = self.label();
            self.asm(format_args!("neg.{size} d{d}"));
            self.asm(format_args!("andi.{size} #{mask},d{d}"));
            self.asm(format_args!("neg.{size} d{d}"));
            self.asm(format_args!("bra {done}"));
            self.place(&positive);
            self.asm(format_args!("andi.{size} #{mask},d{d}"));
            self.place(&done);
        } else {
            self.asm(format_args!("addi.{size} #{mask},d{d}"));
            self.place(&positive);
            self.shift_by("asr", size, shift, d);
        }
    }

    /// 8- and 16-bit division with `divu`/`divs`.
    fn divide_word(&mut self, rem: bool, ty: Ty, a: &Expr, b: &Expr, d: u8) {
        let constant = self.constant(b);
        let signed = ty.signed();
        // The only quotient that overflows is -32768 / -1. `divs` then leaves
        // the dividend, which is the wrapped quotient, but no remainder.
        if signed && constant == Some(-1) {
            self.eval(a, d);
            self.asm(format_args!("neg.w d{d}"));
            return;
        }
        let zero = self.label();
        let done = self.label();
        self.with_source(a, b, d, 'w', Accepts::Anything, |g, source| {
            if constant.is_none() {
                g.asm(format_args!("tst.w {source}"));
                g.asm(format_args!("beq {zero}"));
                if signed && rem {
                    g.asm(format_args!("cmpi.w #-1,{source}"));
                    g.asm(format_args!("beq {zero}"));
                }
            }
            if signed {
                g.asm(format_args!("ext.l d{d}"));
                g.asm(format_args!("divs.w {source},d{d}"));
            } else {
                g.zero_extend(d);
                g.asm(format_args!("divu.w {source},d{d}"));
            }
            if rem {
                g.asm(format_args!("swap d{d}"));
            }
            if constant.is_none() {
                g.asm(format_args!("bra {done}"));
                g.place(&zero);
                g.asm(format_args!("moveq #0,d{d}"));
                g.place(&done);
            }
        });
    }
}
