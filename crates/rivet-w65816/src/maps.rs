//! What `runtime/maps.s` reads maps with.

use std::fmt::Write as _;

use rivet_mir::assets::MapTables;
use rivet_mir::{Program, TableId};

use crate::codegen::table_label;

/// What a line does with one of its cells.
const CELL: &str = include_str!("runtime/map_cell.s");

/// What is different between lines to the right and lines down.
struct Way {
    /// Goes on to the next cell in the shadow maps.
    next: &'static str,
    /// Notes that the cell at offset Y became A.
    note: &'static str,
    /// Goes on after the last cell before an edge of the playfield.
    edge: &'static str,
}

const RIGHT: Way = Way {
    next: "    iny
    iny
",
    note: "    inc.b LINE_CHANGED
",
    edge: "    jmp @right_edge
",
};

const DOWN: Way = Way {
    next: "    tya
    clc
    adc #64
    tay
",
    note: "    ldx.b LINE_LIST
    sta.w CELLS+2,x
    tya
    lsr                 ; Y is even: the carry is clear from here on
    eor #CELL_VRAM      ; never 0
    sta.w CELLS,x
    txa
    adc #4
    sta.b LINE_LIST
",
    edge: "    jmp @down_edge
",
};

/// The code in place of the comments of `runtime/maps.s` and `runtime/map_cell.s` that
/// say `read` and `cell`, in a program that shows maps.
pub(crate) struct Readers {
    places: Vec<String>,
    blocks: Vec<String>,
    cells: Vec<String>,
}

impl Readers {
    pub fn new(program: &Program) -> Option<Readers> {
        let maps = program.assets.maps.filter(|_| program.draws_maps())?;
        let labels = |pool: &[TableId]| {
            let used = MapTables::used(pool, &program.tables);
            used.iter().map(|id| table_label(id.index())).collect()
        };
        Some(Readers {
            places: labels(&maps.places),
            blocks: labels(&maps.blocks),
            cells: labels(&maps.cells),
        })
    }

    /// `text` with the code. Each piece has labels of its own.
    pub fn write_into(&self, text: &str) -> String {
        let mut out = String::new();
        for (number, line) in text.lines().enumerate() {
            match line {
                "; read place" => out.push_str(&reader(&self.places, 0, &number.to_string())),
                "; cell 0 right" => out.push_str(&self.cell(0, &RIGHT, "a")),
                "; cell 1 right" => out.push_str(&self.cell(1, &RIGHT, "b")),
                "; cell 0 down" => out.push_str(&self.cell(0, &DOWN, "c")),
                "; cell 2 down" => out.push_str(&self.cell(2, &DOWN, "d")),
                _ => {
                    let _ = writeln!(out, "{line}");
                }
            }
        }
        out
    }

    /// The code for the cell that is `after` the first one of the line in its block, and
    /// for going on to the next. Its labels end in `name`.
    fn cell(&self, after: usize, way: &Way, name: &str) -> String {
        let mut out = String::new();
        for line in CELL.lines() {
            match line {
                "; read block" => out.push_str(&reader(&self.blocks, after, &format!("b{name}"))),
                "; read cell" => out.push_str(&reader(&self.cells, 0, &format!("c{name}"))),
                "; next" => out.push_str(way.next),
                "; note change" => out.push_str(way.note),
                "; at edge" => out.push_str(way.edge),
                _ => {
                    let _ = writeln!(out, "{}", line.replace('~', &format!("_{name}")));
                }
            }
        }
        out
    }
}

/// Loads the number that is `after` number A of a pool into A, both in the same table.
/// Twice the number is an offset of 17 bits, whose upper two, the carry and the sign, say
/// in which table it is. The labels end in `name`.
fn reader(tables: &[String], after: usize, name: &str) -> String {
    let load = |table: usize| {
        let before = if table % 2 == 1 { "-$8000" } else { "" };
        format!("    lda.l {}{before}+{},x\n", tables[table], after * 2)
    };
    // One of two tables next to each other.
    let pair = |first: usize| {
        if first + 1 == tables.len() {
            return load(first);
        }
        format!(
            "    bmi @odd{first}_{name}\n{}    bra @read_{name}\n@odd{first}_{name}:\n{}",
            load(first),
            load(first + 1)
        )
    };
    let mut out = String::from("    asl\n    tax\n");
    if tables.len() > 2 {
        let _ = write!(
            out,
            "    bcs @upper_{name}\n{}    bra @read_{name}\n@upper_{name}:\n    txa\n{}",
            pair(0),
            pair(2)
        );
    } else {
        out.push_str(&pair(0));
    }
    let _ = writeln!(out, "@read_{name}:");
    out
}
