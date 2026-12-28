//! Arrays and what counts their elements: a number, or the names of an enum. The
//! latter is known only while compiling. In the program, both are the same array.

use rivet_syntax::ast::{Entry, Expr, ExprKind, Name};

use crate::context::{Checked, Context, Symbol};
use crate::parts::Parts;
use crate::types::Type;

/// How many names a message lists before it only counts the others.
const MAX_LISTED: usize = 5;

/// How many elements an array has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// This many, and whole numbers are its indexes.
    Count(u16),
    /// One for each name of an enum, whose values are its indexes: the enum, and how
    /// many names it has.
    Each(u16, u16),
}

impl Size {
    /// The number of elements.
    pub fn count(self) -> u16 {
        match self {
            Size::Count(count) | Size::Each(_, count) => count,
        }
    }
}

impl<'a> Context<'a> {
    /// What the length in an array's type stands for.
    pub fn size(&mut self, len: &'a Expr) -> Checked<Size> {
        if let Some(id) = self.enum_named(len) {
            let names = self.enums[usize::from(id)].members.len();
            // Another number of names was reported where the enum is declared.
            let names = names.clamp(1, 256) as u16;
            return Ok(Size::Each(id, names));
        }
        let value = self.eval(len, Type::U16)?;
        if value == 0 || value > 0x4000 {
            return self.error(len.span, "an array has between 1 and 16384 elements");
        }
        Ok(Size::Count(value as u16))
    }

    /// The enum that `value` is the name of.
    fn enum_named(&self, value: &Expr) -> Option<u16> {
        match &value.kind {
            ExprKind::Name(name) => match self.symbol(name) {
                Some(Symbol::Enum(id)) => Some(id),
                _ => None,
            },
            _ => None,
        }
    }

    /// The position of `member` among the names of an enum.
    pub fn member(&mut self, id: u16, member: &Name) -> Checked<usize> {
        let info = &self.enums[usize::from(id)];
        if let Some(at) = info.members.iter().position(|m| *m == member.text) {
            return Ok(at);
        }
        let message = format!("`{}` has no `{}`", info.name, member.text);
        let help = match nearest(&member.text, &info.members) {
            Some(name) => format!("did you mean `{name}`?"),
            None => format!("it has {}", info.members.join(", ")),
        };
        self.error_help(member.span, message, help)
    }

    /// Evaluates the elements of `name`, an array of constants.
    pub fn eval_array(
        &mut self,
        name: &str,
        value: &'a Expr,
        ty: Type,
        size: Size,
    ) -> Checked<Parts<Vec<i32>>> {
        let len = size.count();
        match (&value.kind, size) {
            (ExprKind::Table(entries), Size::Each(id, _)) => {
                self.eval_table(name, value, entries, ty, id)
            }
            (ExprKind::Table(_), Size::Count(_)) => self.error_help(
                value.span,
                format!("`{name}` has a number of elements, so they have no names"),
                "for a value for each name of an enum, write the enum in place of the number",
            ),
            (ExprKind::Array(_), Size::Each(id, _)) => {
                let info = &self.enums[usize::from(id)];
                let first = info.members.first().copied().unwrap_or("Name");
                let message = format!("name each value: `{first}: ..`");
                let help = format!("`{name}` has a value for each `{}`", info.name);
                self.error_help(value.span, message, help)
            }
            (ExprKind::Array(items), _) if items.len() == usize::from(len) => {
                let mut found = Parts::of(ty, Vec::new);
                for item in items {
                    let parts = self.eval_parts(item, ty)?;
                    found = found.zip(parts).map(|(mut all, part)| {
                        all.push(part);
                        all
                    });
                }
                Ok(found)
            }
            (ExprKind::Array(items), _) => self.error(
                value.span,
                format!("expected {len} elements, found {}", items.len()),
            ),
            (ExprKind::Repeat(item, count), _) => {
                self.check_count(count, size)?;
                let item = self.eval_parts(item, ty)?;
                Ok(item.map(|part| vec![part; usize::from(len)]))
            }
            _ => self.error(value.span, "expected the array's elements in `[ ]`"),
        }
    }

    /// Requires the count of `[value; count]` to be what the array's type says.
    fn check_count(&mut self, count: &'a Expr, size: Size) -> Checked<()> {
        let message = match size {
            Size::Each(id, _) if self.enum_named(count) == Some(id) => return Ok(()),
            Size::Each(id, _) => {
                let of = self.enums[usize::from(id)].name;
                format!("the array has a value for each `{of}`: write `; {of}]`")
            }
            Size::Count(len) if self.eval(count, Type::U16)? == i32::from(len) => return Ok(()),
            Size::Count(len) => format!("the array has {len} elements"),
        };
        self.error(count.span, message)
    }

    /// Evaluates `[Name: value, ..]` to the values in the order of the enum. All
    /// that is wrong with the names is reported at once.
    fn eval_table(
        &mut self,
        name: &str,
        value: &Expr,
        entries: &'a [Entry],
        ty: Type,
        id: u16,
    ) -> Checked<Parts<Vec<i32>>> {
        let of = self.enums[usize::from(id)].name;
        let count = self.enums[usize::from(id)].members.len();
        let mut places: Vec<Option<Parts<i32>>> = Vec::new();
        places.resize_with(count, || None);
        let mut result = Ok(());
        // The names of a value that is wrong, which are not missing.
        let mut given = vec![false; count];
        for (index, entry) in entries.iter().enumerate() {
            let parts = self.eval_parts(&entry.value, ty);
            let mut wanted = Vec::new();
            for name in &entry.names {
                match self.member(id, name) {
                    Ok(at) if given[at] => {
                        let message = format!("`{}` is there twice", name.text);
                        result = self.error(name.span, message);
                    }
                    Ok(at) => {
                        given[at] = true;
                        wanted.push(at);
                    }
                    Err(reported) => result = Err(reported),
                }
            }
            if entry.names.is_empty() {
                wanted.extend((0..count).filter(|at| !given[*at]));
                if index + 1 != entries.len() {
                    // What comes after it would be said to be there twice.
                    return self.error(entry.span, "`_` stands for the rest, so it comes last");
                } else if wanted.is_empty() {
                    let message = format!("every `{of}` already has a value");
                    result = self.error(entry.span, message);
                }
                given.fill(true);
            }
            match parts {
                Ok(parts) => wanted.iter().for_each(|at| places[*at] = Some(parts)),
                Err(reported) => result = Err(reported),
            }
        }
        // An unknown name is likely the missing one, misspelt.
        result?;
        self.check_given_names(name, value, id, &given)?;
        let mut found = Parts::of(ty, Vec::new);
        for parts in places.into_iter().flatten() {
            found = found.zip(parts).map(|(mut all, part)| {
                all.push(part);
                all
            });
        }
        Ok(found)
    }

    /// Reports the names of an enum that a table has no value for.
    fn check_given_names(
        &mut self,
        name: &str,
        value: &Expr,
        id: u16,
        given: &[bool],
    ) -> Checked<()> {
        let members = &self.enums[usize::from(id)].members;
        let missing = members.iter().zip(given).filter(|(_, given)| !**given);
        let missing: Vec<String> = missing.map(|(name, _)| format!("`{name}`")).collect();
        if missing.is_empty() {
            return Ok(());
        }
        let listed = missing[..missing.len().min(MAX_LISTED)].join(", ");
        let more = match missing.len().saturating_sub(MAX_LISTED) {
            0 => String::new(),
            more => format!(" and {more} more"),
        };
        let message = format!("`{name}` has no value for {listed}{more}");
        self.error_help(
            value.span,
            message,
            "`_: value` gives one to all the others",
        )
    }
}

/// The name that `written` is likely meant to be: one with at most a third of its
/// letters wrong.
fn nearest<'n>(written: &str, names: &[&'n str]) -> Option<&'n str> {
    // What nobody mistyped is not compared, so that long names cost nothing.
    if written.len() > 64 {
        return None;
    }
    let allowed = (written.chars().count() / 3).max(1);
    let near = names.iter().filter(|name| name.len() <= 64);
    let best = near.map(|name| (edits(written, name), *name)).min()?;
    // One letter is not like any other letter.
    (best.0 <= allowed && best.0 < written.chars().count()).then_some(best.1)
}

/// How many letters have to be added, removed or changed to make `b` of `a`.
fn edits(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.chars().count()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.chars().enumerate() {
            let change = diagonal + usize::from(!x.eq_ignore_ascii_case(&y));
            diagonal = row[j + 1];
            row[j + 1] = change.min(diagonal + 1).min(row[j] + 1);
        }
    }
    row[b.chars().count()]
}
