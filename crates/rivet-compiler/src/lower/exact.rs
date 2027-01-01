//! What a computed array asks of its arithmetic: a formula that divides by zero, or whose
//! result does not fit, is a mistake and not a table of wrong numbers.
//!
//! The mistake is only noted where it is made, as both branches of an `if` are lowered and
//! one that is not taken does nothing.

use rivet_mir::{BinOp, Expr as Mir, Ty};
use rivet_syntax::Span;

use super::expr::outside;
use super::{Local, Lowerer, Value};
use crate::context::{Checked, Context};
use crate::fold;
use crate::types::Type;

/// Something that went wrong in working out an element.
#[derive(Debug)]
pub(super) struct Fault {
    span: Span,
    message: String,
    help: Option<&'static str>,
}

const DIVIDES_BY_ZERO: &str = "this divides by zero";

const WIDER: &str = "compute in a larger type, as in `(a as i32) * b`";

impl<'a> Context<'a> {
    pub(super) fn report_fault<T>(&mut self, fault: Fault) -> Checked<T> {
        match fault.help {
            Some(help) => self.error_help(fault.span, fault.message, help),
            None => self.error(fault.span, fault.message),
        }
    }
}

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

    /// Notes what is wrong at `span`, if it is the first.
    fn fault(&mut self, span: Span, message: impl Into<String>, help: Option<&'static str>) {
        let message = message.into();
        self.fault.get_or_insert(Fault {
            span,
            message,
            help,
        });
    }

    /// Reports a value that a call cannot take. In a computed array it is only noted, as
    /// the call may be in a branch that is not taken.
    pub(super) fn invalid(&mut self, span: Span, message: impl Into<String>) -> Checked<()> {
        if self.computing() {
            self.fault(span, message, None);
            return Ok(());
        }
        self.cx.error(span, message)
    }

    /// `a op b` on values of `ty`, checked where it has to be exact.
    pub(super) fn folded(&mut self, span: Span, op: BinOp, ty: Type, a: Mir, b: Mir) -> Mir {
        self.exact_binary(span, op, ty, &a, &b);
        fold::binary(op, ty.mir(), a, b)
    }

    /// Notes that an index has no element.
    pub(super) fn out_of_range(&mut self, span: Span, index: i32, len: u16) {
        self.fault(span, outside(index, len), None);
    }

    /// Runs `body` apart, so that what goes wrong in it counts only if it is used.
    pub(super) fn aside<T>(&mut self, body: impl FnOnce(&mut Self) -> T) -> (T, Option<Fault>) {
        let outer = self.fault.take();
        let result = body(self);
        (result, std::mem::replace(&mut self.fault, outer))
    }

    /// Keeps what went wrong in a part that turned out to be used.
    pub(super) fn used(&mut self, fault: Option<Fault>) {
        if self.fault.is_none() {
            self.fault = fault;
        }
    }

    /// Notes that the exact result of an operation at `span` is not one of `ty`.
    fn fits(&mut self, span: Span, exact: i64, ty: Type) {
        if i64::from(ty.mir().wrap(exact)) != exact {
            let shown = self.cx.show(ty);
            let message = format!("the result does not fit in `{shown}`");
            self.fault(span, message, Some(WIDER));
        }
    }

    /// Checks `a op b` on values of `ty`, where `op` is the operation of the machine.
    pub(super) fn exact_binary(&mut self, span: Span, op: BinOp, ty: Type, a: &Mir, b: &Mir) {
        let (Some(a), Some(b)) = (fold::constant(a), fold::constant(b)) else {
            return;
        };
        if !self.computing() {
            return;
        }
        let (a, b) = (i64::from(a), i64::from(b));
        let exact = match op {
            BinOp::Div | BinOp::Rem | BinOp::FixDiv if b == 0 => {
                return self.fault(span, DIVIDES_BY_ZERO, None);
            }
            BinOp::Add => a + b,
            BinOp::Sub => a - b,
            BinOp::Mul => a * b,
            BinOp::Div => a / b,
            BinOp::FixMul => (a * b) >> 16,
            BinOp::FixDiv => (a << 16) / b,
            _ => return,
        };
        self.fits(span, exact, ty);
    }

    /// Checks that `a << count` loses no bit.
    pub(super) fn exact_shift(&mut self, span: Span, op: BinOp, value: &Value, count: &Value) {
        let (Some(a), Some(count)) = (value.known(), count.known()) else {
            return;
        };
        if !self.computing() {
            return;
        }
        let bits = value.ty.mir().bytes() * 8;
        if count < 0 || count as u32 >= bits {
            let message = format!("a shift of this type goes from 0 to {}", bits - 1);
            self.fault(span, message, Some(WIDER));
        } else if op == BinOp::Shl {
            self.fits(span, i64::from(a) << count, value.ty);
        }
    }

    /// Checks that the opposite of `value` is one of its type.
    pub(super) fn exact_opposite(&mut self, span: Span, value: &Value) {
        if self.computing()
            && let Some(a) = value.known()
        {
            self.fits(span, -i64::from(a), value.ty);
        }
    }

    /// Checks that a number keeps its value, whole part for a `fix`, as a `to`.
    pub(super) fn exact_cast(&mut self, span: Span, value: &Value, to: Type) {
        if !self.computing() || !value.ty.is_number() || !(to.is_number() || to == Type::Tile) {
            return;
        }
        let Some(a) = value.known().map(i64::from) else {
            return;
        };
        let exact = match (value.ty, to) {
            (Type::Fix, Type::Fix) => a,
            (Type::Fix, _) => a >> 16,
            (_, Type::Fix) => a << 16,
            _ => a,
        };
        let wrapped = match to {
            Type::Tile => i64::from(Ty::U16.wrap(exact)),
            _ => i64::from(to.mir().wrap(exact)),
        };
        if wrapped != exact {
            let shown = self.cx.show(to);
            let message = format!("this value does not fit in `{shown}`");
            self.fault(span, message, None);
        }
    }
}
