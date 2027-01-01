//! Arrays and what counts their elements: a number, or the names of an enum. The
//! latter is known only while compiling. In the program, both are the same array.

use rivet_syntax::ast::{Entry, Expr, ExprKind, Name};

use crate::context::{Checked, Context, Reported, Symbol};
use crate::parts::Parts;
use crate::types::Type;

/// How many names a message lists before it only counts the others.
const MAX_LISTED: usize = 5;

/// How many names of an enum a help shows.
const MAX_SHOWN: usize = 32;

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

/// The elements of an array of `ty`, with each part of them apart.
pub fn gathered(ty: Type, elements: impl IntoIterator<Item = Parts<i32>>) -> Parts<Vec<i32>> {
    let mut all = Parts::of(ty, Vec::new);
    for element in elements {
        all = all.zip(element).map(|(mut all, part)| {
            all.push(part);
            all
        });
    }
    all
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
        let help = self.meant(&member.text, info.members.iter().copied());
        let help = help.unwrap_or_else(|| {
            let shown = info.members.len().min(MAX_SHOWN);
            let more = if shown < info.members.len() {
                ", .."
            } else {
                ""
            };
            format!("it has {}{more}", info.members[..shown].join(", "))
        });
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
        let all = self.elements(name, value, size, &mut |cx, item| cx.eval_parts(item, ty))?;
        Ok(gathered(ty, all))
    }

    /// The elements of `name`, an array each of whose values `item` evaluates.
    pub fn elements<T: Clone>(
        &mut self,
        name: &str,
        value: &'a Expr,
        size: Size,
        item: &mut impl FnMut(&mut Self, &'a Expr) -> Checked<T>,
    ) -> Checked<Vec<T>> {
        let len = size.count();
        match (&value.kind, size) {
            (ExprKind::Table(entries), Size::Each(id, _)) => {
                self.eval_table(name, value, entries, id, item)
            }
            (ExprKind::Table(_), Size::Count(_)) => self.error_help(
                value.span,
                format!("`{name}` has a number of elements, so they have no names"),
                "for a value for each name of an enum, write the enum in place of the number",
            ),
            (ExprKind::Array(_) | ExprKind::Computed(_), Size::Each(id, _)) => {
                let info = &self.enums[usize::from(id)];
                let first = info.members.first().copied().unwrap_or("Name");
                let message = format!("name each value: `{first}: ..`");
                let help = format!("`{name}` has a value for each `{}`", info.name);
                self.error_help(value.span, message, help)
            }
            (ExprKind::Array(items), _) if items.len() == usize::from(len) => {
                items.iter().map(|value| item(self, value)).collect()
            }
            (ExprKind::Array(items), _) => self.error(
                value.span,
                format!("expected {len} elements, found {}", items.len()),
            ),
            (ExprKind::Computed(computed), _) => {
                self.eval_computed(value.span, computed, len, item)
            }
            (ExprKind::Repeat(value, count), _) => {
                self.check_count(count, size)?;
                Ok(vec![item(self, value)?; usize::from(len)])
            }
            // It was reported when it was read.
            (ExprKind::Broken, _) => Err(Reported),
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
    fn eval_table<T: Clone>(
        &mut self,
        name: &str,
        value: &Expr,
        entries: &'a [Entry],
        id: u16,
        item: &mut impl FnMut(&mut Self, &'a Expr) -> Checked<T>,
    ) -> Checked<Vec<T>> {
        let of = self.enums[usize::from(id)].name;
        let count = self.enums[usize::from(id)].members.len();
        let mut places: Vec<Option<T>> = Vec::new();
        places.resize_with(count, || None);
        let mut result = Ok(());
        // The names of a value that is wrong, which are not missing.
        let mut given = vec![false; count];
        for (index, entry) in entries.iter().enumerate() {
            let found = item(self, &entry.value);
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
            match found {
                Ok(found) => wanted
                    .iter()
                    .for_each(|at| places[*at] = Some(found.clone())),
                Err(reported) => result = Err(reported),
            }
        }
        // An unknown name is likely the missing one, misspelt.
        result?;
        self.check_given_names(name, value, id, &given)?;
        Ok(places.into_iter().flatten().collect())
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
