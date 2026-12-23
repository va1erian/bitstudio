//! 16.16 fixed point, with the cheap cases of a constant operand.

use rivet_mir::{Expr, Ty};

use super::Gen;
use super::muldiv::power_of_two;

impl Gen<'_> {
    pub(super) fn fix_multiply(&mut self, a: &Expr, b: &Expr, d: u8) {
        let (a, b) = if self.constant(a).is_some() {
            (b, a)
        } else {
            (a, b)
        };
        let Some(value) = self.constant(b) else {
            return self.helper("__fixmul", a, b, d);
        };
        if value == 0 {
            return self.load_constant(0, Ty::I32, d);
        }
        if let Some(shift) = power_of_two(value) {
            self.eval(a, d);
            if shift < 16 {
                self.shift_by("asr", 'l', 16 - shift, d);
            } else {
                self.shift_by("lsl", 'l', shift - 16, d);
            }
        } else if value & 0xFFFF == 0 {
            // A whole number: the shift by 16 is exact.
            let whole = Expr::Const(value >> 16, Ty::I32);
            self.multiply(Ty::I32, a, &whole, d);
        } else if (0..0x1_0000).contains(&value) {
            self.helper("__fixmul_frac", a, b, d);
        } else {
            self.helper("__fixmul", a, b, d);
        }
    }

    pub(super) fn fix_divide(&mut self, a: &Expr, b: &Expr, d: u8) {
        if let Some(value) = self.constant(b) {
            if value == 0 {
                return self.load_constant(0, Ty::I32, d);
            }
            if let Some(shift) = power_of_two(value).filter(|&s| s <= 16) {
                self.eval(a, d);
                return self.shift_by("lsl", 'l', 16 - shift, d);
            }
            if value & 0xFFFF == 0 {
                // (a << 16) / (n << 16) is a / n.
                let whole = Expr::Const(value >> 16, Ty::I32);
                return self.divide(false, Ty::I32, a, &whole, d);
            }
        }
        self.helper("__fixdiv", a, b, d);
    }
}
