//! The words of tests, which only their files have.

use rivet_mir::{Expr as Mir, HalOp, Kind, Stmt, Ty};
use rivet_syntax::ast::{Binary, Expr, ExprKind, Name};

use super::{Lowerer, Value};
use crate::builtins;
use crate::context::Checked;
use crate::fold;
use crate::testing::Expected;
use crate::types::Type;

impl<'a> Lowerer<'_, 'a> {
    /// Lowers a call of a word of tests, if this is one in a file of tests. A function of
    /// the game with such a name is hidden there.
    pub(super) fn test_word(&mut self, name: &Name, args: &'a [Expr]) -> Option<Checked<Value>> {
        if !self.cx.is_test(name.span) {
            return None;
        }
        Some(match name.text.as_str() {
            "expect" => self.expect(name, args),
            "wait" => self.test_wait(name, args),
            "press" => self.buttons("__test_press", name, args),
            "hold" => self.buttons("__test_hold", name, args),
            "mash" => self.buttons("__test_mash", name, args),
            "release" => self.buttons("__test_release", name, args),
            "shot" => self.shot(name, args),
            _ => return None,
        })
    }

    fn test_wait(&mut self, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        let values = self.arguments(name.span, &name.text, &[Type::U16], args)?;
        let args = values.into_iter().map(Value::one).collect();
        self.call_prelude("__test_wait", name.span, args)
    }

    fn shot(&mut self, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        let values = self.arguments(name.span, &name.text, &[Type::I16; 2], args)?;
        let args = values.into_iter().map(Value::one).collect();
        self.call_prelude("__test_shot", name.span, args)
    }

    /// Calls `function` with the buttons of each pad that `args` name.
    fn buttons(&mut self, function: &str, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        let kind = self.cx.target.kind();
        if args.is_empty() {
            let message = format!("`{}` takes buttons: {}", name.text, choice(kind));
            return self.cx.error(name.span, message);
        }
        let mut pads = [0; 2];
        for arg in args {
            let Some((pad, bit)) = button(kind, arg) else {
                let message = format!("expected a button: {}", choice(kind));
                return self.cx.error(arg.span, message);
            };
            pads[pad] |= bit;
        }
        self.call_prelude(function, name.span, pads.map(fold::u16).to_vec())
    }

    fn expect(&mut self, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        let [what] = args else {
            let message = format!("`expect` takes one condition, not {}", args.len());
            return self.cx.error(name.span, message);
        };
        self.holds(what).map(|()| Value::unit())
    }

    /// Ends the test unless `what` holds. Of conditions joined with `&&`, each is one of its
    /// own, so that the message is about the one that does not hold.
    fn holds(&mut self, what: &'a Expr) -> Checked<()> {
        if let ExprKind::Binary(Binary::And, a, b) = &what.kind {
            let first = self.holds(a);
            return self.holds(b).and(first);
        }
        let (sides, holds) = match self.sides(what)? {
            Some((sides, holds)) => (sides.to_vec(), holds),
            None => (Vec::new(), self.number(what, Type::Bool)?),
        };
        let types: Vec<Type> = sides.iter().map(|side| side.ty).collect();
        let check = self.cx.expected(Expected::new(what, &types))?;
        // What is compared has no effects, so it can be computed again to show it.
        let mut fails = Vec::new();
        for side in sides {
            let ty = side.ty.mir();
            for part in side.parts {
                let value = fold::cast(ty, Ty::I32, part);
                fails.push(Stmt::Hal(None, HalOp::TestValue, vec![value]));
            }
        }
        let check = Mir::Const(check.into(), Ty::U16);
        fails.push(Stmt::Hal(None, HalOp::TestFail, vec![check]));
        self.out.push(Stmt::If(holds, Vec::new(), fails));
        Ok(())
    }
}

/// How the message about something else than a button goes on.
fn choice(kind: Kind) -> String {
    let names: Vec<String> = builtins::buttons(kind)
        .iter()
        .map(|name| format!("`{name}`"))
        .collect();
    let (last, others) = names.split_last().expect("a pad has buttons");
    let others = others.join(", ");
    format!("{others} or {last}, or one of the second pad, such as `pad2.a`")
}

/// The pad that has the button `expr` names, and its bit.
fn button(kind: Kind, expr: &Expr) -> Option<(usize, u16)> {
    match &expr.kind {
        ExprKind::Name(name) => Some((0, builtins::button(kind, name)?)),
        ExprKind::Field(pad, name) => match &pad.kind {
            ExprKind::Name(pad) if pad == "pad2" => Some((1, builtins::button(kind, &name.text)?)),
            _ => None,
        },
        _ => None,
    }
}
