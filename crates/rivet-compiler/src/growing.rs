//! Tables of the library that the levels of a program fill, one level after the other.

use rivet_syntax::Span;

use crate::PRELUDE_FILE;
use crate::context::{Context, Symbol};
use crate::program::MAX_TABLE_BYTES;
use crate::types::Type;

/// Tables, and what is in them so far.
pub struct Growing(Vec<Table>);

struct Table {
    name: &'static str,
    ty: Type,
    data: Vec<i32>,
    /// The level with which it became too large.
    crossed: Option<Span>,
}

impl Growing {
    /// Empty tables with these names, whose entries are of these types.
    pub fn new(tables: &[(&'static str, Type)]) -> Growing {
        let empty = |&(name, ty): &(&'static str, Type)| Table {
            name,
            ty,
            data: Vec::new(),
            crossed: None,
        };
        Growing(tables.iter().map(empty).collect())
    }

    /// The end of the table called `name`, which must be one of them.
    fn table(&mut self, name: &str) -> &mut Vec<i32> {
        let found = self.0.iter_mut().find(|table| table.name == name);
        &mut found.expect("the caller knows its tables").data
    }

    pub fn push(&mut self, name: &str, value: i32) {
        self.table(name).push(value);
    }

    pub fn extend(&mut self, name: &str, values: impl IntoIterator<Item = i32>) {
        self.table(name).extend(values);
    }

    /// How many entries a table has.
    pub fn len(&mut self, name: &str) -> i32 {
        self.table(name).len() as i32
    }

    /// Notes that the level at `span` is all in the tables, in case it is the one with
    /// which one of them no longer fits.
    pub fn filled(&mut self, span: Span) {
        for table in &mut self.0 {
            if table.data.len() * table.ty.mir().bytes() as usize > MAX_TABLE_BYTES {
                table.crossed.get_or_insert(span);
            }
        }
    }

    /// Whether one of them was too large when [`filled`](Growing::filled) was last called.
    pub fn is_too_large(&self) -> bool {
        self.0.iter().any(|table| table.crossed.is_some())
    }

    /// Declares the tables for the library.
    pub fn declare(self, cx: &mut Context<'_>) {
        for Table {
            name,
            ty,
            mut data,
            crossed,
        } in self.0
        {
            // No table is empty.
            data.resize(data.len().max(1), 0);
            let len = data.len() as u16;
            let id = cx.table(name.into(), ty.mir(), data);
            if let Some(span) = crossed {
                cx.crossed.insert(id.index(), span);
            }
            let symbol = (Symbol::table(ty, id, len), PRELUDE_FILE);
            cx.symbols.insert(name, symbol);
        }
    }
}
