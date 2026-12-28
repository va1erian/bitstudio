//! What of an asset is different on each machine: `if target.pc { .. } else { .. }`. Assets are
//! read before anything can be evaluated, so that is all a condition can be.

use rivet_mir::Target;
use rivet_syntax::ast::{Block, Expr, ExprKind};
use rivet_syntax::{Diagnostic, Span};

/// What is written for `target`. The branches for others are checked too, so that a program with
/// a mistake is refused on every machine.
pub fn chosen(value: &Expr, target: Target) -> Result<&Expr, Diagnostic> {
    let ExprKind::If(condition, then, other) = &value.kind else {
        return Ok(value);
    };
    let met = machine(condition).and_then(|name| target.is_named(name));
    let met = met.ok_or_else(|| {
        let help = "as in `if target.pc { \"gfx/fine.png\" } else { \"gfx/plain.png\" }`";
        Diagnostic::new(condition.span, "an asset can only depend on the machine").help(help)
    })?;
    let then = chosen(plain(then, value.span)?, target)?;
    let other = match other.as_deref() {
        Some(other) => match &other.kind {
            ExprKind::Block(block) => plain(block, value.span)?,
            _ => other,
        },
        None => return Err(unfit(value.span)),
    };
    let other = chosen(other, target)?;
    Ok(if met { then } else { other })
}

/// The `name` of `target.name`.
fn machine(condition: &Expr) -> Option<&str> {
    let ExprKind::Field(object, name) = &condition.kind else {
        return None;
    };
    matches!(&object.kind, ExprKind::Name(text) if text == "target").then_some(&name.text)
}

/// The value of a block that has nothing else in it. `whole` is where the `if` is.
fn plain(block: &Block, whole: Span) -> Result<&Expr, Diagnostic> {
    let value = block.tail.as_deref().filter(|_| block.stmts.is_empty());
    value.ok_or_else(|| unfit(whole))
}

fn unfit(at: Span) -> Diagnostic {
    Diagnostic::new(at, "both branches need a value, and nothing else")
}
