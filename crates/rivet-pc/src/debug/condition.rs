//! The condition of a breakpoint, such as `player.hp <= 0`.

use serde::{Deserialize, Serialize};
use std::fmt;

use rivet_mir::CmpOp;
use rivet_mir::debug::Kind;

use super::path::Path;
use super::view::{NO_ENTITY, Place, Scope, View};

/// The longest text a condition is read from.
const MAX_TEXT: usize = 512;
/// The operators; those of two characters come first.
const OPERATORS: [(&str, CmpOp); 6] = [
    ("==", CmpOp::Eq),
    ("!=", CmpOp::Ne),
    ("<=", CmpOp::Le),
    (">=", CmpOp::Ge),
    ("<", CmpOp::Lt),
    (">", CmpOp::Gt),
];

/// What must hold for a breakpoint to stop.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Condition {
    text: String,
    left: Path,
    test: Test,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Test {
    /// A bare `path` (true) or `!path` (false).
    Is(bool),
    Compare(CmpOp, Operand),
}

/// The right-hand side.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Operand {
    Bool(bool),
    Nothing,
    /// A number in 16.16, which holds whole ones and `fix` alike.
    Number(i64),
    /// `Enum::Member`.
    Member(String, String),
    Path(Path),
}

impl fmt::Display for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl Condition {
    /// Reads `path op value`, `path` or `!path`.
    ///
    /// # Errors
    ///
    /// A message for the user when `text` is none of these.
    pub fn parse(text: &str) -> Result<Condition, String> {
        let text = text.trim();
        if text.len() > MAX_TEXT {
            return Err("this is too long".into());
        }
        let (left, test) = match split(text) {
            Some((left, op, right)) => (left, Test::Compare(op, operand(right.trim())?)),
            None => match text.strip_prefix('!') {
                Some(rest) => (rest, Test::Is(false)),
                None => (text, Test::Is(true)),
            },
        };
        Ok(Condition {
            text: text.to_owned(),
            left: Path::parse(left)?,
            test,
        })
    }

    /// Whether the condition holds.
    pub(super) fn holds(&self, view: View<'_>, scope: Scope) -> Result<bool, String> {
        let (kind, raw) = scalar(view, scope, &self.left)?;
        let (op, operand) = match &self.test {
            Test::Is(wanted) if kind == Kind::Bool => return Ok((raw != 0) == *wanted),
            Test::Is(_) => return Err(format!("`{}` is not true or false", self.left)),
            Test::Compare(op, operand) => (*op, operand),
        };
        let right = self.value(view, scope, kind, operand)?;
        let ordered = matches!(kind, Kind::Int | Kind::Fix | Kind::Enum(_) | Kind::Asset(_));
        if !ordered && !matches!(op, CmpOp::Eq | CmpOp::Ne) {
            return Err(format!(
                "`{}` can only be compared with == and !=",
                self.left
            ));
        }
        let left = scaled(kind, raw);
        Ok(match op {
            CmpOp::Eq => left == right,
            CmpOp::Ne => left != right,
            CmpOp::Lt => left < right,
            CmpOp::Le => left <= right,
            CmpOp::Gt => left > right,
            CmpOp::Ge => left >= right,
        })
    }

    /// The right-hand side as a number to compare a value of `kind` with.
    fn value(
        &self,
        view: View<'_>,
        scope: Scope,
        kind: Kind,
        operand: &Operand,
    ) -> Result<i64, String> {
        let wrong = || format!("`{}` cannot be compared with this", self.left);
        let numeric = matches!(kind, Kind::Int | Kind::Fix);
        match operand {
            Operand::Bool(value) if kind == Kind::Bool => Ok(scaled(kind, i32::from(*value))),
            Operand::Nothing if kind == Kind::Entity => Ok(scaled(kind, NO_ENTITY)),
            Operand::Nothing if kind == Kind::Script => Ok(scaled(kind, 0)),
            Operand::Number(n) if numeric => Ok(*n),
            Operand::Number(n) if matches!(kind, Kind::Enum(_) | Kind::Asset(_)) => Ok(*n),
            Operand::Member(name, member) => {
                let found = named(view, kind, Some(name), member);
                found.ok_or_else(|| format!("there is no `{name}::{member}` for this"))
            }
            Operand::Path(Path::Slot(slot)) if kind == Kind::Entity => {
                Ok(scaled(kind, i32::from(*slot)))
            }
            Operand::Path(path) => {
                if let Path::Name(name) = path
                    && let Some(value) = named(view, kind, None, name)
                {
                    return Ok(value);
                }
                let (other, raw) = scalar(view, scope, path)?;
                let both_numbers = numeric && matches!(other, Kind::Int | Kind::Fix);
                if other != kind && !both_numbers {
                    return Err(wrong());
                }
                Ok(scaled(other, raw))
            }
            _ => Err(wrong()),
        }
    }
}

/// An enum's member or a script's name, as a value of `kind`.
fn named(view: View<'_>, kind: Kind, qualifier: Option<&str>, name: &str) -> Option<i64> {
    let number = match kind {
        Kind::Enum(id) => {
            let names = &view.table.info.enums[usize::from(id)];
            if qualifier.is_some_and(|q| q != names.name) {
                return None;
            }
            names.members.iter().position(|m| m == name)?
        }
        Kind::Script if qualifier.is_none() => {
            view.table.info.scripts.iter().position(|s| s == name)? + 1
        }
        _ => return None,
    };
    i32::try_from(number).ok().map(|n| scaled(kind, n))
}

/// All values in the scale of 16.16.
fn scaled(kind: Kind, raw: i32) -> i64 {
    match kind {
        Kind::Fix => raw.into(),
        _ => i64::from(raw) << 16,
    }
}

fn scalar(view: View<'_>, scope: Scope, path: &Path) -> Result<(Kind, i32), String> {
    match view.resolve(scope, path)? {
        Place::Scalar { slot, kind } => Ok((kind, view.read(slot))),
        Place::Entity(entity) => Ok((Kind::Entity, entity.into())),
        _ => Err(format!("`{path}` is not a single value")),
    }
}

/// The text around the first operator.
fn split(text: &str) -> Option<(&str, CmpOp, &str)> {
    let at = text.find(['=', '<', '>']).map(|at| {
        // `!=` begins before its `=`.
        if text[..at].ends_with('!') {
            at - 1
        } else {
            at
        }
    })?;
    let rest = &text[at..];
    let (symbol, op) = OPERATORS.iter().find(|(s, _)| rest.starts_with(s))?;
    Some((&text[..at], *op, &rest[symbol.len()..]))
}

fn operand(text: &str) -> Result<Operand, String> {
    Ok(match text {
        "true" => Operand::Bool(true),
        "false" => Operand::Bool(false),
        "none" => Operand::Nothing,
        _ if text.starts_with(|c: char| c == '-' || c.is_ascii_digit()) => number(text)?,
        _ => match text.split_once("::") {
            Some((name, member)) => Operand::Member(word(name)?, word(member)?),
            None => Operand::Path(Path::parse(text)?),
        },
    })
}

fn word(text: &str) -> Result<String, String> {
    match Path::parse(text) {
        Ok(Path::Name(name)) => Ok(name),
        _ => Err(format!("`{text}` is no name")),
    }
}

fn number(text: &str) -> Result<Operand, String> {
    let wrong = || format!("`{text}` is no number");
    if !text
        .chars()
        .all(|c| c.is_ascii_digit() || c == '-' || c == '.')
    {
        return Err(wrong());
    }
    // As the compiler makes a `fix` of a number with a point.
    let value: f64 = text.parse().map_err(|_| wrong())?;
    if value.abs() > f64::from(u32::MAX) {
        return Err(wrong());
    }
    Ok(Operand::Number((value * 65536.0).round() as i64))
}
