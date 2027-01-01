//! What the numbers in a look come to, as far as one can tell without running the program.

use rivet_syntax::ast::{Binary, Computed, Entry, Expr, ExprKind, Unary};

use super::Catalog;
use super::looks::Asset;

/// How many steps finding out one number may take, as constants may name each
/// other in circles. Each may take a call of its own, and a window's thread has a
/// stack of 1 MB on Windows.
pub(super) const STEPS: u32 = 400;

/// 1.0 in a [`Value::Fix`].
pub(super) const ONE: i64 = 0x1_0000;

/// What an expression of a look comes to.
pub(super) enum Value<'a> {
    Number(i64),
    /// A number with a fraction, in 1/65536.
    Fix(i64),
    Asset(&'a Asset),
    List(&'a [Expr]),
    /// An array that is a formula of its index.
    Computed(&'a Computed),
    /// The values for the names of an enum, and all its names.
    Table(&'a [Entry], &'a [String]),
}

/// What names mean in an expression, before the constants.
pub(super) type Locals<'a> = [(&'a str, Local<'a>)];

pub(super) enum Local<'a> {
    Number(i64),
    Value(&'a Expr),
}

impl Catalog {
    pub(super) fn number(&self, value: &Expr, locals: &Locals<'_>, steps: &mut u32) -> Option<i64> {
        match self.value(value, locals, steps)? {
            Value::Number(number) => Some(number),
            _ => None,
        }
    }

    pub(super) fn value<'a>(
        &'a self,
        value: &'a Expr,
        locals: &'a Locals<'a>,
        steps: &mut u32,
    ) -> Option<Value<'a>> {
        *steps = steps.checked_sub(1)?;
        Some(match &value.kind {
            ExprKind::Int(number) => Value::Number(*number),
            ExprKind::Bool(yes) => Value::Number((*yes).into()),
            ExprKind::Fix(parts) => Value::Fix((*parts).into()),
            ExprKind::Cast(inner, ty) => {
                match (self.value(inner, locals, steps)?, ty.name.text == "fix") {
                    (Value::Number(number), true) => Value::Fix(number.checked_mul(ONE)?),
                    (Value::Fix(parts), false) => Value::Number(parts >> 16),
                    (value, _) => value,
                }
            }
            ExprKind::Path(of, name) => {
                let mut names = self.enums.get(&of.text)?.iter();
                Value::Number(names.position(|known| *known == name.text)? as i64)
            }
            ExprKind::Array(items) => Value::List(items),
            ExprKind::Computed(computed) => Value::Computed(computed),
            ExprKind::Unary(Unary::Neg, inner) => match self.value(inner, locals, steps)? {
                Value::Number(number) => Value::Number(number.checked_neg()?),
                Value::Fix(parts) => Value::Fix(parts.checked_neg()?),
                _ => return None,
            },
            ExprKind::Binary(op, a, b) => {
                let a = self.value(a, locals, steps)?;
                match (a, self.value(b, locals, steps)?) {
                    (Value::Number(a), Value::Number(b)) => Value::Number(compute(*op, a, b)?),
                    (Value::Fix(a), Value::Fix(b)) => Value::Fix(compute_fix(*op, a, b)?),
                    _ => return None,
                }
            }
            ExprKind::Index(list, at) => {
                let at = usize::try_from(self.number(at, locals, steps)?).ok()?;
                let item = match self.value(list, locals, steps)? {
                    Value::List(items) => items.get(at)?,
                    Value::Table(entries, names) => value_for(entries, names.get(at)?)?,
                    Value::Computed(computed) => return self.computed(computed, at, steps),
                    _ => return None,
                };
                self.value(item, &[], steps)?
            }
            ExprKind::Name(name) => {
                match locals.iter().find(|(known, _)| known == name) {
                    Some((_, Local::Number(number))) => Value::Number(*number),
                    // What a map or a declaration gives knows no parameters.
                    Some((_, Local::Value(value))) => self.value(value, &[], steps)?,
                    None => match self.assets.get(name) {
                        Some(asset) => Value::Asset(asset),
                        None => self.constant(name, steps)?,
                    },
                }
            }
            _ => return None,
        })
    }

    /// The number at `at` of a computed array, where its formula is one of those that
    /// can be followed here: no `let`, and only what is above.
    fn computed(&self, array: &Computed, at: usize, steps: &mut u32) -> Option<Value<'_>> {
        if !array.body.stmts.is_empty() {
            return None;
        }
        let first = self.number(&array.from, &[], steps)?;
        let index = first.checked_add(at.try_into().ok()?)?;
        let end = self.number(&array.to, &[], steps)?;
        if index > end || index == end && !array.inclusive {
            return None;
        }
        let name = array.name.text.as_str();
        let locals = [(name, Local::Number(index))];
        match self.value(array.body.tail.as_deref()?, &locals, steps)? {
            Value::Number(number) => Some(Value::Number(number)),
            Value::Fix(parts) => Some(Value::Fix(parts)),
            _ => None,
        }
    }

    fn constant(&self, name: &str, steps: &mut u32) -> Option<Value<'_>> {
        let value = self.constants.get(name)?;
        if let ExprKind::Table(entries) = &value.kind {
            let names = self.enums.get(self.counted.get(name)?)?;
            return Some(Value::Table(entries, names));
        }
        self.value(value, &[], steps)
    }
}

/// The value for `name`. A `_` has all that are not written.
fn value_for<'a>(entries: &'a [Entry], name: &str) -> Option<&'a Expr> {
    let mut entries = entries.iter();
    let entry = entries.find(|e| e.names.is_empty() || e.names.iter().any(|n| n.text == name))?;
    Some(&entry.value)
}

fn compute(op: Binary, a: i64, b: i64) -> Option<i64> {
    match op {
        Binary::Add => a.checked_add(b),
        Binary::Sub => a.checked_sub(b),
        Binary::Mul => a.checked_mul(b),
        Binary::Div => a.checked_div(b),
        Binary::Rem => a.checked_rem(b),
        _ => None,
    }
}

/// The same for numbers in 1/65536.
fn compute_fix(op: Binary, a: i64, b: i64) -> Option<i64> {
    match op {
        Binary::Mul => Some(a.checked_mul(b)? >> 16),
        Binary::Div => a.checked_mul(ONE)?.checked_div(b),
        _ => compute(op, a, b),
    }
}
