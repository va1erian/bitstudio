//! The stack and the variables.

use rivet_mir::debug::FuncKind;

use super::debugger::Debugger;
use super::path::Path;
use super::value::Variable;
use super::view::Scope;

/// A function of the program that is running or waits for a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Its number in the program.
    pub func: usize,
    /// Its name; for a handler, that of the event.
    pub name: String,
    /// What it is.
    pub kind: FuncKind,
    /// The source file.
    pub file: String,
    /// The line it is at; for a caller, that of its call.
    pub line: u32,
}

/// Where a frame of the program is, and how deep.
#[derive(Clone, Copy)]
pub(super) struct Position {
    pub func: usize,
    pub line: u32,
    pub depth: usize,
}

impl Debugger {
    /// The frames of the program, the innermost first.
    pub(super) fn positions(&self) -> Vec<Position> {
        let Some(current) = self.current else {
            return Vec::new();
        };
        let returns = self.machine.vm().returns();
        let depth = returns.len();
        let callers = returns.rev().enumerate();
        let callers = callers.map(|(up, pc)| (pc.saturating_sub(1), depth - 1 - up));
        std::iter::once((current, depth))
            .chain(callers)
            .filter_map(|(pc, depth)| {
                let func = self.table.func_at(pc)?;
                let debug = self.table.func(func)?;
                let at = self.machine.image().line_at(pc);
                let line = at.map_or(debug.at.line, |at| at.line);
                Some(Position { func, line, depth })
            })
            .collect()
    }

    fn scope(&self, frame: usize) -> Scope {
        self.positions().get(frame).map(|p| (p.func, p.line))
    }

    /// The functions of the program that are open, the innermost first. The
    /// library's are left out, so between frames there may be none.
    pub fn stack(&self) -> Vec<Frame> {
        let frames = self.positions().into_iter().filter_map(|position| {
            let debug = self.table.func(position.func)?;
            let file = self.table.files.get(usize::from(debug.at.file));
            Some(Frame {
                func: position.func,
                name: debug.name.clone(),
                kind: debug.kind,
                file: file.cloned().unwrap_or_default(),
                line: position.line,
            })
        });
        frames.collect()
    }

    /// The names that can be seen in a frame of [`Debugger::stack`].
    pub fn locals(&self, frame: usize) -> Vec<Variable> {
        let view = self.view();
        let Some(scope @ (func, _)) = self.scope(frame) else {
            return Vec::new();
        };
        view.locals(Some(scope))
            .into_iter()
            .map(|local| {
                let path = Path::Name(local.name.clone());
                match view.local(func, local) {
                    Ok(place) => view.variable(local.name.clone(), path, &place, true),
                    // A component that its entity has lost.
                    Err(message) => Variable {
                        name: local.name.clone(),
                        path: path.to_string(),
                        value: message,
                        children: Vec::new(),
                        elements: None,
                    },
                }
            })
            .collect()
    }

    /// The program's variables outside functions, structs as groups.
    pub fn globals(&self) -> Vec<Variable> {
        let view = self.view();
        let mut names: Vec<&str> = Vec::new();
        for global in &view.table.info.globals {
            let name = global.name.split('.').next().unwrap_or(&global.name);
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names
            .into_iter()
            .filter_map(|name| {
                let place = view.global(name)?;
                let path = Path::Name(name.to_owned());
                Some(view.variable(name.to_owned(), path, &place, true))
            })
            .collect()
    }

    /// The value of `path` as seen from a frame of [`Debugger::stack`]; with no
    /// such frame, only globals and entities can be seen.
    ///
    /// # Errors
    ///
    /// A message for the user when there is no such value.
    pub fn evaluate(&self, path: &Path, frame: usize) -> Result<Variable, String> {
        let view = self.view();
        let place = view.resolve(self.scope(frame), path)?;
        Ok(view.variable(path.to_string(), path.clone(), &place, true))
    }
}
