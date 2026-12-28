//! Sheets of tiles where a program holds several alike: in an array, or as what a function gets.
//!
//! The name of a sheet with one palette is its first cell, as its cells are consecutive and
//! counting is fast. That depends on the picture, which a program should not have to know. So
//! where `tiles` are wanted, such a name becomes a place in the table of cells like any other.
//! Only programs that name the type have them there.

use rivet_mir::Expr as Mir;
use rivet_syntax::ast::{Expr, ExprKind, File, Item, TypeRef};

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

/// Whether something in the program that is declared with a type has the type `tiles`.
pub fn are_wanted(trees: &[File]) -> bool {
    let is_sheet = |ty: &TypeRef| ty.name.text == "tiles";
    trees
        .iter()
        .flat_map(|file| &file.items)
        .any(|item| match item {
            Item::Let(variable) => variable.ty.as_ref().is_some_and(is_sheet),
            Item::Struct(_, fields) => fields.iter().any(|field| is_sheet(&field.ty)),
            // The prelude has a function of this kind for every program.
            Item::Function(function) => {
                let own = !function.name.text.starts_with("__");
                own && function.params.iter().any(|param| is_sheet(&param.ty))
            }
            _ => false,
        })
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
