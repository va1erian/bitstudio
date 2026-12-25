//! What the panel shows, for tests.

use crate::model::debugger::Node;
use crate::report::DebugState;
use crate::ui::state::Studio;

fn rows(nodes: &[Node]) -> Vec<String> {
    let mut above = Vec::new();
    let visible = nodes.iter().filter(|node| node.visible(&mut above));
    visible
        .map(|node| format!("{}{}", "  ".repeat(node.depth.into()), node.label))
        .collect()
}

impl Studio {
    pub(in crate::ui) fn debug_report(&self) -> DebugState {
        let shown = &self.debugger.shown;
        let widgets = &self.widgets.debugger;
        let entity = widgets.entities.get().selected();
        let watches = shown.watches.iter().map(|node| {
            let tick = if node.checked { "x" } else { " " };
            format!("[{tick}] {}", node.label)
        });
        let systems = shown.systems.iter().map(|row| {
            let tick = if row.breaks { "*" } else { "" };
            let cells = [&*row.name, &row.query, &row.matches, &row.instructions];
            format!("{tick}{}", cells.join("|"))
        });
        DebugState {
            state: shown.state.clone(),
            calls: shown
                .calls
                .iter()
                .map(|call| format!("{} {}", call.name, call.place))
                .collect(),
            call: widgets.calls.get().selected(),
            variables: rows(&shown.variables),
            watches: watches.collect(),
            watch: widgets.watches.get().selected(),
            problem: shown.problem.clone(),
            entities: rows(&shown.entities),
            entity: entity
                .and_then(|row| shown.entities.get(row))
                .map(|node| node.label.clone()),
            systems: systems.collect(),
            marked: self
                .stop_mark()
                .map(|(file, line)| format!("{file}:{line}")),
            sent: self
                .debugger
                .sent
                .borrow()
                .iter()
                .map(|command| format!("{command:?}"))
                .collect(),
        }
    }
}
