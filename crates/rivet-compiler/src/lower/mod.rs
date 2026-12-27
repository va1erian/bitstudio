//! Lowers functions: types are checked and MIR is built in the same pass.
//!
//! MIR expressions are pure, so whatever has an effect inside an expression
//! (a call, an `if` with statements) is emitted as statements before it. When
//! that happens after an earlier operand was lowered, the operand is first
//! saved in a local ([`Lowerer::keep`]), which preserves the order in which
//! things are written.

mod call;
mod control;
mod debug;
pub(crate) mod entity;
mod expr;
mod member;
mod operator;
mod place;
mod stmt;

use std::collections::HashMap;

use rivet_mir::{Expr as Mir, Func, LocalId, Stmt, Ty};
use rivet_syntax::ast::{Block, Expr, Name};
use rivet_syntax::{LineIndex, Span};

use self::control::Goal;
use crate::context::{Checked, Context, Reported};
use crate::debug::FunctionRecorder;
use crate::fold;
use crate::types::Type;

/// An expression with its type.
#[derive(Clone, Debug)]
pub struct Value {
    pub ty: Type,
    pub expr: Mir,
}

impl Value {
    fn new(ty: Type, expr: Mir) -> Value {
        Value { ty, expr }
    }

    fn constant(ty: Type, value: i32) -> Value {
        Value {
            ty,
            expr: Mir::Const(value, ty.mir()),
        }
    }

    fn unit() -> Value {
        Value::constant(Type::Unit, 0)
    }
}

/// What a name means inside a function.
#[derive(Clone, Copy)]
enum Local {
    Variable {
        id: LocalId,
        ty: Type,
        mutable: bool,
    },
    /// A component of the entity whose number is in `entity`.
    Component {
        entity: LocalId,
        component: usize,
        mutable: bool,
    },
    /// Declared by a statement that has an error.
    Broken,
}

/// A block of the source: its names, and the locals to reuse after it.
#[derive(Default)]
struct Scope<'a> {
    names: HashMap<&'a str, Local>,
    locals: Vec<LocalId>,
}

pub struct Lowerer<'c, 'a> {
    cx: &'c mut Context<'a>,
    lines: &'c [LineIndex],
    locals: Vec<Ty>,
    /// Locals of scopes that ended.
    free: Vec<LocalId>,
    scopes: Vec<Scope<'a>>,
    out: Vec<Stmt>,
    loops: u32,
    /// How many expressions were met that have been reported elsewhere: those the
    /// parser refused, and names without a value.
    refused: u32,
    ret: Type,
    /// Only in a debug compile.
    debug: Option<&'c mut FunctionRecorder>,
}

impl<'c, 'a> Lowerer<'c, 'a> {
    /// `lines` finds the lines of the program's files; without them, no line
    /// information is produced.
    pub fn new(cx: &'c mut Context<'a>, lines: &'c [LineIndex], ret: Type) -> Self {
        Lowerer {
            cx,
            lines,
            locals: Vec::new(),
            free: Vec::new(),
            scopes: vec![Scope::default()],
            out: Vec::new(),
            loops: 0,
            refused: 0,
            ret,
            debug: None,
        }
    }

    /// Lowers a function that does nothing unless `condition` holds.
    pub fn function(
        mut self,
        name: &str,
        params: &[(&'a Name, Type)],
        condition: Option<&'a Expr>,
        body: &'a Block,
    ) -> Func {
        self.distinct(params.iter().map(|(name, _)| *name));
        for (param, ty) in params {
            let id = LocalId(self.locals.len() as u16);
            self.locals.push(ty.mir());
            self.bind(
                &param.text,
                Local::Variable {
                    id,
                    ty: *ty,
                    mutable: false,
                },
            );
        }
        if let Some(condition) = condition {
            self.line(condition.span);
            let holds = self
                .typed(condition, Type::Bool)
                .unwrap_or(fold::bool(true));
            self.out
                .push(Stmt::If(holds, Vec::new(), vec![Stmt::Return(None)]));
        }
        if let Ok(value) = self.block(body, Goal::Want(Some(self.ret))) {
            self.finish(body, value);
        }
        Func {
            name: name.into(),
            params: params.len() as u16,
            locals: self.locals,
            ret: (self.ret != Type::Unit).then(|| self.ret.mir()),
            body: self.out,
        }
    }

    fn finish(&mut self, body: &Block, value: Value) {
        // A result type that does not exist was reported with the signature.
        let unknown = self.ret == Type::Never;
        if unknown || value.ty == Type::Never || self.ret == Type::Unit && value.ty == Type::Unit {
            return;
        }
        let end = Span {
            start: body.span.end.saturating_sub(1),
            ..body.span
        };
        let span = body.tail.as_ref().map_or(end, |tail| tail.span);
        if self.ret == Type::Unit {
            let shown = self.cx.show(value.ty);
            let message = format!("this function has no result, but its body gives `{shown}`");
            let _ = self
                .cx
                .error_help::<()>(span, message, "add `;`, or a type after `->`");
        } else if self.same(value.ty, self.ret, span).is_ok() {
            self.out.push(Stmt::Return(Some(value.expr)));
        }
    }

    fn bind(&mut self, name: &'a str, local: Local) {
        self.record_local(name, local);
        let scope = self.scopes.last_mut().expect("a function has a scope");
        scope.names.insert(name, local);
    }

    /// Reports the first name that is there twice.
    fn distinct(&mut self, names: impl IntoIterator<Item = &'a Name>) {
        let mut seen = std::collections::HashSet::new();
        if let Some(name) = names.into_iter().find(|name| !seen.insert(&name.text)) {
            let message = format!("`{}` is there twice", name.text);
            let _ = self.cx.error::<()>(name.span, message);
        }
    }

    fn find(&self, name: &str) -> Option<Local> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.names.get(name).copied())
    }

    /// Runs `body` in a scope of its own.
    fn scoped<T>(&mut self, body: impl FnOnce(&mut Self) -> T) -> T {
        self.scopes.push(Scope::default());
        if let Some(debug) = &mut self.debug {
            debug.enter();
        }
        let result = body(self);
        if let Some(debug) = &mut self.debug {
            debug.leave();
        }
        let scope = self.scopes.pop().expect("pushed above");
        self.free.extend(scope.locals);
        result
    }

    /// Lets the scope around the current one own the locals `value` reads, for
    /// a value that leaves its scope.
    fn hand_out(&mut self, value: &Value) {
        let depth = self.scopes.len();
        let [.., outer, inner] = &mut self.scopes[..] else {
            unreachable!("only {depth} scope");
        };
        inner.locals.retain(|id| {
            let read = fold::any(&value.expr, &mut |e| matches!(e, Mir::Local(l) if l == id));
            if read {
                outer.locals.push(*id);
            }
            !read
        });
    }

    /// Runs `body` with its statements going to a list of their own.
    fn collect<T>(&mut self, body: impl FnOnce(&mut Self) -> T) -> (Vec<Stmt>, T) {
        let outer = std::mem::take(&mut self.out);
        let result = body(self);
        (std::mem::replace(&mut self.out, outer), result)
    }

    /// A local that lives until the current scope ends.
    fn local(&mut self, ty: Ty) -> LocalId {
        let reusable = self
            .free
            .iter()
            .position(|id| self.locals[id.index()] == ty);
        let id = match reusable {
            Some(index) => self.free.swap_remove(index),
            None => return self.fresh_local(ty),
        };
        self.own(id)
    }

    /// A local that nothing has used before.
    fn fresh_local(&mut self, ty: Ty) -> LocalId {
        self.locals.push(ty);
        self.own(LocalId((self.locals.len() - 1) as u16))
    }

    /// Makes the current scope free `id` when it ends.
    fn own(&mut self, id: LocalId) -> LocalId {
        self.scopes
            .last_mut()
            .expect("a function has a scope")
            .locals
            .push(id);
        id
    }

    /// Saves `value` in a local, unless it is a constant.
    fn save(&mut self, value: Value) -> Value {
        if fold::constant(&value.expr).is_some() {
            return value;
        }
        let id = self.local(value.ty.mir());
        self.out.push(Stmt::SetLocal(id, value.expr));
        Value::new(value.ty, Mir::Local(id))
    }

    /// Saves `value` before statements that are already lowered. Those may use
    /// any local that is free again by now, so this takes a new one.
    fn save_early(&mut self, value: Value) -> Value {
        if fold::constant(&value.expr).is_some() {
            return value;
        }
        let id = self.fresh_local(value.ty.mir());
        self.out.push(Stmt::SetLocal(id, value.expr));
        Value::new(value.ty, Mir::Local(id))
    }

    /// Keeps the meaning `value` had when the statements ended at `mark`, now
    /// that others may have followed.
    fn keep(&mut self, mark: usize, value: Value) -> Value {
        if self.out.len() == mark {
            return value;
        }
        let after = self.out.split_off(mark);
        let saved = self.save_early(value);
        self.out.extend(after);
        saved
    }

    /// Lowers several operands from left to right.
    fn operands<T>(
        &mut self,
        items: impl IntoIterator<Item = T>,
        mut lower: impl FnMut(&mut Self, T) -> Checked<Value>,
    ) -> Checked<Vec<Value>> {
        let mut values: Vec<Value> = Vec::new();
        let mut failed = false;
        for item in items {
            let mark = self.out.len();
            match lower(self, item) {
                Ok(value) => {
                    if self.out.len() != mark {
                        let after = self.out.split_off(mark);
                        let before = std::mem::take(&mut values);
                        values = before.into_iter().map(|v| self.save_early(v)).collect();
                        self.out.extend(after);
                    }
                    values.push(value);
                }
                Err(Reported) => failed = true,
            }
        }
        if failed { Err(Reported) } else { Ok(values) }
    }

    /// Requires `found` to be `wanted`.
    fn same(&mut self, found: Type, wanted: Type, span: Span) -> Checked<()> {
        if found == wanted || found == Type::Never {
            return Ok(());
        }
        let (shown, expected) = (self.cx.show(found), self.cx.show(wanted));
        let message = format!("expected `{expected}`, found `{shown}`");
        if found.is_number() && wanted.is_number() {
            return self
                .cx
                .error_help(span, message, format!("convert it with `as {expected}`"));
        }
        self.cx.error(span, message)
    }

    /// Lowers an expression that must have the type `wanted`.
    fn typed(&mut self, expr: &'a Expr, wanted: Type) -> Checked<Mir> {
        let value = self.expr(expr, Some(wanted))?;
        self.same(value.ty, wanted, expr.span)?;
        Ok(value.expr)
    }
}

impl<'a> Context<'a> {
    /// Evaluates a constant expression whose type it tells itself, as the value
    /// of a `let` without a type does.
    pub fn eval_any(&mut self, expr: &'a Expr) -> Checked<(Type, i32)> {
        let value = Lowerer::new(self, &[], Type::Unit).expr(expr, None)?;
        match fold::constant(&value.expr) {
            Some(number) => Ok((value.ty, number)),
            None => self.error(expr.span, "this must be known when the program is compiled"),
        }
    }

    /// Evaluates a constant expression of type `ty`.
    pub fn eval(&mut self, expr: &'a Expr, ty: Type) -> Checked<i32> {
        let value = Lowerer::new(self, &[], Type::Unit).typed(expr, ty)?;
        match fold::constant(&value) {
            Some(value) => Ok(value),
            None => self.error(expr.span, "this must be known when the program is compiled"),
        }
    }
}
