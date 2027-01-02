//! What a computed array reads of the code that it does not lower, by its syntax alone: the
//! names in it, which are used whatever branches are taken, and the type that a branch tells
//! for the whole numbers of another.

use rivet_mir::BinOp;
use rivet_syntax::Span;
use rivet_syntax::ast::{
    Arm, Block, Computed, Expr, ExprKind, Name, Query, Stmt, StmtKind, TypeRef, Unary,
};

use super::operator::{Kind, kind};
use super::vector::axis;
use super::{Local, Lowerer};
use crate::context::{Context, Symbol};
use crate::types::Type;

impl<'a> Context<'a> {
    /// Notes every name that the block of a computed array reads, so that what a program is
    /// told is unused does not depend on the branches that are taken.
    pub fn note_names(&self, computed: &'a Computed) {
        let mut names = Names {
            cx: self,
            given: vec![(&computed.name.text, None)],
        };
        names.block(&computed.body);
    }
}

struct Names<'c, 'a> {
    cx: &'c Context<'a>,
    /// The names that the code gives itself, and where a `let` declares them.
    given: Vec<(&'a str, Option<Span>)>,
}

impl<'a> Names<'_, 'a> {
    fn read(&mut self, name: &str) {
        match self.given.iter().rev().find(|(given, _)| *given == name) {
            Some((_, Some(at))) => self.cx.uses.variable(*at),
            Some((_, None)) => {}
            None => {
                self.cx.symbol(name);
            }
        }
    }

    fn give(&mut self, name: &'a Name) {
        self.given.push((&name.text, None));
    }

    fn block(&mut self, block: &'a Block) {
        let outer = self.given.len();
        block.stmts.iter().for_each(|stmt| self.stmt(stmt));
        block.tail.iter().for_each(|tail| self.expr(tail));
        self.given.truncate(outer);
    }

    /// A body with a name of its own.
    fn body(&mut self, name: &'a Name, body: &'a Block) {
        self.give(name);
        self.block(body);
        self.given.pop();
    }

    fn stmt(&mut self, stmt: &'a Stmt) {
        match &stmt.kind {
            StmtKind::Let { name, value, .. } => {
                self.expr(value);
                self.cx.uses.declare(name.span);
                self.given.push((&name.text, Some(name.span)));
            }
            StmtKind::Assign(place, _, value) => {
                self.expr(place);
                self.expr(value);
            }
            StmtKind::Expr(value) => self.expr(value),
            StmtKind::While(condition, body) => {
                self.expr(condition);
                self.block(body);
            }
            StmtKind::Loop(body) => self.block(body),
            StmtKind::For {
                name,
                from,
                to,
                body,
                ..
            } => {
                self.expr(from);
                self.expr(to);
                self.body(name, body);
            }
            StmtKind::Each { name, of, body } => {
                self.read(&of.text);
                self.body(name, body);
            }
            StmtKind::Query(query, body) => self.query(query, body),
            StmtKind::Return(value) => value.iter().for_each(|value| self.expr(value)),
            StmtKind::Break | StmtKind::Continue => {}
        }
    }

    fn query(&mut self, query: &'a Query, body: &'a Block) {
        let outer = self.given.len();
        query.entity.iter().for_each(|name| self.give(name));
        for binding in &query.with {
            self.read(&binding.component.text);
            binding.name.iter().for_each(|name| self.give(name));
        }
        query.without.iter().for_each(|name| self.read(&name.text));
        self.block(body);
        self.given.truncate(outer);
    }

    fn all(&mut self, values: impl IntoIterator<Item = &'a Expr>) {
        values.into_iter().for_each(|value| self.expr(value));
    }

    fn expr(&mut self, expr: &'a Expr) {
        match &expr.kind {
            ExprKind::Name(name) => self.read(name),
            ExprKind::Path(owner, _) => self.read(&owner.text),
            ExprKind::Unary(_, a) | ExprKind::Cast(a, _) | ExprKind::Field(a, _) => self.expr(a),
            ExprKind::Binary(_, a, b) | ExprKind::Index(a, b) | ExprKind::Repeat(a, b) => {
                self.all([&**a, &**b]);
            }
            ExprKind::Call(name, args) => {
                self.read(&name.text);
                self.all(args);
            }
            ExprKind::PathCall(_, _, values) | ExprKind::Array(values) => self.all(values),
            ExprKind::Method(value, _, args) => {
                self.expr(value);
                self.all(args);
            }
            ExprKind::Table(entries) => self.all(entries.iter().map(|entry| &entry.value)),
            ExprKind::Computed(computed) => {
                self.all([&computed.from, &computed.to]);
                self.body(&computed.name, &computed.body);
            }
            ExprKind::Struct(init) => {
                self.read(&init.name.text);
                self.all(init.fields.iter().map(|(_, value)| value));
            }
            ExprKind::If(condition, then, other) => {
                self.expr(condition);
                self.block(then);
                other.iter().for_each(|other| self.expr(other));
            }
            ExprKind::Match(value, arms) => {
                self.expr(value);
                for arm in arms {
                    for pattern in &arm.patterns {
                        self.expr(&pattern.from);
                        pattern.to.iter().for_each(|to| self.expr(to));
                    }
                    self.expr(&arm.body);
                }
            }
            ExprKind::Block(block) => self.block(block),
            ExprKind::Int(_)
            | ExprKind::Fix(_)
            | ExprKind::Bool(_)
            | ExprKind::Str(_)
            | ExprKind::None
            | ExprKind::Broken => {}
        }
    }
}

/// The names that a block which is only looked at has given, and their types where it
/// tells them.
type Given<'a> = Vec<(&'a str, Option<Type>)>;

/// The type that the first of `branches` tells, each with whether it is only a number.
/// Those that are not come first, as in a function, where such a number takes their type.
fn first(branches: impl IntoIterator<Item = (bool, Option<Type>)>) -> Option<Type> {
    let mut number = None;
    for (only_a_number, ty) in branches {
        match ty {
            Some(ty) if !only_a_number => return Some(ty),
            _ => number = number.or(ty),
        }
    }
    number
}

impl<'a> Lowerer<'_, 'a> {
    /// The type that the syntax of the branches of an `if` tells, without working out
    /// anything in them.
    pub(super) fn told_by_if(&mut self, then: &'a Block, other: &'a Expr) -> Option<Type> {
        self.if_tells(then, other, &mut Vec::new())
    }

    /// The same for the arms of a `match`.
    pub(super) fn told_by_arms(&mut self, arms: &'a [Arm]) -> Option<Type> {
        self.arms_tell(arms, &mut Vec::new())
    }

    fn if_tells(
        &mut self,
        then: &'a Block,
        other: &'a Expr,
        given: &mut Given<'a>,
    ) -> Option<Type> {
        let numbers = (
            then.tail.as_ref().is_some_and(|tail| self.adapts(tail)),
            match &other.kind {
                ExprKind::Block(block) => block.tail.as_ref().is_some_and(|t| self.adapts(t)),
                _ => self.adapts(other),
            },
        );
        let then = self.block_tells(then, given);
        first([(numbers.0, then), (numbers.1, self.tells(other, given))])
    }

    fn arms_tell(&mut self, arms: &'a [Arm], given: &mut Given<'a>) -> Option<Type> {
        let mut found = Vec::with_capacity(arms.len());
        for arm in arms {
            found.push((self.adapts(&arm.body), self.tells(&arm.body, given)));
        }
        first(found)
    }

    fn block_tells(&mut self, block: &'a Block, given: &mut Given<'a>) -> Option<Type> {
        let outer = given.len();
        for stmt in &block.stmts {
            if let StmtKind::Let {
                name, ty, value, ..
            } = &stmt.kind
            {
                let ty = match ty {
                    Some(written) => self.written_type(&written.name),
                    None => self.tells(value, given),
                };
                given.push((&name.text, ty));
            }
        }
        let told = block.tail.as_ref().and_then(|tail| self.tells(tail, given));
        given.truncate(outer);
        told
    }

    /// The type that `expr` has by its syntax and what its names are, if that is enough.
    fn tells(&mut self, expr: &'a Expr, given: &mut Given<'a>) -> Option<Type> {
        match &expr.kind {
            ExprKind::Int(value) => (!Type::I16.int_range().contains(value)).then_some(Type::I32),
            ExprKind::Fix(_) => Some(Type::Fix),
            ExprKind::Bool(_) => Some(Type::Bool),
            ExprKind::Name(name) => self.name_tells(name, given),
            // -32768 is an `i16` although 32768 is not.
            ExprKind::Unary(Unary::Neg, a) if matches!(a.kind, ExprKind::Int(32768)) => None,
            ExprKind::Unary(_, a) => self.tells(a, given),
            ExprKind::Binary(op, a, b) => match kind(*op) {
                Kind::Arithmetic(BinOp::Shl | BinOp::Shr) => self.tells(a, given),
                Kind::Arithmetic(_) => {
                    // The side that is only a number takes the type of the other.
                    let (a, b) = match self.adapts(a) && !self.adapts(b) {
                        true => (b, a),
                        false => (a, b),
                    };
                    self.tells(a, given).or_else(|| self.tells(b, given))
                }
                Kind::Logic(_) | Kind::Compare(_) => Some(Type::Bool),
            },
            ExprKind::Cast(_, ty) => self.written_type(&ty.name),
            ExprKind::Method(value, name, _) => match name.text.as_str() {
                "abs" | "min" | "max" | "clamp" => self.tells(value, given),
                _ => None,
            },
            ExprKind::Field(value, field) => self.field_tells(value, field, given),
            ExprKind::Index(value, _) => self.tells(value, given),
            ExprKind::Block(block) => self.block_tells(block, given),
            ExprKind::If(_, then, Some(other)) => self.if_tells(then, other, given),
            ExprKind::Match(_, arms) => self.arms_tell(arms, given),
            _ => None,
        }
    }

    /// The type that is written at the constant `name`. It is enough: to work the constant out
    /// may need the array that is being computed.
    fn constant_type(&self, name: &str) -> Option<&'a TypeRef> {
        match self.cx.symbol(name)? {
            Symbol::Const(id) => self.cx.constants[id].variable.ty.as_ref(),
            _ => None,
        }
    }

    /// The type called `name`, if it is one of a single value. Nothing is told of a mistake:
    /// it is when the type is needed.
    fn written_type(&mut self, name: &Name) -> Option<Type> {
        Type::named(self.cx.target.kind(), &name.text).or_else(|| {
            let symbol = self.cx.within(name.span.file, |cx| cx.symbol(&name.text));
            match symbol? {
                Symbol::Enum(id) => Some(Type::Enum(id)),
                _ => None,
            }
        })
    }

    /// The type of a value, or of the elements of an array.
    fn name_tells(&mut self, name: &str, given: &Given<'a>) -> Option<Type> {
        if let Some((_, ty)) = given.iter().rev().find(|(given, _)| *given == name) {
            return *ty;
        }
        match self.find(name) {
            Some(Local::Known(ty, _) | Local::Variable { ty, .. }) => Some(ty),
            Some(_) => None,
            None if let Some(written) = self.constant_type(name) => {
                self.written_type(&written.name)
            }
            None => match self.global_symbol(name).ok()?? {
                Symbol::Value(ty, _) | Symbol::Table(ty, ..) | Symbol::Global(ty, ..) => Some(ty),
                _ => None,
            },
        }
    }

    /// The struct that the global or constant `name` is or has an array of.
    fn struct_of(&mut self, name: &str) -> Option<usize> {
        if let Some(written) = self.constant_type(name) {
            return self.cx.struct_named(&written.name);
        }
        match self.cx.symbol(name)? {
            Symbol::Instance(id) => Some(self.cx.instances[id].strct),
            _ => None,
        }
    }

    /// `value.field` of a `vec`, or of a struct or an element of an array of them.
    fn field_tells(
        &mut self,
        value: &'a Expr,
        field: &Name,
        given: &mut Given<'a>,
    ) -> Option<Type> {
        let root = match &value.kind {
            ExprKind::Index(array, _) => array,
            _ => value,
        };
        if let ExprKind::Name(name) = &root.kind
            && self.find(name).is_none()
            && let Some(strct) = self.struct_of(name)
        {
            let written = self.cx.structs[strct].written;
            let field = written.iter().find(|f| f.name.text == field.text)?;
            return self.written_type(&field.ty.name);
        }
        let vec = self.tells(value, given) == Some(Type::Vec);
        (vec && axis(field).is_some()).then_some(Type::Fix)
    }
}
