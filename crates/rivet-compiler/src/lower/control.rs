//! Blocks, `if` and `match`, which are expressions.

use rivet_mir::{CmpOp, Expr as Mir, LogicOp, Stmt};
use rivet_syntax::Span;
use rivet_syntax::ast::{Arm, Block, Expr, Pattern, TypeRef};

use super::exact::Fault;
use super::{Lowerer, Value};
use crate::context::{Checked, Reported};
use crate::fold;
use crate::parts::Parts;
use crate::types::Type;

/// What is asked of a block and of the branches of an `if` or a `match`.
#[derive(Clone, Copy)]
pub(super) enum Goal<'a> {
    /// A value, where whole numbers become this type.
    Want(Option<Type>),
    /// A value of any type, which every branch converts to this one.
    Cast(&'a TypeRef, Type),
}

impl Goal<'_> {
    /// The goal once the type of another branch is known.
    fn or(self, hint: Option<Type>) -> Self {
        match self {
            Goal::Want(None) => Goal::Want(hint),
            _ => self,
        }
    }

    fn is_open(self) -> bool {
        matches!(self, Goal::Want(None))
    }
}

/// A branch that was lowered on its own.
struct Branch {
    stmts: Vec<Stmt>,
    value: Value,
    span: Span,
    /// What went wrong in working it out, which counts if it is taken.
    fault: Option<Fault>,
}

/// The type of a branch, if that is one that whole numbers can take.
fn number(branch: &Checked<Branch>) -> Option<Type> {
    let ty = branch.as_ref().ok()?.value.ty;
    ty.is_number().then_some(ty)
}

impl<'a> Lowerer<'_, 'a> {
    fn block_adapts(&mut self, block: &'a Block) -> bool {
        block.tail.as_ref().is_some_and(|tail| self.adapts(tail))
    }

    fn reach(&mut self, expr: &'a Expr, goal: Goal<'a>) -> Checked<Value> {
        match goal {
            Goal::Want(Some(Type::Sheet)) => {
                let value = self.expr(expr, Some(Type::Sheet))?;
                Ok(self.cx.listed(expr, value))
            }
            Goal::Want(want) => self.expr(expr, want),
            Goal::Cast(ty, to) => self.cast_to(expr, ty, to),
        }
    }

    fn else_branch(&mut self, other: &'a Expr, goal: Goal<'a>) -> Checked<Value> {
        self.else_line(other);
        self.reach(other, goal)
    }

    /// Lowers a block to its result.
    pub(super) fn block(&mut self, block: &'a Block, goal: Goal<'a>) -> Checked<Value> {
        self.scoped(|l| {
            let mut ends = false;
            let mut failed = false;
            for stmt in &block.stmts {
                let before = (l.cx.problems.len(), l.refused);
                ends |= l.stmt(stmt);
                failed |= (l.cx.problems.len(), l.refused) != before;
            }
            let value = match &block.tail {
                Some(tail) => {
                    l.line(tail.span);
                    l.reach(tail, goal)?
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
        let Ok(value) = self.block(block, Goal::Want(None)) else {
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
        goal: Goal<'a>,
    ) -> Checked<Value> {
        let condition = self.number(condition, Type::Bool);
        let Some(other) = other else {
            let yes = self.branch(then.span, |l| l.block(then, goal));
            return self.if_only(condition?, yes?);
        };
        // The branch that is only a number takes the type of the other.
        let (yes, no) = if goal.is_open() && self.block_adapts(then) {
            let no = self.branch(other.span, |l| l.else_branch(other, goal));
            let hint = number(&no);
            (self.branch(then.span, |l| l.block(then, goal.or(hint))), no)
        } else {
            let yes = self.branch(then.span, |l| l.block(then, goal));
            let hint = number(&yes);
            (
                yes,
                self.branch(other.span, |l| l.else_branch(other, goal.or(hint))),
            )
        };
        let (condition, yes, no) = (condition?, yes?, no?);
        let ty = self.common_type([&yes, &no])?;
        if let Some(known) = fold::constant(&condition) {
            return Ok(self.take(if known != 0 { yes } else { no }));
        }
        self.join(ty, vec![(Some(condition), yes), (None, no)])
    }

    fn if_only(&mut self, condition: Mir, then: Branch) -> Checked<Value> {
        let nothing = Branch {
            stmts: Vec::new(),
            value: Value::unit(),
            span: then.span,
            fault: None,
        };
        self.common_type([&then, &nothing])?;
        match fold::constant(&condition) {
            Some(0) => {}
            Some(_) => return Ok(self.take(then)),
            None => self.out.push(Stmt::If(condition, then.stmts, Vec::new())),
        }
        Ok(Value::unit())
    }

    fn branch(
        &mut self,
        span: Span,
        lower: impl FnOnce(&mut Self) -> Checked<Value>,
    ) -> Checked<Branch> {
        let ((stmts, value), fault) = self.aside(|l| l.collect(lower));
        match value {
            Ok(value) => Ok(Branch {
                stmts,
                value,
                span,
                fault,
            }),
            Err(reported) => {
                self.used(fault);
                Err(reported)
            }
        }
    }

    /// Emits the branch that is known to be the one that runs.
    fn take(&mut self, branch: Branch) -> Value {
        self.used(branch.fault);
        self.out.extend(branch.stmts);
        branch.value
    }

    /// Where the arm that runs is among `branches`, if all before it are known.
    fn taken(branches: &[(Option<Mir>, Branch)]) -> Option<usize> {
        for (at, (condition, _)) in branches.iter().enumerate() {
            match condition {
                Some(condition) if fold::constant(condition)? == 0 => {}
                _ => return Some(at),
            }
        }
        None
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
        let result = valued.then(|| Parts::of(ty, || self.local(ty.mir())));
        let mut chain: Vec<Stmt> = Vec::new();
        for (condition, mut branch) in branches.into_iter().rev() {
            if let Some(id) = result
                && branch.value.ty != Type::Never
            {
                let set = id.zip(branch.value.parts);
                let set = set.map(|(id, part)| Stmt::SetLocal(id, part));
                branch.stmts.extend(set);
            }
            chain = match condition {
                Some(condition) => vec![Stmt::If(condition, branch.stmts, chain)],
                None => branch.stmts,
            };
        }
        self.out.extend(chain);
        Ok(match result {
            Some(id) => Value {
                ty,
                parts: id.map(Mir::Local),
            },
            None => Value::constant(ty, 0),
        })
    }

    pub(super) fn match_expr(
        &mut self,
        span: Span,
        value: &'a Expr,
        arms: &'a [Arm],
        goal: Goal<'a>,
    ) -> Checked<Value> {
        let subject = self.expr(value, None)?;
        if subject.ty == Type::Vec {
            let message = "a `vec` cannot be matched; use `if`";
            return self.cx.error(value.span, message);
        }
        let subject = self.save(subject);
        self.check_arms(span, subject.ty, arms)?;
        // Arms that are only numbers take the type of the others, so they wait.
        let (plain, telling): (Vec<_>, Vec<_>) = arms
            .iter()
            .enumerate()
            .partition(|(_, arm)| goal.is_open() && self.adapts(&arm.body));
        let mut hint = None;
        let mut branches = Vec::new();
        for (index, arm) in telling.into_iter().chain(plain) {
            let condition = self.arm_condition(&subject, &arm.patterns)?;
            let branch = self.branch(arm.body.span, |l| {
                l.arm_line(&arm.body);
                l.reach(&arm.body, goal.or(hint))
            });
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
        // Joining them takes locals, which a computed array cannot read.
        if self.computing()
            && let Some(at) = Self::taken(&branches)
        {
            return Ok(self.take(branches.swap_remove(at).1));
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
            // Which values are covered cannot be told without all of them.
            let Some(value) = self.known_now(&pattern.from, ty)? else {
                return Ok(());
            };
            covered.push(value as usize);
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
        let known = subject.parts.as_ref().one();
        let mut condition = None;
        for pattern in patterns {
            let ty = subject.ty.mir();
            let from = self.known_now(&pattern.from, subject.ty)?;
            let from = Mir::Const(from.unwrap_or_default(), ty);
            let value = || known.clone();
            let test = match &pattern.to {
                None => fold::compare(CmpOp::Eq, ty, value(), from),
                Some(to) if subject.ty.is_number() => {
                    let to = self.known_now(to, subject.ty)?;
                    let to = Mir::Const(to.unwrap_or_default(), ty);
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
