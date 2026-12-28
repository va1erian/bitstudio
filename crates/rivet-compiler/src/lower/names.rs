//! What an enum itself has, not one of its names: how many there are, a loop over them,
//! and the one at a position.

use rivet_mir::{CmpOp, Expr as Mir, LogicOp, Stmt, Ty};
use rivet_syntax::ast::{Block, Expr, ExprKind, Name};

use super::{Local, Lowerer, Value};
use crate::context::{Checked, Reported, Symbol};
use crate::fold;
use crate::types::Type;

impl<'a> Lowerer<'_, 'a> {
    /// The enum that an expression names, unless a variable hides it.
    pub(super) fn enum_of(&self, value: &Expr) -> Option<u16> {
        match &value.kind {
            ExprKind::Name(name) if self.find(name).is_none() => match self.cx.symbol(name) {
                Some(Symbol::Enum(id)) => Some(id),
                _ => None,
            },
            _ => None,
        }
    }

    /// `for name in Enum { .. }`: every name, in the order of the enum.
    pub(super) fn each(&mut self, name: &'a Name, of: &'a Name, body: &'a Block) -> Checked<()> {
        let id = match self.cx.symbol(&of.text) {
            Some(Symbol::Enum(id)) if self.find(&of.text).is_none() => id,
            None if self.cx.is_missing(&of.text, of.span) => {
                self.bind(&name.text, Local::Broken);
                self.loop_body(body);
                return Err(Reported);
            }
            _ => {
                let message = format!("`{}` is not an enum", of.text);
                let enums = self.cx.enums.iter().map(|info| info.name);
                let help = self.cx.meant(&of.text, enums).unwrap_or_else(|| {
                    "a loop visits a range such as `0..8`, or the names of an enum".into()
                });
                let result = self.cx.error_help(of.span, message, help);
                self.bind(&name.text, Local::Broken);
                self.loop_body(body);
                return result;
            }
        };
        let ty = Type::Enum(id);
        let last = self.cx.enums[usize::from(id)].members.len() as i32 - 1;
        let first = Mir::Const(0, ty.mir());
        // `<=` costs more than `<`, but 256 names have no number after the last.
        let (op, end) = match last {
            255.. => (CmpOp::Le, 255),
            _ => (CmpOp::Lt, last + 1),
        };
        self.count(name, ty, first, (op, Mir::Const(end, ty.mir())), body);
        Ok(())
    }

    /// `Enum.at(position, other)`: the name there, or `other` if there is none.
    pub(super) fn enum_method(&mut self, id: u16, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        let ty = Type::Enum(id);
        let [position, other] = args else {
            return self.not_a_method(ty, name, "it takes a position, and the name for all others");
        };
        if name.text != "at" {
            return self.not_a_method(ty, name, "an enum has `len()` and `at(position, other)`");
        }
        let values =
            self.operands(
                [(position, None), (other, Some(ty))],
                |l, (arg, want)| match want {
                    Some(ty) => l.typed(arg, ty),
                    None => l.position(arg),
                },
            )?;
        let [position, other] = <[Value; 2]>::try_from(values)
            .unwrap_or_else(|_| unreachable!("two operands have two values"));
        let position = self.save(position);
        let from = position.ty.mir();
        let position = position.one();
        let there = self.is_position(id, from, &position);
        let found = fold::cast(from, ty.mir(), position);
        Ok(match fold::constant(&there) {
            Some(0) => other,
            Some(_) => {
                // It is evaluated all the same.
                self.save(other);
                Value::new(ty, found)
            }
            None => {
                let result = self.local(ty.mir());
                self.out.push(Stmt::SetLocal(result, other.one()));
                let set = vec![Stmt::SetLocal(result, found)];
                self.out.push(Stmt::If(there, set, Vec::new()));
                Value::new(ty, Mir::Local(result))
            }
        })
    }

    fn not_a_method<T>(&mut self, ty: Type, name: &Name, help: &str) -> Checked<T> {
        let message = format!("`{}` has no `{}` like this", self.cx.show(ty), name.text);
        self.cx.error_help(name.span, message, help)
    }

    /// A whole number of any type.
    fn position(&mut self, value: &'a Expr) -> Checked<Value> {
        let found = self.expr(value, None)?;
        if found.ty.is_int() {
            return Ok(found);
        }
        let shown = self.cx.show(found.ty);
        let message = format!("a position is a whole number, not `{shown}`");
        self.cx.error(value.span, message)
    }

    /// Whether the enum has a name at `position`.
    fn is_position(&self, id: u16, from: Ty, position: &Mir) -> Mir {
        let count = self.cx.enums[usize::from(id)].members.len() as i32;
        let below = |ty, value| fold::compare(CmpOp::Lt, ty, value, Mir::Const(count, ty));
        if from == Ty::I32 {
            let zero = Mir::Const(0, from);
            let start = fold::compare(CmpOp::Ge, from, position.clone(), zero);
            return fold::logic(LogicOp::And, start, below(from, position.clone()));
        }
        // Without its sign, a negative number is a large one. 256 is no `u8`.
        below(Ty::U16, fold::cast(from, Ty::U16, position.clone()))
    }
}
