//! Values that have to be known when the program is compiled.

use rivet_syntax::Span;
use rivet_syntax::ast::{Expr, Name};

use super::{Lowerer, Value};
use crate::context::{Checked, Context};
use crate::fold;
use crate::parts::Parts;
use crate::types::Type;

const NOT_KNOWN: &str = "this must be known when the program is compiled";

impl<'a> Context<'a> {
    /// Evaluates a constant expression whose type it tells itself, as the value
    /// of a `let` without a type does.
    pub fn eval_any(&mut self, expr: &'a Expr) -> Checked<(Type, Parts<i32>)> {
        let value = self.lowered(expr.span, |l| l.expr(expr, None))?;
        Ok((value.ty, self.known(expr.span, &value)?))
    }

    /// Evaluates a constant expression of type `ty`.
    pub fn eval_parts(&mut self, expr: &'a Expr, ty: Type) -> Checked<Parts<i32>> {
        let value = self.lowered(expr.span, |l| l.typed(expr, ty))?;
        self.known(expr.span, &value)
    }

    /// The same for a type that is known not to be `vec`.
    pub fn eval(&mut self, expr: &'a Expr, ty: Type) -> Checked<i32> {
        self.eval_parts(expr, ty).map(Parts::one)
    }

    /// The `script` that makes this call.
    pub fn eval_script(
        &mut self,
        call: &'a Expr,
        name: &Name,
        args: &'a [Expr],
    ) -> Checked<Parts<i32>> {
        let value = self.lowered(call.span, |l| l.script_call(call, name, args))?;
        self.known(call.span, &value)
    }

    /// The first and the last value of the range of a computed array, which the rule of
    /// `for` loops types.
    pub fn eval_range(&mut self, from: &'a Expr, to: &'a Expr) -> Checked<(Type, i32, i32)> {
        let (ty, first, last) = self.lowered(from.span.to(to.span), |l| l.range(from, to))?;
        match (fold::constant(&first), fold::constant(&last)) {
            (Some(first), Some(last)) => Ok((ty, first, last)),
            _ => self.error(from.span.to(to.span), NOT_KNOWN),
        }
    }

    /// Lowers what is to be worked out now, and reports what went wrong in doing so.
    fn lowered<T>(
        &mut self,
        span: Span,
        lower: impl FnOnce(&mut Lowerer<'_, 'a>) -> Checked<T>,
    ) -> Checked<T> {
        let mut lowerer = Lowerer::new(self, &[], Type::Unit);
        let value = lower(&mut lowerer);
        // A computed array has no machine to run statements, such as a `return`.
        let runs = lowerer.computing() && !lowerer.out.is_empty();
        match lowerer.fault.take() {
            Some(fault) => self.report_fault(fault),
            None if runs && value.is_ok() => self.error(span, NOT_KNOWN),
            None => value,
        }
    }

    pub(super) fn known(&mut self, span: Span, value: &Value) -> Checked<Parts<i32>> {
        let parts = value.parts.as_ref().map(fold::constant);
        if parts.into_iter().all(|part| part.is_some()) {
            return Ok(parts.map(Option::unwrap_or_default));
        }
        self.error(span, NOT_KNOWN)
    }
}
