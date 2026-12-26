//! The rows of the list of calls and the table of systems.

use crate::game::debug::Snapshot;
use rivet_pc::debug::FuncKind;

/// One call that is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallRow {
    /// The function, system or handler.
    pub name: String,
    /// The file's name without folders, and the line.
    pub place: String,
}

/// The calls, the innermost first.
pub fn calls(snapshot: &Snapshot) -> Vec<CallRow> {
    let rows = snapshot.stack.iter().map(|frame| {
        let name = match frame.kind {
            FuncKind::Function => frame.name.clone(),
            FuncKind::Handler => format!("on {}", frame.name),
            FuncKind::System => format!("system {}", frame.name),
        };
        let file = frame.file.rsplit('/').next().unwrap_or(&frame.file);
        CallRow {
            name,
            place: format!("{file}:{}", frame.line),
        }
    });
    rows.collect()
}

/// One row of the table of systems: a system has one for each of its queries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemRow {
    /// The system's number.
    pub system: usize,
    /// Its name, on its first row only.
    pub name: String,
    /// The query, or a dash for a system without one.
    pub query: String,
    /// How many entities the query matches.
    pub matches: String,
    /// The instructions of the last frame, on the first row only.
    pub instructions: String,
    /// Whether the game stops when the system begins.
    pub breaks: bool,
    /// Where choosing the row goes.
    pub file: String,
    /// The line there.
    pub line: u32,
}

/// The systems in the order they run.
pub fn systems(snapshot: &Snapshot) -> Vec<SystemRow> {
    let mut rows = Vec::new();
    for (number, system) in snapshot.systems.iter().enumerate() {
        let first = SystemRow {
            system: number,
            name: system.name.clone(),
            query: "–".to_owned(),
            matches: String::new(),
            instructions: system.instructions.to_string(),
            breaks: system.breaks,
            file: system.file.clone(),
            line: system.line,
        };
        if system.queries.is_empty() {
            rows.push(first);
            continue;
        }
        for (index, query) in system.queries.iter().enumerate() {
            let mut row = first.clone();
            row.query.clone_from(&query.text);
            row.matches = query.matches.to_string();
            row.line = query.line;
            if index == 0 {
                row.line = system.line;
            } else {
                row.name.clear();
                row.instructions.clear();
                row.breaks = false;
            }
            rows.push(row);
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::debugger::tests::frame;
    use rivet_pc::debug::{Query, System};

    #[test]
    fn a_system_has_a_row_for_each_query() {
        let query = |text: &str, line| Query {
            text: text.to_owned(),
            line,
            matches: 1,
        };
        let system = |name: &str, queries| System {
            name: name.to_owned(),
            file: "src/main.rv".to_owned(),
            line: 10,
            conditional: false,
            queries,
            instructions: 42,
            breaks: true,
        };
        let snapshot = Snapshot {
            stack: vec![frame("catch", 41)],
            systems: vec![
                system("catch", vec![query("(A)", 11), query("(B)", 12)]),
                system("show", Vec::new()),
            ],
            ..Snapshot::default()
        };
        let rows = systems(&snapshot);
        let told: Vec<(usize, &str, &str, &str, u32)> = rows
            .iter()
            .map(|r| (r.system, &*r.name, &*r.query, &*r.instructions, r.line))
            .collect();
        assert_eq!(
            told,
            [
                (0, "catch", "(A)", "42", 10),
                (0, "", "(B)", "", 12),
                (1, "show", "–", "42", 10)
            ]
        );
        assert_eq!(
            calls(&snapshot),
            [CallRow {
                name: "system catch".to_owned(),
                place: "main.rv:41".to_owned()
            }]
        );
    }
}
