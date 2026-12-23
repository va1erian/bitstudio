//! Comparisons and conditional branches.

use rivet_mir::{CmpOp, Expr, LogicOp, Ty, UnOp};

use super::Gen;
use super::binary::Accepts;
use super::operand::{Source, op_size};

/// The 68000 condition that is true when `a op b`.
fn condition(op: CmpOp, signed: bool) -> &'static str {
    match (op, signed) {
        (CmpOp::Eq, _) => "eq",
        (CmpOp::Ne, _) => "ne",
        (CmpOp::Lt, true) => "lt",
        (CmpOp::Le, true) => "le",
        (CmpOp::Gt, true) => "gt",
        (CmpOp::Ge, true) => "ge",
        (CmpOp::Lt, false) => "cs",
        (CmpOp::Le, false) => "ls",
        (CmpOp::Gt, false) => "hi",
        (CmpOp::Ge, false) => "cc",
    }
}

/// `b op' a` for `a op b`.
fn mirrored(op: CmpOp) -> CmpOp {
    match op {
        CmpOp::Lt => CmpOp::Gt,
        CmpOp::Le => CmpOp::Ge,
        CmpOp::Gt => CmpOp::Lt,
        CmpOp::Ge => CmpOp::Le,
        other => other,
    }
}

fn inverted(op: CmpOp) -> CmpOp {
    match op {
        CmpOp::Eq => CmpOp::Ne,
        CmpOp::Ne => CmpOp::Eq,
        CmpOp::Lt => CmpOp::Ge,
        CmpOp::Le => CmpOp::Gt,
        CmpOp::Gt => CmpOp::Le,
        CmpOp::Ge => CmpOp::Lt,
    }
}

impl Gen<'_> {
    /// Sets the condition codes for `a op b` and returns the condition.
    pub(super) fn compare(&mut self, op: CmpOp, ty: Ty, a: &Expr, b: &Expr) -> &'static str {
        let size = op_size(ty);
        let swap = self.constant(a).is_some() && self.constant(b).is_none();
        let (a, b, op) = if swap {
            (b, a, mirrored(op))
        } else {
            (a, b, op)
        };
        let left = self.direct(a, size);
        match (left, self.direct(b, size)) {
            (Some(Source::Register(r)), Some(right)) => {
                self.compare_with(size, &right, &format!("d{r}"));
            }
            (Some(Source::Memory(left)), Some(right @ Source::Constant(_))) => {
                self.compare_with(size, &right, &left);
            }
            (_, right) => {
                let d = self.take();
                let target = d.unwrap_or(0);
                if let Some(right @ Source::Constant(_)) = right {
                    self.eval_borrowing(a, d, |g| {
                        g.compare_with(size, &right, &format!("d{target}"))
                    });
                } else if d.is_some() {
                    self.with_source(a, b, target, size, Accepts::Anything, |g, source| {
                        g.asm(format_args!("cmp.{size} {source},d{target}"));
                    });
                } else {
                    self.spilled_compare(size, a, b);
                }
                if let Some(d) = d {
                    self.release(d);
                }
            }
        }
        condition(op, ty.signed())
    }

    fn compare_with(&mut self, size: char, right: &Source, left: &str) {
        match right {
            Source::Constant(0) => self.asm(format_args!("tst.{size} {left}")),
            Source::Constant(v) => self.asm(format_args!("cmpi.{size} #{v},{left}")),
            other => self.asm(format_args!("cmp.{size} {},{left}", other.text())),
        }
    }

    /// Computes `a` in the temporary `d`, or in `d0` saved on the stack, and
    /// runs `then` on it, preserving the condition codes `then` sets.
    fn eval_borrowing(&mut self, a: &Expr, d: Option<u8>, then: impl FnOnce(&mut Self)) {
        match d {
            Some(d) => {
                self.eval(a, d);
                then(self);
            }
            None => {
                self.asm("move.l d0,-(sp)");
                self.eval(a, 0);
                then(self);
                // `movem` leaves the condition codes alone.
                self.asm("movem.l (sp)+,d0");
            }
        }
    }

    /// A comparison of two computed values when no temporary is free.
    fn spilled_compare(&mut self, size: char, a: &Expr, b: &Expr) {
        self.asm("movem.l d0-d2,-(sp)");
        let saved = self.free;
        self.free = 0b110;
        self.with_source(a, b, 0, size, Accepts::Anything, |g, source| {
            g.asm(format_args!("cmp.{size} {source},d0"));
        });
        self.free = saved;
        self.asm("movem.l (sp)+,d0-d2");
    }

    /// Jumps to `target` when `expr` is true (`when`) or false (`!when`).
    pub(super) fn branch(&mut self, expr: &Expr, target: &str, when: bool) {
        match expr {
            Expr::Compare(op, ty, a, b) => {
                let op = if when { *op } else { inverted(*op) };
                let condition = self.compare(op, *ty, a, b);
                self.asm(format_args!("b{condition} {target}"));
            }
            Expr::Unary(UnOp::IsZero, inner) => self.test(inner, target, !when),
            Expr::Logic(op, a, b) => {
                // `a and b` is false, and `a or b` true, as soon as one is.
                if (*op == LogicOp::Or) == when {
                    self.branch(a, target, when);
                    self.branch(b, target, when);
                } else {
                    let skip = self.label();
                    self.branch(a, &skip, !when);
                    self.branch(b, target, when);
                    self.place(&skip);
                }
            }
            _ => match self.constant(expr) {
                Some(value) if (value != 0) == when => self.asm(format_args!("bra {target}")),
                Some(_) => {}
                None => self.test(expr, target, when),
            },
        }
    }

    /// Jumps to `target` when `expr` is nonzero (`when`) or zero.
    fn test(&mut self, expr: &Expr, target: &str, when: bool) {
        if matches!(
            expr,
            Expr::Compare(..) | Expr::Logic(..) | Expr::Unary(UnOp::IsZero, _)
        ) {
            return self.branch(expr, target, when);
        }
        let ty = self.type_of(expr);
        let size = op_size(ty);
        match self.direct(expr, size) {
            Some(Source::Constant(value)) => {
                if (value != 0) == when {
                    self.asm(format_args!("bra {target}"));
                }
                return;
            }
            Some(source) => self.asm(format_args!("tst.{size} {}", source.text())),
            None => {
                let d = self.take();
                let register = d.unwrap_or(0);
                self.eval_borrowing(expr, d, |g| g.asm(format_args!("tst.{size} d{register}")));
                if let Some(d) = d {
                    self.release(d);
                }
            }
        }
        let condition = if when { "ne" } else { "eq" };
        self.asm(format_args!("b{condition} {target}"));
    }
}
