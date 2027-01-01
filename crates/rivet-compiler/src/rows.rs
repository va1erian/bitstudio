//! Sheets of tiles where a program holds several alike: in an array, or as what a function gets.
//!
//! The name of a sheet with one palette is its first cell, as its cells are consecutive and
//! counting is fast. That depends on the picture, which a program should not have to know. So
//! where `tiles` are wanted, such a name becomes a place in the table of cells like any other.
//! Only the sheets that may be held so have them there.

use std::collections::HashSet;

use rivet_mir::Expr as Mir;
use rivet_syntax::ast::{Block, Expr, ExprKind, File, Item, StmtKind, TypeRef};

use crate::context::Context;
use crate::lower::Value;
use crate::parts::Parts;
use crate::types::Type;

/// A sheet whose name is its first cell.
pub struct Row {
    pub first: i32,
    /// Where its cells are in the table of them.
    pub place: i32,
}

/// The sheets that a program may hold as `tiles`. The others do without a place, for the table of
/// cells has an end, and every place takes room in the ROM.
pub enum Listed {
    /// Something can get any sheet while the game runs.
    All,
    /// Only tables and constants hold sheets, and these are the names in them.
    Named(HashSet<String>),
}

impl Listed {
    pub fn of(trees: &[File]) -> Listed {
        let is_sheet = |ty: &TypeRef| ty.name.text == "tiles";
        let mut names = HashSet::new();
        for item in trees.iter().flat_map(|file| &file.items) {
            let gets_any = match item {
                Item::Let(variable) if variable.ty.as_ref().is_some_and(is_sheet) => {
                    name_all(&variable.value, &mut names);
                    variable.mutable
                }
                Item::Struct(_, fields) => fields.iter().any(|field| is_sheet(&field.ty)),
                // The prelude has a function of this kind for every program.
                Item::Function(function) => {
                    let own = !function.name.text.starts_with("__");
                    own && function.params.iter().any(|param| is_sheet(&param.ty))
                }
                _ => false,
            };
            if gets_any {
                return Listed::All;
            }
        }
        Listed::Named(names)
    }

    pub fn has(&self, sheet: &str) -> bool {
        match self {
            Listed::All => true,
            Listed::Named(names) => names.contains(sheet),
        }
    }
}

/// Adds the names that a value is made of.
fn name_all(value: &Expr, names: &mut HashSet<String>) {
    match &value.kind {
        ExprKind::Name(name) => {
            names.insert(name.clone());
        }
        ExprKind::Array(values) => values.iter().for_each(|value| name_all(value, names)),
        ExprKind::Table(entries) => entries.iter().for_each(|e| name_all(&e.value, names)),
        ExprKind::Repeat(value, _) => name_all(value, names),
        ExprKind::Computed(computed) => name_all_in(&computed.body, names),
        ExprKind::Block(block) => name_all_in(block, names),
        ExprKind::If(_, then, other) => {
            name_all_in(then, names);
            other.iter().for_each(|other| name_all(other, names));
        }
        ExprKind::Match(_, arms) => arms.iter().for_each(|arm| name_all(&arm.body, names)),
        _ => {}
    }
}

/// Adds the names that the value of a block can be made of: its `let`s and what ends it.
fn name_all_in(block: &Block, names: &mut HashSet<String>) {
    for stmt in &block.stmts {
        if let StmtKind::Let { value, .. } = &stmt.kind {
            name_all(value, names);
        }
    }
    block.tail.iter().for_each(|tail| name_all(tail, names));
}

impl Context<'_> {
    /// `value`, or the sheet that `expr` names if it is the first cell of one.
    pub fn listed(&self, expr: &Expr, value: Value) -> Value {
        let ExprKind::Name(name) = &expr.kind else {
            return value;
        };
        // A variable of the program may have the name of a sheet.
        match (self.rows.get(name.as_str()), &value.parts) {
            (Some(row), Parts::One(Mir::Const(cell, _))) if *cell == row.first => {
                Value::constant(Type::Sheet, row.place)
            }
            _ => value,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Listed;

    fn listed(source: &str) -> Listed {
        let (file, problems) = rivet_syntax::parse(0, source);
        assert!(problems.is_empty(), "{problems:?}");
        Listed::of(&[file])
    }

    /// Emberfall has almost as many cells as the table can hold, one table of sheets, and functions
    /// that give one of those.
    #[test]
    fn only_the_sheets_of_a_table_are_listed() {
        let listed = listed(
            "let SHEETS: [tiles; Area] = [Wood | Cave: TREES, _: ROOFS];
            let ONE: tiles = LAKE;
            let OTHER = DESERT;
            fn sheet_of(area: Area) -> tiles { SHEETS[area] }",
        );
        assert!(
            ["TREES", "ROOFS", "LAKE"]
                .iter()
                .all(|name| listed.has(name))
        );
        assert!(!listed.has("DESERT"));
    }

    #[test]
    fn whatever_can_get_any_sheet_has_all_listed() {
        for source in [
            "fn paint(sheet: tiles) {}",
            "struct Ground { sheet: tiles }",
            "let mut ground: tiles = TREES;",
        ] {
            assert!(listed(source).has("DESERT"), "{source}");
        }
    }
}
