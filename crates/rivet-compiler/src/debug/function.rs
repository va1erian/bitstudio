//! What is recorded while one function is lowered.
//!
//! # When a name has its value
//!
//! A debugger knows where it is by the line of the statement last begun, so
//! ranges are made of those lines. A name has its value from the lowest to the
//! highest line of the statements that are lowered *after* it is declared and
//! before its scope ends. So a `let` over several lines counts from the line
//! after it, a loop's or a query's names from the first line of the body, and
//! whatever is used on the line that declares it (`for i in 0..3 { f(i); }`,
//! `let x = 1; f(x);`) includes that line. A name after which no statement
//! begins is left out. Parameters have their value in the whole function.

use rivet_mir::SourceLine;
use rivet_mir::debug::{FuncDebug, FuncKind, LocalInfo, LocalKind, QueryInfo};

/// What is known of one function once it is lowered.
pub struct Recorded {
    pub func: FuncDebug,
    /// The loops over entities written in it, in source order.
    pub queries: Vec<QueryInfo>,
}

/// A name whose scope may still be open.
struct Pending {
    name: String,
    kind: LocalKind,
    begins: bool,
    /// How many statements had begun when it was declared.
    after: usize,
    lines: Option<(u32, u32)>,
}

/// Follows the lowering of a function.
pub struct FunctionRecorder {
    /// The line of each statement, in the order they are lowered.
    begun: Vec<u32>,
    locals: Vec<Pending>,
    /// The names of each open scope; the first holds the parameters.
    open: Vec<Vec<usize>>,
    /// With where they are written, as arms are not lowered in source order.
    queries: Vec<(u32, QueryInfo)>,
}

impl Default for FunctionRecorder {
    fn default() -> Self {
        FunctionRecorder {
            begun: Vec::new(),
            locals: Vec::new(),
            open: vec![Vec::new()],
            queries: Vec::new(),
        }
    }
}

impl FunctionRecorder {
    /// A statement on `line` begins.
    pub fn statement(&mut self, line: u32) {
        self.begun.push(line);
    }

    /// A scope begins.
    pub fn enter(&mut self) {
        self.open.push(Vec::new());
    }

    /// The innermost scope ends, and with it its names.
    pub fn leave(&mut self) {
        for index in self.open.pop().unwrap_or_default() {
            let local = &mut self.locals[index];
            let after = &self.begun[local.after..];
            let ends = after.iter().min().zip(after.iter().max());
            local.lines = ends.map(|(first, last)| (*first, *last));
        }
    }

    /// A name is declared in the innermost scope, as one or more parts with names of their own.
    pub fn declare(&mut self, parts: impl IntoIterator<Item = (String, LocalKind)>) {
        let Some(scope) = self.open.last_mut() else {
            return;
        };
        for (index, (name, kind)) in parts.into_iter().enumerate() {
            scope.push(self.locals.len());
            self.locals.push(Pending {
                name,
                kind,
                begins: index == 0,
                after: self.begun.len(),
                lines: None,
            });
        }
    }

    /// A query that is written `start` bytes into the file.
    pub fn query(&mut self, start: u32, query: QueryInfo) {
        self.queries.push((start, query));
    }

    /// The function is lowered: all its scopes but the parameters' have ended.
    pub fn finish(mut self, name: &str, kind: FuncKind, at: SourceLine) -> Recorded {
        let last = self.begun.iter().copied().fold(at.line, u32::max);
        for index in self.open.pop().unwrap_or_default() {
            self.locals[index].lines = Some((at.line, last));
        }
        self.queries.sort_by_key(|(start, _)| *start);
        let locals = self.locals.into_iter().filter_map(|local| {
            local.lines.map(|lines| LocalInfo {
                name: local.name,
                kind: local.kind,
                begins: local.begins,
                lines,
            })
        });
        Recorded {
            func: FuncDebug {
                name: name.into(),
                kind,
                at,
                locals: locals.collect(),
            },
            queries: self.queries.into_iter().map(|(_, query)| query).collect(),
        }
    }
}
