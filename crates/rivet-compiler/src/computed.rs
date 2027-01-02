//! Arrays that are a formula of their index, `[for i in 0..4 { i * 2 }]`: each element is
//! worked out here, so that the program holds the same table as if it were typed out.

use rivet_syntax::Span;
use rivet_syntax::ast::{Computed, Expr, Stmt, StmtKind};

use crate::context::{Checked, Context, Reported};
use crate::parts::Parts;
use crate::types::Type;

/// The most steps of work that the computed arrays of a program take together. Few lines
/// can ask for any number of long tables, and a table as large as one can be, with a long
/// formula, takes less than a tenth of this.
pub const MAX_COMPUTED: usize = 1 << 22;

/// The most `let`s in the block of a computed array, as each is looked for among them.
const MAX_LETS: usize = 64;

/// What is known of an `if` or a `match` that gives a value.
#[derive(Clone, Copy)]
pub struct Chosen {
    /// The type that its branches tell, which a branch that is only a number takes.
    pub told: Option<Type>,
    /// The type of the branch that was taken first, which every later one has to have.
    pub had: Option<Type>,
}

/// A name that the computed array being worked out gives.
pub struct Bound<'a> {
    pub name: &'a str,
    pub ty: Type,
    pub value: Parts<i32>,
    /// Where a `let` declares it, which something should use.
    pub declared: Option<Span>,
}

impl<'a> Context<'a> {
    /// Counts `steps` of work on the computed array at `span`, and reports the first time
    /// that it is too much.
    pub fn charge(&mut self, steps: usize, span: Span) -> Checked<()> {
        let before = self.computed;
        self.computed = before.saturating_add(steps);
        if self.computed <= MAX_COMPUTED {
            return Ok(());
        }
        if before > MAX_COMPUTED {
            return Err(Reported);
        }
        let message = format!(
            "the computed arrays of this program take more than {MAX_COMPUTED} steps to work out"
        );
        self.error_help(
            span,
            message,
            "shorten the formulas, or type some of the tables out",
        )
    }

    /// Runs `body`, which works out something that is declared on its own, without the
    /// names of a computed array that reads it.
    pub fn unbound<T>(&mut self, body: impl FnOnce(&mut Self) -> T) -> T {
        let outer = std::mem::take(&mut self.bound);
        let chosen = std::mem::take(&mut self.chosen);
        let result = body(self);
        self.bound = outer;
        self.chosen = chosen;
        result
    }

    /// The `len` elements of the computed array at `span`, each of which `item` evaluates.
    /// The first that is wrong ends it, so that a mistake is reported once.
    pub fn eval_computed<T>(
        &mut self,
        span: Span,
        computed: &'a Computed,
        len: u16,
        item: &mut impl FnMut(&mut Self, &'a Expr) -> Checked<T>,
    ) -> Checked<Vec<T>> {
        // Its range is worked out like an element, so that nothing wraps there either.
        let outer = self.bound.replace(Vec::new());
        let chosen = std::mem::take(&mut self.chosen);
        let elements = self.elements_of(span, computed, len, item);
        self.bound = outer;
        self.chosen = chosen;
        elements
    }

    fn elements_of<T>(
        &mut self,
        span: Span,
        computed: &'a Computed,
        len: u16,
        item: &mut impl FnMut(&mut Self, &'a Expr) -> Checked<T>,
    ) -> Checked<Vec<T>> {
        let (ty, first) = self.computed_range(span, computed, len)?;
        self.note_names(computed);
        let Some(element) = computed.body.tail.as_deref() else {
            let message = "the block has no value to be an element";
            return self.error(computed.body.span, message);
        };
        let mut elements = Vec::with_capacity(len.into());
        for index in 0..i32::from(len) {
            let before = self.problems.len();
            let name = &computed.name.text;
            // The range holds only numbers of its type.
            let value = first.wrapping_add(index);
            self.bound = Some(vec![Bound {
                name,
                ty,
                value: Parts::One(value),
                declared: None,
            }]);
            let found = self.element(span, computed, element, item);
            match found {
                Ok(found) if self.problems.len() == before => elements.push(found),
                _ => {
                    // Too much work is not the fault of the number it stops at.
                    if self.computed <= MAX_COMPUTED {
                        self.say_where(before, computed.body.span, name, value);
                    }
                    return Err(Reported);
                }
            }
        }
        Ok(elements)
    }

    /// The type and the first number of the range, which has `len` numbers.
    fn computed_range(
        &mut self,
        span: Span,
        computed: &'a Computed,
        len: u16,
    ) -> Checked<(Type, i32)> {
        let (ty, first, last) = self.eval_range(&computed.from, &computed.to)?;
        let count = i64::from(last) - i64::from(first) + i64::from(computed.inclusive);
        if count <= 0 {
            let range = computed.from.span.to(computed.to.span);
            return self.error(range, "the range has no numbers");
        }
        if count != i64::from(len) {
            let message = format!("expected {len} elements, found {count}");
            return self.error(span, message);
        }
        Ok((ty, first))
    }

    /// Binds the `let`s of the block and evaluates what follows them.
    fn element<T>(
        &mut self,
        span: Span,
        computed: &'a Computed,
        element: &'a Expr,
        item: &mut impl FnMut(&mut Self, &'a Expr) -> Checked<T>,
    ) -> Checked<T> {
        self.charge(1, span)?;
        for (at, stmt) in computed.body.stmts.iter().enumerate() {
            if at == MAX_LETS {
                let message = format!("this block has more than {MAX_LETS} `let`s");
                return self.error(stmt.span, message);
            }
            self.computed_let(stmt)?;
        }
        let found = item(self, element)?;
        // A value that could not be worked out may have been left out.
        if self.computed > MAX_COMPUTED {
            return Err(Reported);
        }
        Ok(found)
    }

    fn computed_let(&mut self, stmt: &'a Stmt) -> Checked<()> {
        let StmtKind::Let {
            name,
            mutable: false,
            ty,
            value,
        } = &stmt.kind
        else {
            let message = "only `let` can come before the element of a computed array";
            return self.error(stmt.span, message);
        };
        let (ty, found) = match ty {
            Some(written) => {
                let ty = self.plain_type(written)?;
                (ty, self.eval_parts(value, ty)?)
            }
            None => self.eval_any(value)?,
        };
        if matches!(ty, Type::Unit | Type::Never) {
            return self.error(value.span, "this has no value to give to a variable");
        }
        self.uses.declare(name.span);
        self.bound.get_or_insert_default().push(Bound {
            name: &name.text,
            ty,
            value: found,
            declared: Some(name.span),
        });
        Ok(())
    }

    /// Says for which number of the range the problems in `body` came about, from the
    /// `before`th on, in front of what else helps.
    fn say_where(&mut self, before: usize, body: Span, name: &str, value: i32) {
        for problem in &mut self.problems[before..] {
            let inside = problem.at.span().is_some_and(|at| {
                at.file == body.file && (body.start..body.end).contains(&at.start)
            });
            if inside {
                let place = format!("with `{name}` = {value}");
                problem.help = Some(match problem.help.take() {
                    Some(help) => format!("{place}; {help}"),
                    None => place,
                });
            }
        }
    }
}
