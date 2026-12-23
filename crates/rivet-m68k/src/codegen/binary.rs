//! Two-operand operators.

use rivet_mir::{BinOp, Expr, Ty};

use super::Gen;
use super::operand::{Source, move_size, op_size};

/// Which operands an instruction accepts as its source.
#[derive(Clone, Copy)]
pub(super) enum Accepts {
    Anything,
    /// Constants and registers (`eor`).
    NotMemory,
    /// Registers only (shift counts).
    Register,
}

impl Accepts {
    fn allows(self, source: &Source) -> bool {
        match self {
            Accepts::Anything => true,
            Accepts::NotMemory => !matches!(source, Source::Memory(_)),
            Accepts::Register => matches!(source, Source::Register(_)),
        }
    }
}

impl Gen<'_> {
    /// Computes `a` into `d` and hands `op` an operand holding `b`, using a
    /// temporary register, or the stack when none is free. `op` must not use
    /// `a1`, and its condition codes survive.
    pub(super) fn with_source(
        &mut self,
        a: &Expr,
        b: &Expr,
        d: u8,
        size: char,
        accepts: Accepts,
        op: impl FnOnce(&mut Self, &str),
    ) {
        if let Some(source) = self.direct(b, size).filter(|s| accepts.allows(s)) {
            self.eval(a, d);
            op(self, &source.text());
        } else if let Some(s) = self.take() {
            self.eval(a, d);
            self.eval(b, s);
            op(self, &format!("d{s}"));
            self.release(s);
        } else {
            self.eval(b, d);
            self.asm(format_args!("move.l d{d},-(sp)"));
            self.eval(a, d);
            let borrowed = (d + 1) % 3;
            self.asm(format_args!("movea.l d{borrowed},a1"));
            self.asm(format_args!("move.l (sp)+,d{borrowed}"));
            op(self, &format!("d{borrowed}"));
            // `exg` leaves the condition codes alone.
            self.asm(format_args!("exg d{borrowed},a1"));
        }
    }

    pub(super) fn binary(&mut self, op: BinOp, ty: Ty, a: &Expr, b: &Expr, d: u8) {
        match op {
            BinOp::Add | BinOp::Sub | BinOp::And | BinOp::Or | BinOp::Xor => {
                self.simple(op, ty, a, b, d)
            }
            BinOp::Shl | BinOp::Shr => self.shift(op == BinOp::Shl, ty, a, b, d),
            BinOp::Mul => self.multiply(ty, a, b, d),
            BinOp::Div | BinOp::Rem => self.divide(op == BinOp::Rem, ty, a, b, d),
            BinOp::FixMul => self.fix_multiply(a, b, d),
            BinOp::FixDiv => self.fix_divide(a, b, d),
        }
    }

    fn simple(&mut self, op: BinOp, ty: Ty, a: &Expr, b: &Expr, d: u8) {
        let size = op_size(ty);
        // Put the operand that needs no code on the right.
        let swap =
            op != BinOp::Sub && self.direct(a, size).is_some() && self.direct(b, size).is_none();
        let (a, b) = if swap { (b, a) } else { (a, b) };
        if let Some(value) = self.constant(b) {
            self.eval(a, d);
            self.with_constant(op, size, value, &format!("d{d}"));
            return;
        }
        let name = mnemonic(op);
        let accepts = if op == BinOp::Xor {
            Accepts::NotMemory
        } else {
            Accepts::Anything
        };
        self.with_source(a, b, d, size, accepts, |g, source| {
            g.asm(format_args!("{name}.{size} {source},d{d}"));
        });
    }

    /// `target op= value` for a register or memory operand.
    pub(super) fn with_constant(&mut self, op: BinOp, size: char, value: i32, target: &str) {
        match op {
            BinOp::Add | BinOp::Sub if (1..=8).contains(&value) => {
                let name = mnemonic(op);
                self.asm(format_args!("{name}q.{size} #{value},{target}"));
            }
            BinOp::Add | BinOp::Sub | BinOp::Or | BinOp::Xor if value == 0 => {}
            _ => {
                let name = mnemonic(op);
                self.asm(format_args!("{name}i.{size} #{value},{target}"));
            }
        }
    }

    fn shift(&mut self, left: bool, ty: Ty, a: &Expr, count: &Expr, d: u8) {
        let size = op_size(ty);
        let name = match (left, ty.signed()) {
            (true, _) => "lsl",
            (false, true) => "asr",
            (false, false) => "lsr",
        };
        if let Some(count) = self.constant(count) {
            self.eval(a, d);
            self.shift_by(name, size, count as u32, d);
            return;
        }
        let count_size = move_size(Ty::U16);
        self.with_source(a, count, d, count_size, Accepts::Register, |g, source| {
            g.asm(format_args!("{name}.{size} {source},d{d}"));
        });
    }

    /// Shifts `d` by a constant below the width of `size`.
    pub(super) fn shift_by(&mut self, name: &str, size: char, mut count: u32, d: u8) {
        if count >= 16 && size == 'l' {
            match name {
                "lsl" => {
                    self.asm(format_args!("swap d{d}"));
                    self.asm(format_args!("clr.w d{d}"));
                }
                "lsr" => {
                    self.asm(format_args!("clr.w d{d}"));
                    self.asm(format_args!("swap d{d}"));
                }
                _ => {
                    self.asm(format_args!("swap d{d}"));
                    self.asm(format_args!("ext.l d{d}"));
                }
            }
            count -= 16;
        }
        if name == "lsl" && count == 1 {
            self.asm(format_args!("add.{size} d{d},d{d}"));
            return;
        }
        while count > 0 {
            let step = count.min(8);
            self.asm(format_args!("{name}.{size} #{step},d{d}"));
            count -= step;
        }
    }
}

pub(super) fn mnemonic(op: BinOp) -> &'static str {
    match op {
        BinOp::Sub => "sub",
        BinOp::And => "and",
        BinOp::Or => "or",
        BinOp::Xor => "eor",
        _ => "add",
    }
}
