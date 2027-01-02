//! `if` and `match` in a computed array, where every condition is known: only what is taken
//! is looked at, so that nothing else can be wrong or add to the program.

use rivet_syntax::Span;
use rivet_syntax::ast::{Arm, Block, Expr};

use super::control::Goal;
use super::eval::NOT_KNOWN;
use super::{Lowerer, Value};
use crate::computed::Chosen;
use crate::context::Checked;
use crate::fold;
use crate::types::Type;

impl<'a> Lowerer<'_, 'a> {
    pub(super) fn if_taken(
        &mut self,
        condition: &'a Expr,
        then: &'a Block,
        other: Option<&'a Expr>,
        goal: Goal<'a>,
    ) -> Checked<Value> {
        let value = self.number(condition, Type::Bool)?;
        let Some(holds) = fold::constant(&value) else {
            return self.cx.error(condition.span, NOT_KNOWN);
        };
        let Some(other) = other else {
            if holds != 0 {
                let value = self.block(then, goal)?;
                self.same(value.ty, Type::Unit, then.span)?;
            }
            return Ok(Value::unit());
        };
        let told = |l: &mut Self| l.told_by_if(then, other);
        self.chosen(then.span, goal, told, |l, goal| {
            if holds != 0 {
                l.block(then, goal)
            } else {
                l.reach(other, goal)
            }
        })
    }

    /// The first arm that `subject` matches. Later patterns are not looked at.
    pub(super) fn match_taken(
        &mut self,
        span: Span,
        subject: &Value,
        arms: &'a [Arm],
        goal: Goal<'a>,
    ) -> Checked<Value> {
        if subject.known().is_none() {
            return self.cx.error(span, NOT_KNOWN);
        }
        for arm in arms {
            let mut matches = arm.patterns.is_empty();
            for pattern in &arm.patterns {
                if matches {
                    break;
                }
                let test = self.pattern_test(subject, pattern)?;
                matches = fold::constant(&test) != Some(0);
            }
            if matches {
                let told = |l: &mut Self| l.told_by_arms(arms);
                return self.chosen(span, goal, told, |l, goal| l.reach(&arm.body, goal));
            }
        }
        self.cx
            .error(span, "no arm of this `match` is for this value")
    }

    /// Lowers the branch that is taken of the `if` or `match` at `span`. A branch that is
    /// only a number takes the type that `tell` finds in the syntax of all of them. Where
    /// that tells too little, those that are taken still have to agree.
    fn chosen(
        &mut self,
        span: Span,
        goal: Goal<'a>,
        tell: impl FnOnce(&mut Self) -> Option<Type>,
        lower: impl FnOnce(&mut Self, Goal<'a>) -> Checked<Value>,
    ) -> Checked<Value> {
        let place = (span.file, span.start);
        let chosen = match self.cx.chosen.get(&place) {
            Some(chosen) => *chosen,
            // It is looked for once, and only if the place has no type to give.
            None => Chosen {
                told: goal.is_open().then(|| tell(self)).flatten(),
                had: None,
            },
        };
        let value = lower(self, goal.or(chosen.told.filter(|ty| ty.is_number())))?;
        match chosen.had {
            Some(had) if had != value.ty && value.ty != Type::Never => {
                let [had, found] = [had, value.ty].map(|ty| self.cx.show(ty));
                let message = format!("expected `{had}`, found `{found}`");
                let help = format!("say which type it is, as in `let p: {had} = ..`");
                self.cx.error_help(span, message, help)
            }
            _ => {
                let had = Some(value.ty);
                self.cx.chosen.insert(place, Chosen { had, ..chosen });
                Ok(value)
            }
        }
    }
}
