//! Breakpoints, and the lines they are really on.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::condition::Condition;
use super::image::Table;

/// Where to stop.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Breakpoint {
    /// The source file, as the program names it.
    pub file: String,
    /// The line, from 1.
    pub line: u32,
    /// Stop only if this holds.
    pub condition: Option<Condition>,
}

/// The breakpoints by the address of the statements they stop before.
#[derive(Debug, Default)]
pub(super) struct Breakpoints {
    at: HashMap<usize, Vec<usize>>,
    conditions: Vec<Option<Condition>>,
}

impl Breakpoints {
    /// Those that stop before the statement at `pc`, with their conditions.
    pub fn at(&self, pc: usize) -> impl Iterator<Item = (usize, Option<&Condition>)> {
        let here = self.at.get(&pc).map_or(&[][..], Vec::as_slice);
        here.iter().map(|&i| (i, self.conditions[i].as_ref()))
    }

    /// Takes the place of all breakpoints, and says on which line each is.
    pub fn set(&mut self, table: &Table, breakpoints: &[Breakpoint]) -> Vec<Option<u32>> {
        self.at.clear();
        self.conditions = breakpoints.iter().map(|b| b.condition.clone()).collect();
        let placed = breakpoints.iter().enumerate().map(|(index, wanted)| {
            let file = table.files.iter().position(|f| f == &wanted.file)?;
            let line = line_for(table, file, wanted.line)?;
            for (pc, at) in table.statements() {
                if usize::from(at.file) == file && at.line == line {
                    self.at.entry(pc).or_default().push(index);
                }
            }
            Some(line)
        });
        placed.collect()
    }
}

/// `line` if it has statements, else the next line that has one in the
/// function around it.
fn line_for(table: &Table, file: usize, line: u32) -> Option<u32> {
    let here = |at: rivet_mir::SourceLine| usize::from(at.file) == file;
    if table
        .statements()
        .any(|(_, at)| here(at) && at.line == line)
    {
        return Some(line);
    }
    // The function around a line is the last whose name is on or above it.
    let funcs = table.info.funcs.iter().flatten();
    let header = funcs
        .filter(|f| here(f.at) && f.at.line <= line)
        .map(|f| f.at.line)
        .max()?;
    let inside = table.statements().filter(|&(pc, at)| {
        let func = table.func_at(pc).and_then(|f| table.func(f));
        here(at) && at.line > line && func.is_some_and(|f| f.at.line == header)
    });
    inside.map(|(_, at)| at.line).min()
}
