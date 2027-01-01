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
mod named;
mod names;
mod operator;
mod pads;
mod place;
mod saved;
mod stmt;
mod testing;
mod vector;
mod whole;

use std::collections::HashMap;

use rivet_mir::{Expr as Mir, Func, LocalId, Stmt, Ty};
use rivet_syntax::ast::{Block, Expr, Name};
use rivet_syntax::{LineIndex, Span};

use self::control::Goal;
use crate::context::{Checked, Context, Reported};
use crate::debug::FunctionRecorder;
use crate::fold;
use crate::parts::Parts;
use crate::types::Type;

/// An expression with its type.
#[derive(Clone, Debug)]
pub struct Value {
    pub ty: Type,
    pub parts: Parts<Mir>,
}

impl Value {
    /// A value that is one number.
    fn new(ty: Type, expr: Mir) -> Value {
        let parts = Parts::One(expr);
        Value { ty, parts }
    }

    fn vec(parts: [Mir; 3]) -> Value {
        Value {
            ty: Type::Vec,
            parts: Parts::Three(parts),
        }
    }

    pub fn constant(ty: Type, value: i32) -> Value {
        Value::new(ty, Mir::Const(value, ty.mir()))
    }

    fn known_parts(ty: Type, parts: Parts<i32>) -> Value {
        let parts = parts.map(|part| Mir::Const(part, ty.mir()));
        Value { ty, parts }
    }

    /// The expression of a value whose type is known not to be `vec`.
    fn one(self) -> Mir {
        self.parts.one()
    }

    /// Whether `test` holds for something in it.
    fn any(&self, mut test: impl FnMut(&Mir) -> bool) -> bool {
        let mut parts = self.parts.as_ref().into_iter();
        parts.any(|part| fold::any(part, &mut test))
    }

    /// The number that such a value is, if that is known.
    fn known(&self) -> Option<i32> {
        fold::constant(self.parts.as_ref().one())
    }

    fn unit() -> Value {
        Value::constant(Type::Unit, 0)
    }
}

/// The most locals of a function, whose numbers have 16 bits.
const MAX_LOCALS: usize = 65535;

/// What a name means inside a function.
#[derive(Clone, Copy)]
enum Local {
    Variable {
        id: Parts<LocalId>,
        ty: Type,
        mutable: bool,
    },
    /// A component of the entity whose number is in `entity`.
    Component {
        entity: LocalId,
        component: usize,
        mutable: bool,
    },
    /// A struct, by its place in `structs`.
    Struct {
        strct: usize,
        at: usize,
        mutable: bool,
    },
    /// Declared by a statement that has an error.
    Broken,
}

/// A block of the source: its names, and the locals to reuse after it.
#[derive(Default)]
struct Scope<'a> {
    /// Each with the position of a `let` that declares it.
    names: HashMap<&'a str, (Local, Option<Span>)>,
    locals: Vec<LocalId>,
}

pub struct Lowerer<'c, 'a> {
    cx: &'c mut Context<'a>,
    lines: &'c [LineIndex],
    locals: Vec<Ty>,
    /// Locals of scopes that ended.
    free: Vec<LocalId>,
    scopes: Vec<Scope<'a>>,
    /// The locals for the fields of each variable that is a struct.
    structs: Vec<Vec<Parts<LocalId>>>,
    /// Whether there were too many locals, which was reported.
    is_full: bool,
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
            structs: Vec::new(),
            is_full: false,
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
            let id = Parts::of(*ty, || {
                self.locals.push(ty.mir());
                LocalId((self.locals.len() - 1) as u16)
            });
            self.bind(
                &param.text,
                Local::Variable {
                    id,
                    ty: *ty,
                    mutable: false,
                },
            );
        }
        let params = self.locals.len() as u16;
        if let Some(condition) = condition {
            self.line(condition.span);
            let holds = self
                .number(condition, Type::Bool)
                .unwrap_or(fold::bool(true));
            self.out
                .push(Stmt::If(holds, Vec::new(), vec![Stmt::Return(None)]));
        }
        if let Ok(value) = self.block(body, Goal::Want(Some(self.ret))) {
            self.finish(body, value);
        }
        if self.room_for_locals(0, body.span).is_err() {
            // The numbers of the last ones are those of others.
            self.out.clear();
            self.locals.truncate(params.into());
        }
        Func {
            name: name.into(),
            params,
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
            self.give(value);
        }
    }

    fn bind(&mut self, name: &'a str, local: Local) {
        self.record_local(name, local);
        let scope = self.scopes.last_mut().expect("a function has a scope");
        scope.names.insert(name, (local, None));
    }

    /// Binds the name of a `let`, which something should use.
    fn bind_let(&mut self, name: &'a Name, local: Local) {
        self.cx.uses.declare(name.span);
        self.record_local(&name.text, local);
        let scope = self.scopes.last_mut().expect("a function has a scope");
        scope.names.insert(&name.text, (local, Some(name.span)));
    }

    /// Reports the first name that is there twice.
    fn distinct(&mut self, names: impl IntoIterator<Item = &'a Name>) {
        let mut seen = std::collections::HashSet::new();
        if let Some(name) = names.into_iter().find(|name| !seen.insert(&name.text)) {
            let message = format!("`{}` is there twice", name.text);
            let _ = self.cx.error::<()>(name.span, message);
        }
    }

    /// What `name` means here, if it is the function's own. Who asks uses it.
    fn find(&self, name: &str) -> Option<Local> {
        let mut scopes = self.scopes.iter().rev();
        let (local, declared) = scopes.find_map(|scope| scope.names.get(name))?;
        if let Some(at) = declared {
            self.cx.uses.variable(*at);
        }
        Some(*local)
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
            let read = value.any(|e| matches!(e, Mir::Local(l) if l == id));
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

    /// Requires room for `count` more locals of the function, of which something is at `span`.
    fn room_for_locals(&mut self, count: usize, span: Span) -> Checked<()> {
        if self.locals.len() + count <= MAX_LOCALS && !self.is_full {
            return Ok(());
        }
        if std::mem::replace(&mut self.is_full, true) {
            return Err(Reported);
        }
        let message = format!(
            "a function has at most {MAX_LOCALS} variables, the fields of structs included"
        );
        self.cx.error(span, message)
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
        self.saved(value, Self::local)
    }

    /// Saves the parts of `value` that are not constant in locals that `find` gives.
    fn saved(&mut self, value: Value, find: fn(&mut Self, Ty) -> LocalId) -> Value {
        let ty = value.ty;
        let parts = value.parts.map(|part| {
            if fold::constant(&part).is_some() {
                return part;
            }
            let id = find(self, ty.mir());
            self.out.push(Stmt::SetLocal(id, part));
            Mir::Local(id)
        });
        Value { ty, parts }
    }

    /// Saves `value` before statements that are already lowered. Those may use
    /// any local that is free again by now, so this takes a new one.
    fn save_early(&mut self, value: Value) -> Value {
        self.saved(value, Self::fresh_local)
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
        self.operand_lists(items, |l, item| lower(l, item).map(|value| vec![value]))
    }

    /// The same where each of them has any number of values.
    fn operand_lists<T>(
        &mut self,
        items: impl IntoIterator<Item = T>,
        mut lower: impl FnMut(&mut Self, T) -> Checked<Vec<Value>>,
    ) -> Checked<Vec<Value>> {
        let mut values: Vec<Value> = Vec::new();
        let mut failed = false;
        for item in items {
            let mark = self.out.len();
            match lower(self, item) {
                Ok(found) => {
                    if self.out.len() != mark {
                        let after = self.out.split_off(mark);
                        let before = std::mem::take(&mut values);
                        values = before.into_iter().map(|v| self.save_early(v)).collect();
                        self.out.extend(after);
                    }
                    values.extend(found);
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
    fn typed(&mut self, expr: &'a Expr, wanted: Type) -> Checked<Value> {
        let mut value = self.expr(expr, Some(wanted))?;
        if wanted == Type::Sheet && value.ty == Type::Tile {
            value = self.cx.listed(expr, value);
        }
        self.same(value.ty, wanted, expr.span)?;
        if value.ty == Type::Never {
            // What comes after it is never run, but wants as many parts.
            let nothing = || Mir::Const(0, Type::Never.mir());
            let parts = Parts::of(wanted, nothing);
            return Ok(Value { ty: wanted, parts });
        }
        Ok(value)
    }

    /// The same for a type that is known not to be `vec`.
    fn number(&mut self, expr: &'a Expr, wanted: Type) -> Checked<Mir> {
        self.typed(expr, wanted).map(Value::one)
    }
}

impl<'a> Context<'a> {
    /// Evaluates a constant expression whose type it tells itself, as the value
    /// of a `let` without a type does.
    pub fn eval_any(&mut self, expr: &'a Expr) -> Checked<(Type, Parts<i32>)> {
        let value = Lowerer::new(self, &[], Type::Unit).expr(expr, None)?;
        Ok((value.ty, self.known(expr.span, &value)?))
    }

    /// Evaluates a constant expression of type `ty`.
    pub fn eval_parts(&mut self, expr: &'a Expr, ty: Type) -> Checked<Parts<i32>> {
        let value = Lowerer::new(self, &[], Type::Unit).typed(expr, ty)?;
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
        let value = Lowerer::new(self, &[], Type::Unit).script_call(call, name, args)?;
        self.known(call.span, &value)
    }

    fn known(&mut self, span: Span, value: &Value) -> Checked<Parts<i32>> {
        let parts = value.parts.as_ref().map(fold::constant);
        if parts.into_iter().all(|part| part.is_some()) {
            return Ok(parts.map(Option::unwrap_or_default));
        }
        self.error(span, "this must be known when the program is compiled")
    }
}
