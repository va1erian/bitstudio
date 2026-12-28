//! `save.keep`, `save.load` and `save.kept`, which are about all that is marked `@saved`, and
//! `save.peek`, which is about one such value.

use rivet_mir::{BinOp, Expr as Mir, Stmt, Ty};
use rivet_syntax::ast::{Expr, Name};

use super::{Lowerer, Value};
use crate::context::Checked;
use crate::fold;
use crate::saved::Form;
use crate::types::Type;

impl<'a> Lowerer<'_, 'a> {
    /// What `save.name(args)` gives if it is `peek`. The others need something to be marked.
    pub(super) fn saved_method(&mut self, name: &Name, args: &'a [Expr]) -> Checked<Option<Value>> {
        if !matches!(name.text.as_str(), "keep" | "load" | "kept" | "peek") {
            return Ok(None);
        }
        if !self.cx.saving.is_used {
            let message = "nothing is marked to be saved";
            let help = "write `@saved` before a variable or the field of a struct";
            return self.cx.error_help(name.span, message, help);
        }
        match (name.text.as_str(), args) {
            ("peek", [value]) => self.peek(name, value).map(Some),
            ("peek", _) => {
                let message = format!("`peek` takes 1 values, not {}", args.len());
                self.cx.error(name.span, message)
            }
            _ => Ok(None),
        }
    }

    /// `save.peek(value)`: what a marked value is in the game that `save.kept` found.
    fn peek(&mut self, name: &Name, value: &'a Expr) -> Checked<Value> {
        let (global, index) = self.kept_place(value)?;
        let mut values = self.cx.saving.values.iter();
        let Some(at) = values.position(|kept| kept.global == global) else {
            let message = "this is not marked `@saved`, so no saved game has it";
            return self.cx.error(value.span, message);
        };
        // The place needs it, and so does the value that it has now.
        let index = index.map(|index| self.save(Value::new(Type::U16, index)).one());
        let now = match &index {
            Some(index) => Mir::Elem(global, Box::new(index.clone())),
            None => Mir::Global(global),
        };
        let kept = &self.cx.saving.values[at];
        let (ty, form, first, mut args) = (kept.ty, kept.form, kept.at, kept.args(now));
        // Bits for a flag, and bytes for the others.
        let (first, size) = match form {
            Form::Flag => (first, 1),
            _ => (first / 8, form.bits() / 8),
        };
        let mut place = fold::u16(first as u16);
        if let Some(index) = index {
            let size = fold::u16(size as u16);
            let along = fold::binary(BinOp::Mul, Ty::U16, index, size);
            place = fold::binary(BinOp::Add, Ty::U16, place, along);
        }
        let (mut function, wide) = form.function();
        if form == Form::Flag {
            function = "__saved_flag_at";
            args.insert(0, place);
        } else {
            let seek = self.prelude_function("__saved_seek", name.span)?;
            let seek = self.cx.functions[seek].id;
            self.out.push(Stmt::Call(None, seek, vec![place]));
        }
        let found = self.call_prelude(function, name.span, args)?;
        Ok(Value::new(ty, fold::cast(wide, ty.mir(), found.one())))
    }
}
