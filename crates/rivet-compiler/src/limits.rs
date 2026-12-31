//! Tables that grew too large, and the declaration that made them so.
//!
//! Who adds to a table says so with [`Context::filled`]. Whether it is too large
//! only shows in the whole program, and [`tables`] reports it then.

use rivet_mir::{Kind, TableId};
use rivet_syntax::Span;

use crate::context::Context;
use crate::program::{MAX_ENTRIES, table_entries};
use crate::spill::{TABLE_ENTRIES, TABLES};

/// How many variables and tables a program can have, each field of a struct being one. It is
/// more than fits any machine, and leaves some of the 16-bit numbers to the library.
const MAX_VARIABLES: usize = 32768;

/// The same for the variables of a function, whose numbers have 16 bits too.
const MAX_LOCALS: usize = 65535;

impl Context<'_> {
    /// Reports the declaration at `span` if the variables it added, for which there were
    /// `before` variables and tables, are the first that are too many.
    pub fn counted(&mut self, before: usize, span: Span) {
        if before <= MAX_VARIABLES && self.stored() > MAX_VARIABLES {
            let message = format!(
                "a program has at most {MAX_VARIABLES} variables, the fields of structs included"
            );
            let _ = self.error::<()>(span, message);
        }
    }

    /// How many variables and tables there are.
    pub fn stored(&self) -> usize {
        self.globals.len() + self.tables.len()
    }

    /// Reports the function at `span` if it has too many variables.
    pub fn count_locals(&mut self, count: usize, span: Span) {
        if count > MAX_LOCALS {
            let message = format!(
                "a function has at most {MAX_LOCALS} variables, the fields of structs included"
            );
            let _ = self.error::<()>(span, message);
        }
    }

    /// Notes that the declaration at `span` added to a table, in case it is the
    /// one with which the table no longer fits. A pool that goes over several
    /// tables is all in its first one until it is split.
    pub fn filled(&mut self, table: TableId, span: Span) {
        let index = table.index();
        let most = if self.pools.spill.is_first(index) {
            TABLES * TABLE_ENTRIES
        } else {
            table_entries(self.target.kind(), self.tables[index].ty.bytes())
        };
        if self.tables[index].data.len() > most {
            self.crossed.entry(index).or_insert(span);
        }
    }
}

/// Reports every table that no machine can index, at the declaration that
/// crossed the limit.
pub fn tables(cx: &mut Context<'_>) {
    let project = cx.target.kind();
    let most = match project {
        Kind::Flat => "32 KiB".to_owned(),
        Kind::Space => format!("{MAX_ENTRIES} numbers in a table"),
    };
    for index in 0..cx.tables.len() {
        let table = &cx.tables[index];
        if table.data.len() <= table_entries(project, table.ty.bytes()) {
            continue;
        }
        let too_large = |what: &str| format!("{what} take more than {most}");
        let message = cx.pools.spill.too_large(index).unwrap_or_else(|| {
            too_large(match index {
                1 => "the maps",
                2 => "the sounds",
                4 => "the gradients, waves and spotlights",
                _ if table.name == "__STEPS" => "the sounds",
                _ if table.name.starts_with("__THING") || table.name == "__LEVELS" => {
                    "the things of the levels"
                }
                _ if table.name.starts_with("__PIECE") => "the meshes put in the levels",
                _ if table.name.starts_with("__FLOOR") => "the floors of the levels",
                _ if table.name.starts_with("__WALL") => "the walls of the levels",
                _ if table.name.starts_with("__SQUARE") => "the squares of the levels",
                _ if ["__POSE_", "__STANCE_", "__TURN_", "__PLACE_"]
                    .iter()
                    .any(|of| table.name.starts_with(of)) =>
                {
                    "the poses of the figures"
                }
                _ => &table.name,
            })
        });
        let pool = cx.pools.spill.first_of(index);
        let span = cx.crossed.get(&pool).copied().unwrap_or(Span::default());
        let _ = cx.error::<()>(span, message);
    }
}
