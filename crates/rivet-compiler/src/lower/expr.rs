//! Expressions.

use rivet_mir::Expr as Mir;
use rivet_syntax::Span;
use rivet_syntax::ast::{Expr, ExprKind, Name, TypeRef};

use super::call::START_IS_NOT_YOURS;
use super::control::Goal;
use super::{Local, Lowerer, Value};
use crate::builtins;
use crate::context::{Checked, Reported, Symbol};
use crate::fold;
use crate::nearest::Wanted;
use crate::tables::Size;
use crate::types::{NO_ENTITY, ONE, Type};

impl<'a> Lowerer<'_, 'a> {
    /// Lowers an expression. `want` only decides what whole numbers become;
    /// the caller checks the resulting type.
    pub(super) fn expr(&mut self, expr: &'a Expr, want: Option<Type>) -> Checked<Value> {
        let span = expr.span;
        if self.computing() {
            self.cx.charge(1, span)?;
        }
        match &expr.kind {
            ExprKind::Int(value) => self.int(span, *value, want),
            ExprKind::Fix(value) => Ok(Value::constant(Type::Fix, *value)),
            ExprKind::Bool(value) => Ok(Value::constant(Type::Bool, i32::from(*value))),
            ExprKind::Str(text) => Ok(Value::constant(Type::Text, self.cx.text(span, text)?)),
            ExprKind::None if want == Some(Type::Script) => Ok(Value::constant(Type::Script, 0)),
            ExprKind::None => Ok(Value::constant(Type::Entity, NO_ENTITY)),
            ExprKind::Name(name) => self.name(span, name, want),
            ExprKind::Path(owner, member) => self.path(owner, member),
            ExprKind::Unary(op, operand) => self.unary(*op, operand, want),
            ExprKind::Binary(op, a, b) => self.binary(span, *op, a, b, want),
            ExprKind::Cast(value, ty) => self.cast(value, ty),
            ExprKind::Call(name, args) => self.call(name, args),
            ExprKind::PathCall(owner, name, args) => self.hal(owner, name, args),
            ExprKind::Method(value, name, args) => self.method(value, name, args, want),
            ExprKind::Field(value, name) => self.field(expr, value, name),
            ExprKind::Index(value, index) => self.index(span, value, index),
            ExprKind::If(condition, then, other) => {
                self.if_expr(condition, then, other.as_deref(), Goal::Want(want))
            }
            ExprKind::Match(value, arms) => self.match_expr(span, value, arms, Goal::Want(want)),
            ExprKind::Block(block) => self.block(block, Goal::Want(want)),
            ExprKind::Array(_)
            | ExprKind::Table(_)
            | ExprKind::Repeat(..)
            | ExprKind::Computed(_) => self.cx.error(
                span,
                "an array can only be the value of a constant or a global",
            ),
            ExprKind::Struct(init) => {
                let strct = self.cx.struct_called(&init.name)?;
                self.not_one(span, strct)
            }
            ExprKind::Broken => {
                self.refused += 1;
                Err(Reported)
            }
        }
    }

    pub(super) fn int(&mut self, span: Span, value: i64, want: Option<Type>) -> Checked<Value> {
        let ty = match want {
            Some(ty) if ty.is_number() || ty == Type::Tile => ty,
            _ if Type::I16.int_range().contains(&value) => Type::I16,
            _ => Type::I32,
        };
        if !ty.int_range().contains(&value) {
            let shown = self.cx.show(ty);
            return self
                .cx
                .error(span, format!("{value} does not fit in `{shown}`"));
        }
        let scaled = if ty == Type::Fix {
            value * i64::from(ONE)
        } else {
            value
        };
        Ok(Value::constant(ty, scaled as i32))
    }

    fn name(&mut self, span: Span, name: &str, want: Option<Type>) -> Checked<Value> {
        match self.find(name) {
            Some(Local::Variable { id, ty, .. }) => {
                let parts = id.map(Mir::Local);
                return Ok(Value { ty, parts });
            }
            Some(Local::Component { .. }) => {
                let message = format!("`{name}` is a component; use one of its fields");
                return self.cx.error(span, message);
            }
            Some(Local::Struct { .. }) => {
                let message = format!("`{name}` is a struct; use one of its fields");
                return self.cx.error(span, message);
            }
            Some(Local::Known(ty, value)) => return Ok(Value::known_parts(ty, value)),
            Some(Local::Broken) => return Err(Reported),
            None => {}
        }
        match self.global_symbol(name)? {
            Some(Symbol::Value(ty, value)) => Ok(Value::known_parts(ty, value)),
            Some(Symbol::Unknown) => self.without_value(),
            Some(symbol @ (Symbol::Function(_) | Symbol::Event(_))) => {
                self.script(span, name, symbol, want)
            }
            Some(Symbol::Global(ty, id, None)) => {
                let parts = id.map(Mir::Global);
                Ok(Value { ty, parts })
            }
            Some(Symbol::Instance(id)) if self.cx.instances[id].len.is_none() => {
                let message = format!("`{name}` is a struct; use one of its fields");
                self.cx.error(span, message)
            }
            Some(
                Symbol::Table(..)
                | Symbol::Global(..)
                | Symbol::Instance(_)
                | Symbol::StructTable(_),
            ) => {
                let message = format!("`{name}` is an array; use `{name}[index]`");
                self.cx.error(span, message)
            }
            Some(_) => self.cx.error(span, format!("`{name}` is not a value")),
            None if name == "blank" => Ok(Value::constant(Type::Tile, 0)),
            None if builtins::is_object(self.cx.target.kind(), name) => {
                let message = format!("`{name}` is not a value; use something it has");
                self.cx.error(span, message)
            }
            None => self.not_here(span, name),
        }
    }

    /// Reports a name that means nothing here.
    pub(super) fn not_here<T>(&mut self, span: Span, name: &str) -> Checked<T> {
        if self.cx.sounds.contains(name) {
            let message = format!("`{name}` is not known yet where a sound or song needs this");
            let help = "their settings can only read constants and structs that name neither";
            return self.cx.error_help(span, message, help);
        }
        let message = format!("there is no `{name}` here");
        let locals = self.scopes.iter().flat_map(|scope| scope.names.keys());
        self.cx
            .unknown_beside(name, span, Wanted::Value, message, locals.copied())
    }

    /// For [`Symbol::Unknown`], which was reported.
    pub(super) fn without_value<T>(&mut self) -> Checked<T> {
        self.refused += 1;
        Err(Reported)
    }

    /// The name of a function or an event as a value: only one that takes
    /// nothing and gives nothing can be run later.
    fn script(
        &mut self,
        span: Span,
        name: &str,
        symbol: Symbol,
        want: Option<Type>,
    ) -> Checked<Value> {
        if self.is_start(name, span) {
            return self.cx.error(span, START_IS_NOT_YOURS);
        }
        let (takes, gives) = match symbol {
            Symbol::Function(id) => {
                let info = &self.cx.functions[id];
                (!info.params.is_empty(), info.ret != Type::Unit)
            }
            Symbol::Event(id) => (!self.cx.events[id].params.is_empty(), false),
            _ => unreachable!("only functions and events are scripts"),
        };
        if !takes && !gives {
            let value = self.cx.script(symbol, Vec::new());
            return Ok(Value::constant(Type::Script, value));
        }
        let message = if want != Some(Type::Script) {
            format!("`{name}` is not a value")
        } else if takes {
            format!("`{name}` takes values, so it is not a `script`")
        } else {
            format!("`{name}` gives a value, so it is not a `script`")
        };
        self.cx.error(span, message)
    }

    /// What a name declared outside functions means, with constants resolved
    /// to their values.
    pub(super) fn global_symbol(&mut self, name: &str) -> Checked<Option<Symbol>> {
        match self.cx.symbol(name) {
            Some(Symbol::Const(id)) => self.cx.constant(id).map(Some),
            other => Ok(other),
        }
    }

    fn path(&mut self, owner: &Name, member: &Name) -> Checked<Value> {
        let Some(Symbol::Enum(id)) = self.cx.symbol(&owner.text) else {
            let message = format!("there is no enum `{}`", owner.text);
            return self
                .cx
                .unknown(&owner.text, owner.span, Wanted::Enum, message);
        };
        let index = self.cx.member(id, member)?;
        Ok(Value::constant(Type::Enum(id), index as i32))
    }

    fn cast(&mut self, value: &'a Expr, ty: &'a TypeRef) -> Checked<Value> {
        let to = self.cx.plain_type(ty)?;
        self.cast_to(value, ty, to)
    }

    /// `value as ty`, where `to` is what `ty` names. Of branches, each is
    /// converted, so they need not have one type.
    pub(super) fn cast_to(&mut self, value: &'a Expr, ty: &'a TypeRef, to: Type) -> Checked<Value> {
        let goal = Goal::Cast(ty, to);
        let operand = match &value.kind {
            ExprKind::Block(block) => self.block(block, goal),
            ExprKind::If(condition, then, other) => {
                self.if_expr(condition, then, other.as_deref(), goal)
            }
            ExprKind::Match(subject, arms) => self.match_expr(value.span, subject, arms, goal),
            _ => self.expr(value, Some(to)),
        }?;
        let from = operand.ty;
        let countable = matches!(from, Type::Bool | Type::Enum(_) | Type::Tile | Type::Color);
        // The prelude sees the numbers behind every type.
        let inside = ty.name.span.file == crate::PRELUDE_FILE && from.mir() == to.mir();
        // A branch that leaves has nothing to convert.
        let allowed = inside
            || from == Type::Never
            || from == to
            || from.is_number() && (to.is_number() || to == Type::Tile)
            || countable && to.is_int();
        if !allowed {
            let message = format!(
                "`{}` cannot become `{}`",
                self.cx.show(from),
                self.cx.show(to)
            );
            return self.cx.error(value.span.to(ty.name.span), message);
        }
        if from == Type::Never {
            return Ok(operand);
        }
        self.exact_cast(value.span, &operand, to);
        let parts = operand.parts.map(|part| convert(from, to, part));
        Ok(Value { ty: to, parts })
    }

    /// Lowers the index of an array.
    pub(super) fn array_index(&mut self, index: &'a Expr, size: Size) -> Checked<Mir> {
        let value = self.expr(index, Some(Type::U16))?;
        self.check_index(index.span, value.ty, size)?;
        let len = size.count();
        if self.computing()
            && let Some(known) = value.known()
            && !(0..i32::from(len)).contains(&known)
        {
            // The branch that reads it may be one that is not taken.
            self.out_of_range(index.span, known, len);
            return Ok(fold::u16(0));
        }
        if value.ty == Type::I32 && value.known().is_none() {
            let message = "an `i32` is too large for an index";
            return self
                .cx
                .error_help(index.span, message, "convert it with `as u16`");
        }
        if let Some(known) = value.known()
            && !(0..i32::from(len)).contains(&known)
        {
            return self.cx.error(index.span, outside(known, len));
        }
        Ok(fold::cast(value.ty.mir(), rivet_mir::Ty::U16, value.one()))
    }

    /// Requires an index to be of the type that counts the elements.
    fn check_index(&mut self, span: Span, ty: Type, size: Size) -> Checked<()> {
        let shown = self.cx.show(ty);
        match (size, ty) {
            (Size::Each(id, _), Type::Enum(found)) if id == found => Ok(()),
            (Size::Each(id, _), _) => {
                let of = self.cx.show(Type::Enum(id));
                let message = format!("this table is indexed by `{of}`, not `{shown}`");
                if !ty.is_int() {
                    return self.cx.error(span, message);
                }
                let help = format!("`{of}.at(number, other)` is the name at a position");
                self.cx.error_help(span, message, help)
            }
            (Size::Count(_), Type::Enum(_)) => self.cx.error_help(
                span,
                format!("this array is indexed by a number, not `{shown}`"),
                format!(
                    "give it a value for each name, `[..; {shown}]`, \
                     or write `as i16` if you mean the position"
                ),
            ),
            (Size::Count(_), _) if ty.is_int() => Ok(()),
            (Size::Count(_), _) => {
                let message = format!("an index is a whole number, not `{shown}`");
                self.cx.error(span, message)
            }
        }
    }

    fn index(&mut self, span: Span, value: &'a Expr, index: &'a Expr) -> Checked<Value> {
        if let Some(whole) = self.element(value, index)? {
            return self.not_one(span, whole.strct);
        }
        if let ExprKind::Name(name) = &value.kind
            && self.find(name).is_none()
            && let Some(Symbol::Table(ty, id, len)) = self.global_symbol(name)?
        {
            let index = self.array_index(index, len)?;
            let parts = id.map(|id| match fold::constant(&index) {
                Some(at) => Mir::Const(self.cx.tables[id.index()].data[at as usize], ty.mir()),
                None => Mir::Table(id, Box::new(index.clone())),
            });
            return Ok(Value { ty, parts });
        }
        let place = self.index_place(value, index)?;
        Ok(place.read())
    }
}

/// The message for a known index that no element has.
pub(super) fn outside(index: i32, len: u16) -> String {
    format!("index {index} is out of range for {len} elements")
}

/// Converts between number representations.
pub(super) fn convert(from: Type, to: Type, value: Mir) -> Mir {
    use rivet_mir::{BinOp, Ty};
    let sixteen = || fold::u16(16);
    match (from, to) {
        (Type::Fix, Type::Fix) => value,
        (Type::Fix, _) => {
            let whole = fold::binary(BinOp::Shr, Ty::I32, value, sixteen());
            fold::cast(Ty::I32, to.mir(), whole)
        }
        (_, Type::Fix) => {
            let wide = fold::cast(from.mir(), Ty::I32, value);
            fold::binary(BinOp::Shl, Ty::I32, wide, sixteen())
        }
        _ => fold::cast(from.mir(), to.mir(), value),
    }
}
