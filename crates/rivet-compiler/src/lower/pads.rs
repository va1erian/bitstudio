//! What a program asks of the pads.

use rivet_mir::{BinOp, CmpOp, Ty};
use rivet_syntax::ast::Name;

use super::{Lowerer, Value};
use crate::builtins;
use crate::context::Checked;
use crate::fold;
use crate::space;
use crate::types::Type;

impl Lowerer<'_, '_> {
    /// `pad.stick`, of what is held and where the stick is.
    pub(super) fn stick(&mut self, held: &str, leaned: &str, name: &Name) -> Checked<Value> {
        let [held, leaned] = [held, leaned].map(|global| self.prelude_global(global, name));
        let id = self.prelude_function("__stick", name.span)?;
        self.call_with(name, id, vec![held?, leaned?], &[])
    }

    /// The button `name` of the variable with those that are held, or were just pressed.
    pub(super) fn button(&mut self, state: &str, name: &Name) -> Checked<Value> {
        let kind = self.cx.target.kind();
        let Some(bit) = builtins::button(kind, &name.text) else {
            if let Some(message) = space::missing(kind, "pad", &name.text) {
                return self.cx.error(name.span, message);
            }
            return self
                .cx
                .error(name.span, format!("a pad has no button `{}`", name.text));
        };
        let held = self.prelude_global(state, name)?.one();
        let bits = fold::binary(BinOp::And, Ty::U16, held, fold::u16(bit));
        Ok(Value::new(
            Type::Bool,
            fold::compare(CmpOp::Ne, Ty::U16, bits, fold::u16(0)),
        ))
    }
}
