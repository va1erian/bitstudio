//! Tables and variables.

use rivet_mir::{Global, Program, Ty};

use crate::link::REACH;
use crate::{Item, Section};

/// The bytes of a global, with those up to the next word.
fn size(global: &Global) -> u32 {
    let bytes = global.ty.bytes() * u32::from(global.len.unwrap_or(1));
    bytes.next_multiple_of(4)
}

/// Whether a global does not begin with zeros only.
fn has_data(global: &Global) -> bool {
    global.init.iter().any(|value| *value != 0)
}

/// The globals with or without data, the smallest first.
fn by_size(program: &Program, data: bool) -> Vec<usize> {
    let all = program.globals.iter().enumerate();
    let mut found: Vec<usize> = all
        .filter(|(_, g)| has_data(g) == data)
        .map(|(i, _)| i)
        .collect();
    found.sort_by_key(|&id| size(&program.globals[id]));
    found
}

/// Which globals the global pointer reaches: the smallest ones on either side of it.
pub fn near(program: &Program) -> Vec<bool> {
    let mut near = vec![false; program.globals.len()];
    for data in [false, true] {
        let mut end = 0;
        for id in by_size(program, data) {
            end += size(&program.globals[id]);
            near[id] = end <= REACH;
        }
    }
    near
}

fn bytes(ty: Ty, values: &[i32]) -> Vec<u8> {
    let bytes = values.iter().map(|value| value.to_le_bytes());
    let each = ty.bytes() as usize;
    bytes.flat_map(|b| b.into_iter().take(each)).collect()
}

/// The constant tables, as `t<n>`.
pub fn tables(program: &Program, out: &mut Vec<Item>) {
    for (id, table) in program.tables.iter().enumerate() {
        out.push(Item::Align(4));
        out.push(Item::Label(format!("t{id}")));
        out.push(Item::Bytes(bytes(table.ty, &table.data)));
    }
    out.push(Item::Align(4));
}

/// The variables, as `g<n>`, so that those that [`near`] has found are close to the
/// global pointer, which is between the two sections.
pub fn globals(program: &Program, out: &mut Vec<Item>) {
    out.push(Item::Section(Section::Data));
    for id in by_size(program, true).into_iter().rev() {
        let global = &program.globals[id];
        let data = bytes(global.ty, &global.init);
        let rest = size(global) - data.len() as u32;
        out.push(Item::Label(format!("g{id}")));
        out.push(Item::Bytes(data));
        out.push(Item::Space(rest));
    }
    out.push(Item::Section(Section::Bss));
    for id in by_size(program, false) {
        out.push(Item::Label(format!("g{id}")));
        out.push(Item::Space(size(&program.globals[id])));
    }
}
