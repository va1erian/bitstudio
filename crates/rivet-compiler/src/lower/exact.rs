//! What a computed array asks of its arithmetic: a formula that divides by zero, or whose
//! result does not fit, is a mistake and not a table of wrong numbers.

use rivet_mir::{BinOp, Expr as Mir, Ty};
use rivet_syntax::Span;

use super::{Local, Lowerer, Value};
use crate::context::Checked;
use crate::fold;
use crate::types::Type;

const DIVIDES_BY_ZERO: &str = "this divides by zero";

const WIDER: &str = "compute in a larger type, as in `(a as i32) * b`";

impl Lowerer<'_, '_> {
    /// Whether what is lowered is part of a computed array.
    pub(super) fn computing(&self) -> bool {
        self.cx.bound.is_some()
    }

    /// The index or a `let` of the computed array called `name`.
    pub(super) fn bound(&self, name: &str) -> Option<Local> {
        let names = self.cx.bound.as_ref()?;
        let bound = names.iter().rev().find(|b| b.name == name)?;
        if let Some(at) = bound.declared {
            self.cx.uses.variable(at);
        }
        Some(Local::Known(bound.ty, bound.value))
    }

    /// `a op b` on values of `ty`, checked where it has to be exact.
    pub(super) fn folded(
        &mut self,
        span: Span,
        op: BinOp,
        ty: Type,
        a: Mir,
        b: Mir,
    ) -> Checked<Mir> {
        self.exact_binary(span, op, ty, &a, &b)?;
        Ok(fold::binary(op, ty.mir(), a, b))
    }

    /// Requires the exact result of an operation at `span` to be one of `ty`.
    fn fits(&mut self, span: Span, exact: i64, ty: Type) -> Checked<()> {
        if i64::from(ty.mir().wrap(exact)) == exact {
            return Ok(());
        }
        let shown = self.cx.show(ty);
        let message = format!("the result does not fit in `{shown}`");
        self.cx.error_help(span, message, WIDER)
    }

    /// Checks `a op b` on values of `ty`, where `op` is the operation of the machine.
    pub(super) fn exact_binary(
        &mut self,
        span: Span,
        op: BinOp,
        ty: Type,
        a: &Mir,
        b: &Mir,
    ) -> Checked<()> {
        let (Some(a), Some(b)) = (fold::constant(a), fold::constant(b)) else {
            return Ok(());
        };
        if !self.computing() {
            return Ok(());
        }
        let (a, b) = (i64::from(a), i64::from(b));
        let exact = match op {
            BinOp::Div | BinOp::Rem | BinOp::FixDiv if b == 0 => {
                return self.cx.error(span, DIVIDES_BY_ZERO);
            }
            BinOp::Add => a + b,
            BinOp::Sub => a - b,
            BinOp::Mul => a * b,
            BinOp::Div => a / b,
            BinOp::FixMul => (a * b) >> 16,
            BinOp::FixDiv => (a << 16) / b,
            _ => return Ok(()),
        };
        self.fits(span, exact, ty)
    }

    /// Checks that `a << count` loses no bit.
    pub(super) fn exact_shift(
        &mut self,
        span: Span,
        op: BinOp,
        value: &Value,
        count: &Value,
    ) -> Checked<()> {
        let (Some(a), Some(count)) = (value.known(), count.known()) else {
            return Ok(());
        };
        if !self.computing() {
            return Ok(());
        }
        let bits = value.ty.mir().bytes() * 8;
        if count < 0 || count as u32 >= bits {
            let message = format!("a shift of this type goes from 0 to {}", bits - 1);
            return self.cx.error_help(span, message, WIDER);
        }
        if op == BinOp::Shl {
            return self.fits(span, i64::from(a) << count, value.ty);
        }
        Ok(())
    }

    /// Checks that the opposite of `value` is one of its type.
    pub(super) fn exact_opposite(&mut self, span: Span, value: &Value) -> Checked<()> {
        match value.known() {
            Some(a) if self.computing() => self.fits(span, -i64::from(a), value.ty),
            _ => Ok(()),
        }
    }

    /// Checks that a number keeps its value, whole part for a `fix`, as a `to`, and what
    /// is counted, such as a cell or a colour, the number behind it.
    pub(super) fn exact_cast(&mut self, span: Span, value: &Value, to: Type) -> Checked<()> {
        let from = value.ty;
        let counted = matches!(from, Type::Bool | Type::Enum(_) | Type::Tile | Type::Color);
        let numbers = from.is_number() && (to.is_number() || to == Type::Tile);
        if !self.computing() || !(numbers || counted && to.is_int()) {
            return Ok(());
        }
        let Some(a) = value.known().map(i64::from) else {
            return Ok(());
        };
        let exact = match (from, to) {
            (Type::Fix, Type::Fix) => a,
            (Type::Fix, _) => a >> 16,
            (_, Type::Fix) => a << 16,
            _ => a,
        };
        let wrapped = match to {
            Type::Tile => i64::from(Ty::U16.wrap(exact)),
            _ => i64::from(to.mir().wrap(exact)),
        };
        if wrapped == exact {
            return Ok(());
        }
        let shown = self.cx.show(to);
        let message = format!("this value does not fit in `{shown}`");
        self.cx.error(span, message)
    }
}
