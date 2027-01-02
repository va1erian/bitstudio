//! `vec`: three `fix` that go together. What is done with one is done with each of its
//! numbers here; what needs a loop or a root is in `prelude/space/vectors.rv`.

use rivet_mir::{BinOp, CmpOp, Expr as Mir, LogicOp, Stmt, Ty, UnOp};
use rivet_syntax::Span;
use rivet_syntax::ast::{Binary, Expr, Name};

use super::{Lowerer, Value};
use crate::context::{Checked, Symbol};
use crate::fold;
use crate::parts::{AXES, Parts};
use crate::types::Type;

/// Where a function leaves `y` and `z` of a `vec` that it gives, as it can only give one
/// number. Whoever called it takes them at once, and nothing in Rivet calls itself.
const RESULT: [&str; 2] = ["__result_y", "__result_z"];

/// The three of `parts`, if each of them is all right.
fn all(parts: Parts<Checked<Mir>>) -> Checked<Parts<Mir>> {
    if let Some(reported) = parts
        .as_ref()
        .into_iter()
        .find_map(|part| part.as_ref().err())
    {
        return Err(*reported);
    }
    Ok(parts.map(|part| part.unwrap_or_else(|_| unreachable!("none was wrong"))))
}

/// Which of the three `name` is.
pub(super) fn axis(name: &Name) -> Option<usize> {
    AXES.iter().position(|axis| *axis == name.text)
}

/// The type that whole numbers become on the right of `left op`.
pub(super) fn beside(left: Type, op: Binary) -> Type {
    match left {
        Type::Tile => Type::U16,
        Type::Vec if op == Binary::Mul => Type::Fix,
        _ => left,
    }
}

impl<'a> Lowerer<'_, 'a> {
    /// `vec(x, y, z)`
    pub(super) fn vec(&mut self, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        let fix = [Type::Fix; 3];
        let values = self.arguments(name.span, &name.text, &fix, args)?;
        let mut parts = values.into_iter().map(Value::one);
        let mut next = || parts.next().expect("`arguments` counted them");
        Ok(Value::vec([next(), next(), next()]))
    }

    /// `value.x` and so on.
    pub(super) fn vec_field(&mut self, value: Parts<Mir>, name: &Name) -> Checked<Value> {
        match (axis(name), value) {
            (Some(axis), Parts::Three([x, y, z])) => {
                let part = [x, y, z].into_iter().nth(axis);
                Ok(Value::new(Type::Fix, part.expect("there are three")))
            }
            _ => {
                let message = format!("`vec` has no field `{}`", name.text);
                self.cx.error_help(name.span, message, "it has x, y, z")
            }
        }
    }

    /// `a op b`, where one of them is a `vec`.
    pub(super) fn vec_arithmetic(
        &mut self,
        span: Span,
        op: BinOp,
        a: Value,
        b: Value,
    ) -> Checked<Value> {
        if b.ty == Type::Never {
            return Ok(b);
        }
        match (op, a.ty, b.ty) {
            (BinOp::Add | BinOp::Sub, Type::Vec, _) => {
                self.same(b.ty, Type::Vec, span)?;
                let parts = a.parts.zip(b.parts);
                let parts = parts.map(|(a, b)| self.folded(span, op, Type::Fix, a, b));
                let parts = all(parts)?;
                Ok(Value { ty: a.ty, parts })
            }
            (BinOp::Mul, Type::Vec, Type::Fix) => {
                // It is there three times, and worked out once.
                let factor = self.save(b).one();
                let parts = a
                    .parts
                    .map(|part| self.folded(span, BinOp::FixMul, Type::Fix, part, factor.clone()));
                let parts = all(parts)?;
                Ok(Value { ty: a.ty, parts })
            }
            (BinOp::Mul, Type::Fix, Type::Vec) => {
                let message = "a `vec` is multiplied from the left";
                self.cx.error_help(span, message, "write `v * 2.0`")
            }
            _ => {
                let message = "this operator does not apply to `vec`";
                let help = "it has `v + w`, `v - w` and `v * 2.0`";
                self.cx.error_help(span, message, help)
            }
        }
    }

    pub(super) fn vec_opposite(&mut self, span: Span, value: Value) -> Checked<Value> {
        let parts = value.parts.map(|part| {
            let number = Value::new(Type::Fix, part.clone());
            self.exact_opposite(span, &number)?;
            Ok(fold::unary(UnOp::Neg, Ty::I32, part))
        });
        let parts = all(parts)?;
        Ok(Value {
            ty: value.ty,
            parts,
        })
    }

    /// `a == b` or `a != b`.
    pub(super) fn vec_compare(op: CmpOp, a: Value, b: Value) -> Value {
        let (all, start) = match op {
            CmpOp::Eq => (LogicOp::And, true),
            _ => (LogicOp::Or, false),
        };
        let parts = a.parts.zip(b.parts).into_iter();
        let test = parts.fold(fold::bool(start), |test, (a, b)| {
            fold::logic(all, test, fold::compare(op, Ty::I32, a, b))
        });
        Value::new(Type::Bool, test)
    }

    /// The function of the prelude behind a method of a `vec`.
    pub(super) fn vec_method(name: &Name) -> Option<&'static str> {
        Some(match name.text.as_str() {
            "dot" => "__vec_dot",
            "cross" => "__vec_cross",
            "length" => "__vec_length",
            "normal" => "__vec_normal",
            "yaw" => "__vec_yaw",
            "pitch" => "__vec_pitch",
            "turned" => "__vec_turned",
            _ => return None,
        })
    }

    /// Ends the function with its result.
    pub(super) fn give(&mut self, value: Value) {
        let result = match value.parts {
            Parts::One(part) => part,
            Parts::Three([x, y, z]) => {
                for (name, part) in RESULT.into_iter().zip([y, z]) {
                    if let Some(Symbol::Global(_, Parts::One(id), None)) = self.cx.symbol(name) {
                        self.out.push(Stmt::SetGlobal(id, part));
                    }
                }
                x
            }
        };
        self.out.push(Stmt::Return(Some(result)));
    }

    /// The `vec` that a function has just given, of which `x` is in a local.
    pub(super) fn given(&mut self, x: Mir, span: Span) -> Checked<Value> {
        let mut parts = [x, fold::u16(0), fold::u16(0)];
        for (name, part) in RESULT.into_iter().zip(&mut parts[1..]) {
            let Some(Symbol::Global(_, Parts::One(id), None)) = self.cx.symbol(name) else {
                // Constants are worked out before there are variables.
                let message = "this must be known when the program is compiled";
                return self.cx.error(span, message);
            };
            *part = self.save(Value::new(Type::Fix, Mir::Global(id))).one();
        }
        Ok(Value::vec(parts))
    }
}
