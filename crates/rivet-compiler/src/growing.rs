//! Tables of the library that the levels of a program fill, one level after the other.

use rivet_mir::Kind;
use rivet_syntax::Span;

use crate::PRELUDE_FILE;
use crate::context::{Context, Symbol};
use crate::program::table_entries;
use crate::types::Type;

/// Tables, and what is in them so far.
pub struct Growing {
    project: Kind,
    tables: Vec<Table>,
}

struct Table {
    name: &'static str,
    ty: Type,
    data: Vec<i32>,
    /// The level with which it became too large.
    crossed: Option<Span>,
}

impl Growing {
    /// Empty tables of a kind of project with these names, whose entries are of these types.
    pub fn new(project: Kind, tables: &[(&'static str, Type)]) -> Growing {
        let empty = |&(name, ty): &(&'static str, Type)| Table {
            name,
            ty,
            data: Vec::new(),
            crossed: None,
        };
        let tables = tables.iter().map(empty).collect();
        Growing { project, tables }
    }

    /// The end of the table called `name`, which must be one of them.
    fn table(&mut self, name: &str) -> &mut Vec<i32> {
        let found = self.tables.iter_mut().find(|table| table.name == name);
        &mut found.expect("the caller knows its tables").data
    }

    pub fn push(&mut self, name: &str, value: i32) {
        self.table(name).push(value);
    }

    pub fn extend(&mut self, name: &str, values: impl IntoIterator<Item = i32>) {
        self.table(name).extend(values);
    }

    /// The entries of a table.
    pub fn of(&self, name: &str) -> &[i32] {
        let found = self.tables.iter().find(|table| table.name == name);
        &found.expect("the caller knows its tables").data
    }

    /// How many entries a table has.
    pub fn len(&self, name: &str) -> i32 {
        self.of(name).len() as i32
    }

    /// Notes that the level at `span` is all in the tables, in case it is the one with
    /// which one of them no longer fits.
    pub fn filled(&mut self, span: Span) {
        for table in &mut self.tables {
            if table.data.len() > table_entries(self.project, table.ty.mir().bytes()) {
                table.crossed.get_or_insert(span);
            }
        }
    }

    /// Whether one of them was too large when [`filled`](Growing::filled) was last called.
    pub fn is_too_large(&self) -> bool {
        self.tables.iter().any(|table| table.crossed.is_some())
    }

    /// Declares the tables for the library.
    pub fn declare(self, cx: &mut Context<'_>) {
        for Table {
            name,
            ty,
            mut data,
            crossed,
        } in self.tables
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
