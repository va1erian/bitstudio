//! Statements and loops.

use rivet_mir::{BinOp, CmpOp, Expr as Mir, LocalId, Stmt};
use rivet_syntax::Span;
use rivet_syntax::ast::{self, Block, Expr, Name, StmtKind, TypeRef};

use super::whole::Given;
use super::{Local, Lowerer, Value};
use crate::context::Checked;
use crate::fold;
use crate::parts::Parts;
use crate::types::Type;

impl<'a> Lowerer<'_, 'a> {
    /// Lowers a statement; `true` means that nothing after it runs.
    pub(super) fn stmt(&mut self, stmt: &'a ast::Stmt) -> bool {
        self.line(stmt.span);
        match &stmt.kind {
            StmtKind::Expr(expr) => return self.effect(expr),
            StmtKind::Return(value) => {
                let _ = self.return_stmt(stmt.span, value.as_ref());
                return true;
            }
            StmtKind::Break | StmtKind::Continue if self.loops == 0 => {
                let _ = self.cx.error::<()>(stmt.span, "there is no loop here");
            }
            StmtKind::Loop(body) => {
                let body = self.loop_body(body);
                let ends = !breaks(&body);
                self.out.push(Stmt::Loop {
                    cond: None,
                    body,
                    step: Vec::new(),
                });
                return ends;
            }
            StmtKind::Query(query, body) => {
                let _ = self.scoped(|l| l.query(stmt.span, query, body));
                return false;
            }
            StmtKind::Break => self.out.push(Stmt::Break),
            StmtKind::Continue => self.out.push(Stmt::Continue),
            other => {
                let _ = self.simple(other);
                return false;
            }
        }
        true
    }

    fn effect(&mut self, expr: &'a Expr) -> bool {
        let Ok(value) = self.expr(expr, None) else {
            return false;
        };
        let has_effect = matches!(
            expr.kind,
            ast::ExprKind::Call(..)
                | ast::ExprKind::PathCall(..)
                | ast::ExprKind::Method(..)
                | ast::ExprKind::If(..)
                | ast::ExprKind::Match(..)
                | ast::ExprKind::Block(_)
        );
        if !has_effect {
            let _ = self.cx.error::<()>(expr.span, "this does nothing");
        }
        value.ty == Type::Never
    }

    fn simple(&mut self, kind: &'a StmtKind) -> Checked<()> {
        match kind {
            StmtKind::Let {
                name,
                mutable,
                ty,
                value,
            } => {
                let lowered = self.let_value(ty.as_ref(), value);
                self.declare(name, *mutable, lowered)
            }
            StmtKind::Assign(target, op, value) => self.assign(target, *op, value),
            StmtKind::While(condition, body) => self.while_loop(condition, body),
            StmtKind::For {
                name,
                from,
                to,
                inclusive,
                body,
            } => self.scoped(|l| l.for_loop(name, from, to, *inclusive, body)),
            StmtKind::Each { name, of, body } => self.scoped(|l| l.each(name, of, body)),
            _ => unreachable!("handled by `stmt`"),
        }
    }

    fn let_value(&mut self, ty: Option<&'a TypeRef>, value: &'a Expr) -> Checked<Given> {
        let Some(ty) = ty else {
            let given = self.given_value(value)?;
            if matches!(&given, Given::One(value) if value.ty == Type::Unit) {
                return self
                    .cx
                    .error(value.span, "this has no value to give to a variable");
            }
            return Ok(given);
        };
        if ty.len.is_none()
            && let Some(strct) = self.cx.struct_named(&ty.name)
        {
            let values = self.struct_value(value, strct)?;
            return Ok(Given::Struct(strct, values));
        }
        let ty = self.cx.plain_type(ty)?;
        self.typed(value, ty).map(Given::One)
    }

    /// Declares a variable, or marks its name as broken when the value is.
    fn declare(&mut self, name: &'a Name, mutable: bool, value: Checked<Given>) -> Checked<()> {
        let local = match value.inspect_err(|_| self.bind(&name.text, Local::Broken))? {
            // A computed array has no machine to hold a variable.
            Given::One(value) if !mutable && self.computing() && value.is_known() => {
                let parts = value
                    .parts
                    .map(|part| fold::constant(&part).unwrap_or_default());
                Local::Known(value.ty, parts)
            }
            Given::One(value) => {
                let ty = value.ty;
                let id = self.set_new(value);
                Local::Variable { id, ty, mutable }
            }
            Given::Struct(strct, values) => {
                let fields = values.into_iter().map(|value| self.set_new(value));
                let fields = fields.collect();
                self.structs.push(fields);
                let at = self.structs.len() - 1;
                Local::Struct { strct, at, mutable }
            }
        };
        self.bind_let(name, local);
        Ok(())
    }

    /// Sets a new local to `value`.
    fn set_new(&mut self, value: Value) -> Parts<LocalId> {
        let mir = value.ty.mir();
        value.parts.map(|part| {
            let id = self.local(mir);
            self.out.push(Stmt::SetLocal(id, part));
            id
        })
    }

    fn return_stmt(&mut self, span: Span, value: Option<&'a Expr>) -> Checked<()> {
        match (value, self.ret) {
            (None, Type::Unit) => self.out.push(Stmt::Return(None)),
            (None, ty) => {
                let message = format!("this function returns `{}`", self.cx.show(ty));
                return self.cx.error(span, message);
            }
            (Some(_), Type::Unit) => {
                return self.cx.error(span, "this function has no result");
            }
            (Some(value), ty) => {
                let result = self.typed(value, ty)?;
                self.give(result);
            }
        }
        Ok(())
    }

    /// Lowers a loop's body to a list of statements.
    pub(super) fn loop_body(&mut self, body: &'a Block) -> Vec<Stmt> {
        self.loops += 1;
        let (stmts, _) = self.collect(|l| l.unit_block(body));
        self.loops -= 1;
        stmts
    }

    fn while_loop(&mut self, condition: &'a Expr, body: &'a Block) -> Checked<()> {
        let (before, condition) = self.collect(|l| l.number(condition, Type::Bool));
        let body = self.loop_body(body);
        let condition = condition?;
        let stmt = if before.is_empty() {
            let cond = (fold::constant(&condition) != Some(1)).then_some(condition);
            Stmt::Loop {
                cond,
                body,
                step: Vec::new(),
            }
        } else {
            // The condition has effects, so it is part of the body.
            let mut all = before;
            all.push(Stmt::If(condition, Vec::new(), vec![Stmt::Break]));
            all.extend(body);
            Stmt::Loop {
                cond: None,
                body: all,
                step: Vec::new(),
            }
        };
        self.out.push(stmt);
        Ok(())
    }

    fn for_loop(
        &mut self,
        name: &'a Name,
        from: &'a Expr,
        to: &'a Expr,
        inclusive: bool,
        body: &'a Block,
    ) -> Checked<()> {
        let range = self.range(from, to);
        let Ok((ty, first, last)) = range else {
            self.bind(&name.text, Local::Broken);
            self.loop_body(body);
            return range.map(|_| ());
        };
        let mir = ty.mir();
        let (op, last) = match fold::constant(&last) {
            // `<=` costs more than `<` and never ends at the type's maximum.
            Some(end) if inclusive => {
                if !ty.int_range().contains(&(i64::from(end) + 1)) {
                    let message = format!("the range ends at the largest `{}`", self.cx.show(ty));
                    return self
                        .cx
                        .error_help(to.span, message, "count with a larger type");
                }
                (CmpOp::Lt, Mir::Const(end + 1, mir))
            }
            _ => (if inclusive { CmpOp::Le } else { CmpOp::Lt }, last),
        };
        self.count(name, ty, first, (op, last), body);
        Ok(())
    }

    /// Runs `body` with `name` counting from `first`, while it is below `last` or, with
    /// `<=`, up to it.
    pub(super) fn count(
        &mut self,
        name: &'a Name,
        ty: Type,
        first: Mir,
        (op, last): (CmpOp, Mir),
        body: &'a Block,
    ) {
        let mir = ty.mir();
        let id = self.local(mir);
        self.out.push(Stmt::SetLocal(id, first));
        self.bind(
            &name.text,
            Local::Variable {
                id: Parts::One(id),
                ty,
                mutable: false,
            },
        );
        let counter = || Mir::Local(id);
        let one = Mir::Const(1, mir);
        let next = Stmt::SetLocal(id, fold::binary(BinOp::Add, mir, counter(), one));
        let within = |op| fold::compare(op, mir, counter(), last.clone());
        let (cond, step) = if op == CmpOp::Lt {
            (within(op), vec![next])
        } else {
            // The end may be the type's maximum, which the counter never
            // exceeds, so whether there is more is known before it moves.
            let more = self.local(Type::Bool.mir());
            self.out.push(Stmt::SetLocal(more, within(CmpOp::Le)));
            let step = vec![Stmt::SetLocal(more, within(CmpOp::Lt)), next];
            (Mir::Local(more), step)
        };
        let cond = Some(cond);
        let body = self.loop_body(body);
        self.out.push(Stmt::Loop { cond, body, step });
    }

    /// The type and the ends of a range; the ends are evaluated once.
    pub(super) fn range(&mut self, from: &'a Expr, to: &'a Expr) -> Checked<(Type, Mir, Mir)> {
        // The end usually has the more telling type: `0..count`.
        let probe = self.adapts(from);
        let (first, last) = if probe {
            let last = self.expr(to, None)?;
            (self.expr(from, Some(last.ty))?, last)
        } else {
            let first = self.expr(from, None)?;
            let first = self.save(first);
            let last = self.expr(to, Some(first.ty))?;
            (first, last)
        };
        self.same(last.ty, first.ty, to.span)?;
        if !first.ty.is_int() {
            let message = format!(
                "a range counts whole numbers, not `{}`",
                self.cx.show(first.ty)
            );
            return self.cx.error(from.span.to(to.span), message);
        }
        let last = self.save(last);
        Ok((first.ty, first.one(), last.one()))
    }
}

/// Whether a loop with this body has a `break` of its own.
fn breaks(body: &[Stmt]) -> bool {
    body.iter().any(|stmt| match stmt {
        Stmt::Break => true,
        Stmt::If(_, then, other) => breaks(then) || breaks(other),
        _ => false,
    })
}
