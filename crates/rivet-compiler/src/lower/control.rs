//! Blocks, `if` and `match`, which are expressions.

use rivet_mir::{CmpOp, Expr as Mir, LogicOp, Stmt};
use rivet_syntax::Span;
use rivet_syntax::ast::{Arm, Block, Expr, ExprKind, Pattern};

use super::operator::adapts;
use super::{Lowerer, Value};
use crate::context::{Checked, Reported};
use crate::fold;
use crate::types::Type;

/// A branch that was lowered on its own.
struct Branch {
    stmts: Vec<Stmt>,
    value: Value,
    span: Span,
}

/// The type of a branch, if that is one that whole numbers can take.
fn number(branch: &Checked<Branch>) -> Option<Type> {
    let ty = branch.as_ref().ok()?.value.ty;
    ty.is_number().then_some(ty)
}

fn block_adapts(block: &Block) -> bool {
    block.tail.as_ref().is_some_and(|tail| adapts(tail))
}

/// Whether this is an `if` or a `match` with a branch that has a type already.
pub(super) fn branches_tell(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::If(_, then, other) => {
            !block_adapts(then) || other.as_ref().is_some_and(|other| tells(other))
        }
        ExprKind::Match(_, arms) => arms.iter().any(|arm| tells(&arm.body)),
        _ => false,
    }
}

fn tells(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Block(block) => !block_adapts(block),
        ExprKind::If(..) | ExprKind::Match(..) => branches_tell(expr),
        _ => !adapts(expr),
    }
}

impl<'a> Lowerer<'_, 'a> {
    /// Lowers a block to its result.
    pub(super) fn block(&mut self, block: &'a Block, want: Option<Type>) -> Checked<Value> {
        self.scoped(|l| {
            let mut ends = false;
            let mut failed = false;
            for stmt in &block.stmts {
                let before = l.cx.problems.len();
                ends |= l.stmt(stmt);
                failed |= l.cx.problems.len() != before;
            }
            let value = match &block.tail {
                Some(tail) => {
                    l.line(tail.span);
                    l.expr(tail, want)?
                }
                None => Value::unit(),
            };
            if failed {
                return Err(Reported);
            }
            if ends {
                return Ok(Value::constant(Type::Never, 0));
            }
            l.hand_out(&value);
            Ok(value)
        })
    }

    /// Lowers a block for its effects; its result, if any, is an error.
    pub(super) fn unit_block(&mut self, block: &'a Block) {
        let Ok(value) = self.block(block, None) else {
            return;
        };
        if let Some(tail) = &block.tail {
            let _ = self.same(value.ty, Type::Unit, tail.span);
        }
    }

    pub(super) fn if_expr(
        &mut self,
        condition: &'a Expr,
        then: &'a Block,
        other: Option<&'a Expr>,
        want: Option<Type>,
    ) -> Checked<Value> {
        let condition = self.typed(condition, Type::Bool);
        let Some(other) = other else {
            let yes = self.branch(then.span, |l| l.block(then, want));
            return self.if_only(condition?, yes?);
        };
        // The branch that is only a number takes the type of the other.
        let (yes, no) = if want.is_none() && block_adapts(then) {
            let no = self.branch(other.span, |l| l.expr(other, None));
            let hint = number(&no);
            (self.branch(then.span, |l| l.block(then, hint)), no)
        } else {
            let yes = self.branch(then.span, |l| l.block(then, want));
            let hint = want.or(number(&yes));
            (yes, self.branch(other.span, |l| l.expr(other, hint)))
        };
        let (condition, yes, no) = (condition?, yes?, no?);
        let ty = self.common_type([&yes, &no])?;
        if let Some(known) = fold::constant(&condition) {
            let taken = if known != 0 { yes } else { no };
            self.out.extend(taken.stmts);
            return Ok(taken.value);
        }
        self.join(ty, vec![(Some(condition), yes), (None, no)])
    }

    fn if_only(&mut self, condition: Mir, then: Branch) -> Checked<Value> {
        let nothing = Branch {
            stmts: Vec::new(),
            value: Value::unit(),
            span: then.span,
        };
        self.common_type([&then, &nothing])?;
        match fold::constant(&condition) {
            Some(0) => {}
            Some(_) => {
                self.out.extend(then.stmts);
                return Ok(then.value);
            }
            None => self.out.push(Stmt::If(condition, then.stmts, Vec::new())),
        }
        Ok(Value::unit())
    }

    fn branch(
        &mut self,
        span: Span,
        lower: impl FnOnce(&mut Self) -> Checked<Value>,
    ) -> Checked<Branch> {
        let (stmts, value) = self.collect(lower);
        Ok(Branch {
            stmts,
            value: value?,
            span,
        })
    }

    /// The type of a value that comes from one of several branches.
    fn common_type<'b>(&mut self, branches: impl IntoIterator<Item = &'b Branch>) -> Checked<Type> {
        let mut common = Type::Never;
        for branch in branches {
            if common == Type::Never {
                common = branch.value.ty;
            } else {
                self.same(branch.value.ty, common, branch.span)?;
            }
        }
        Ok(common)
    }

    /// Emits `if .. else if .. else ..`. A branch without a condition is last.
    fn join(&mut self, ty: Type, branches: Vec<(Option<Mir>, Branch)>) -> Checked<Value> {
        let valued = !matches!(ty, Type::Unit | Type::Never);
        let result = valued.then(|| self.local(ty.mir()));
        let mut chain: Vec<Stmt> = Vec::new();
        for (condition, mut branch) in branches.into_iter().rev() {
            if let Some(id) = result
                && branch.value.ty != Type::Never
            {
                branch.stmts.push(Stmt::SetLocal(id, branch.value.expr));
            }
            chain = match condition {
                Some(condition) => vec![Stmt::If(condition, branch.stmts, chain)],
                None => branch.stmts,
            };
        }
        self.out.extend(chain);
        Ok(match result {
            Some(id) => Value::new(ty, Mir::Local(id)),
            None => Value::constant(ty, 0),
        })
    }

    pub(super) fn match_expr(
        &mut self,
        span: Span,
        value: &'a Expr,
        arms: &'a [Arm],
        want: Option<Type>,
    ) -> Checked<Value> {
        let value = self.expr(value, None)?;
        let subject = self.save(value);
        self.check_arms(span, subject.ty, arms)?;
        // Arms that are only numbers take the type of the others, so they wait.
        let (plain, telling): (Vec<_>, Vec<_>) = arms
            .iter()
            .enumerate()
            .partition(|(_, arm)| want.is_none() && adapts(&arm.body));
        let mut hint = want;
        let mut branches = Vec::new();
        for (index, arm) in telling.into_iter().chain(plain) {
            let condition = self.arm_condition(&subject, &arm.patterns)?;
            let branch = self.branch(arm.body.span, |l| l.expr(&arm.body, hint));
            hint = hint.or(number(&branch));
            branches.push((index, condition, branch?));
        }
        branches.sort_by_key(|(index, ..)| *index);
        let mut branches: Vec<_> = branches.into_iter().map(|(_, c, b)| (c, b)).collect();
        let ty = self.common_type(branches.iter().map(|(_, branch)| branch))?;
        if let Some((condition, _)) = branches.last_mut() {
            // The arms cover everything, so the last needs no test.
            *condition = None;
        }
        self.join(ty, branches)
    }

    /// Checks that the arms cover every value.
    fn check_arms(&mut self, span: Span, ty: Type, arms: &'a [Arm]) -> Checked<()> {
        let Some(open) = arms.iter().position(|arm| arm.patterns.is_empty()) else {
            if ty == Type::Bool {
                return self.check_listed_arms(span, ty, vec!["false", "true"], arms);
            }
            let Type::Enum(id) = ty else {
                return self.cx.error_help(
                    span,
                    "this `match` does not cover every value",
                    "add `_ => ..`",
                );
            };
            let members = self.cx.enums[usize::from(id)].members.clone();
            return self.check_listed_arms(span, ty, members, arms);
        };
        if open + 1 < arms.len() {
            return self.cx.error(
                arms[open + 1].body.span,
                "`_` before this arm takes everything",
            );
        }
        Ok(())
    }

    /// Checks arms for a type whose values, from 0 on, are `missing`.
    fn check_listed_arms(
        &mut self,
        span: Span,
        ty: Type,
        mut missing: Vec<&str>,
        arms: &'a [Arm],
    ) -> Checked<()> {
        let mut covered = Vec::new();
        for pattern in arms.iter().flat_map(|arm| &arm.patterns) {
            covered.push(self.cx.eval(&pattern.from, ty)? as usize);
        }
        let mut index = 0;
        missing.retain(|_| {
            index += 1;
            !covered.contains(&(index - 1))
        });
        if missing.is_empty() {
            return Ok(());
        }
        let message = format!("this `match` does not cover {}", missing.join(", "));
        self.cx.error(span, message)
    }

    /// The test for an arm; `None` for `_`.
    fn arm_condition(&mut self, subject: &Value, patterns: &'a [Pattern]) -> Checked<Option<Mir>> {
        let mut condition = None;
        for pattern in patterns {
            let ty = subject.ty.mir();
            let from = Mir::Const(self.cx.eval(&pattern.from, subject.ty)?, ty);
            let value = || subject.expr.clone();
            let test = match &pattern.to {
                None => fold::compare(CmpOp::Eq, ty, value(), from),
                Some(to) if subject.ty.is_number() => {
                    let to = Mir::Const(self.cx.eval(to, subject.ty)?, ty);
                    let above = fold::compare(CmpOp::Ge, ty, value(), from);
                    fold::logic(
                        LogicOp::And,
                        above,
                        fold::compare(CmpOp::Le, ty, value(), to),
                    )
                }
                Some(to) => return self.cx.error(to.span, "only numbers have ranges"),
            };
            condition = Some(match condition {
                None => test,
                Some(before) => fold::logic(LogicOp::Or, before, test),
            });
        }
        Ok(condition)
    }
}
