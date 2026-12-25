//! What the Debugger panel says about a stopped or running game, built from a
//! [`Snapshot`] without any widgets.
//!
//! The window's lists and the game's can be out of step for a moment, so every
//! number from a snapshot is looked up, never indexed.

mod tables;
mod trees;
pub mod watches;

pub use tables::{CallRow, SystemRow, calls, systems};
pub use trees::{Node, Opened, entities, variables, watch_list};

use crate::game::debug::Snapshot;
use rivet_pc::debug::{Breakpoint, Frame, Reason, Watch};

/// Whether the program is stopped where it can go on from.
pub fn resumable(snapshot: &Snapshot) -> bool {
    !matches!(snapshot.stopped, None | Some(Reason::Failed(_)))
}

/// The line the program is stopped at.
pub fn stopped_at(snapshot: &Snapshot) -> Option<&Frame> {
    snapshot.stopped.as_ref()?;
    snapshot.stack.first()
}

/// The state of the game in plain words. `breakpoints` and `watches` are those
/// last given to the debugger, whose numbers the snapshot uses.
pub fn state_line(snapshot: &Snapshot, breakpoints: &[Breakpoint], watches: &[Watch]) -> String {
    let Some(reason) = &snapshot.stopped else {
        return "Running".to_owned();
    };
    let place = stopped_at(snapshot).map(|f| format!("{}:{}", f.file, f.line));
    let at = match &place {
        Some(place) => format!("Stopped at {place}"),
        None => "Stopped".to_owned(),
    };
    match reason {
        Reason::Breakpoint(_) => format!("{at} (breakpoint)"),
        Reason::Step => format!("{at} (step)"),
        Reason::Pause => format!("{at} (paused)"),
        Reason::System(number) => match snapshot.systems.get(*number) {
            Some(system) => format!("{at} (`{}` begins)", system.name),
            None => format!("{at} (a system begins)"),
        },
        Reason::BadCondition { breakpoint, error } => {
            let condition = breakpoints
                .get(*breakpoint)
                .and_then(|b| b.condition.as_ref());
            match condition {
                Some(condition) => format!("{at}: the condition `{condition}` failed: {error}"),
                None => format!("{at}: a condition failed: {error}"),
            }
        }
        Reason::Changed { watch, from, to } => {
            let name = watches.get(*watch).map(|w| w.path.to_string());
            let name = name.unwrap_or_else(|| "A watched value".to_owned());
            format!("{name} changed from {from} to {to}. {at}")
        }
        // The machine's message usually begins with the place itself.
        Reason::Failed(error) => match (place, stopped_at(snapshot)) {
            (_, Some(frame)) if error.0.starts_with(&format!("{}:", frame.file)) => {
                format!("Error at {error}")
            }
            (Some(place), _) => format!("Error at {place}: {error}"),
            _ => format!("Error: {error}"),
        },
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use rivet_machine::MachineError;
    use rivet_pc::debug::{Condition, FuncKind, Path};

    /// A frame of the stack in `src/main.rv`.
    pub fn frame(name: &str, line: u32) -> Frame {
        Frame {
            func: 0,
            name: name.to_owned(),
            kind: FuncKind::System,
            file: "src/main.rv".to_owned(),
            line,
        }
    }

    fn stopped(reason: Reason) -> Snapshot {
        Snapshot {
            stopped: Some(reason),
            stack: vec![frame("catch", 41)],
            ..Snapshot::default()
        }
    }

    #[test]
    fn every_reason_is_told_in_words() {
        let condition = Condition::parse("hero.x > 1").unwrap();
        let breakpoints = [Breakpoint {
            file: "src/main.rv".to_owned(),
            line: 41,
            condition: Some(condition),
        }];
        let watches = [Watch {
            path: Path::parse("score").unwrap(),
            stop: true,
        }];
        let told = |reason| state_line(&stopped(reason), &breakpoints, &watches);
        assert_eq!(
            told(Reason::Breakpoint(0)),
            "Stopped at src/main.rv:41 (breakpoint)"
        );
        assert_eq!(told(Reason::Step), "Stopped at src/main.rv:41 (step)");
        assert_eq!(told(Reason::Pause), "Stopped at src/main.rv:41 (paused)");
        assert_eq!(
            told(Reason::System(7)),
            "Stopped at src/main.rv:41 (a system begins)"
        );
        let changed = Reason::Changed {
            watch: 0,
            from: "0".to_owned(),
            to: "1".to_owned(),
        };
        assert_eq!(
            told(changed),
            "score changed from 0 to 1. Stopped at src/main.rv:41"
        );
        let bad = Reason::BadCondition {
            breakpoint: 0,
            error: "there is no `hero`".to_owned(),
        };
        assert_eq!(
            told(bad),
            "Stopped at src/main.rv:41: the condition `hero.x > 1` failed: there is no `hero`"
        );
        let failed = Reason::Failed(MachineError("index 9 of 4".to_owned()));
        assert_eq!(told(failed), "Error at src/main.rv:41: index 9 of 4");
    }

    #[test]
    fn numbers_the_window_does_not_know_and_no_stack_are_no_problem() {
        let mut snapshot = stopped(Reason::Changed {
            watch: 3,
            from: "a".to_owned(),
            to: "b".to_owned(),
        });
        snapshot.stack.clear();
        assert_eq!(
            state_line(&snapshot, &[], &[]),
            "A watched value changed from a to b. Stopped"
        );
        snapshot.stopped = Some(Reason::BadCondition {
            breakpoint: 9,
            error: "no".to_owned(),
        });
        assert_eq!(
            state_line(&snapshot, &[], &[]),
            "Stopped: a condition failed: no"
        );
        assert_eq!(state_line(&Snapshot::default(), &[], &[]), "Running");
        assert!(!resumable(&Snapshot::default()));
        assert!(resumable(&snapshot));
    }
}
