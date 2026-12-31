//! What a debug compile adds to the lowering: records, and the statement lines
//! a normal compile has no use for.
//!
//! Those lines only go where real statements follow in the same list, because
//! whether statements followed an operand decides what is saved in locals. A
//! test compares the two compiles.

use rivet_mir::debug::{LocalKind, QueryInfo, QueryPart};
use rivet_mir::{SourceLine, Stmt};
use rivet_syntax::Span;
use rivet_syntax::ast::{Expr, ExprKind, Name, Query};

use super::{Local, Lowerer};
use crate::context::Symbol;
use crate::debug::{FunctionRecorder, kind};
use crate::parts::Parts;

impl<'c, 'a> Lowerer<'c, 'a> {
    /// Records what a debugger wants to know of the function.
    pub fn record(mut self, recorder: &'c mut FunctionRecorder) -> Self {
        self.debug = Some(recorder);
        self
    }

    /// The line `span` starts on, if lines are wanted.
    pub(crate) fn source_line(&self, span: Span) -> Option<SourceLine> {
        let index = self.lines.get(usize::from(span.file))?;
        Some(SourceLine {
            file: span.file,
            line: index.line(span.start) as u32 + 1,
        })
    }

    /// Marks where a statement begins.
    pub(super) fn line(&mut self, span: Span) {
        let Some(at) = self.source_line(span) else {
            return;
        };
        if let Some(debug) = &mut self.debug {
            debug.statement(at.line);
        }
        self.out.push(Stmt::Line(at));
    }

    /// Marks the start of an expression that a debugger stops at, although it
    /// is not a statement.
    fn debug_line(&mut self, span: Span) {
        if self.debug.is_some() {
            self.line(span);
        }
    }

    /// Before the value of a `match` arm; a block's statements have lines.
    pub(super) fn arm_line(&mut self, body: &Expr) {
        if !matches!(body.kind, ExprKind::Block(_)) {
            self.debug_line(body.span);
        }
    }

    /// Before what follows an `else`: the condition of an `else if`.
    pub(super) fn else_line(&mut self, other: &Expr) {
        if let ExprKind::If(condition, ..) = &other.kind {
            self.debug_line(condition.span);
        }
    }

    /// A name was bound.
    pub(super) fn record_local(&mut self, name: &str, local: Local) {
        let Some(debug) = &mut self.debug else {
            return;
        };
        let what = match local {
            Local::Variable { id, ty, .. } => {
                for (name, id) in Parts::named(ty, name).zip(id) {
                    debug.declare(&name, LocalKind::Value(id, kind(ty)));
                }
                return;
            }
            Local::Component {
                entity, component, ..
            } => LocalKind::Component {
                entity,
                component: component as u16,
            },
            Local::Struct { strct, at, .. } => {
                let fields = self.cx.structs[strct].fields.iter();
                for (field, ids) in fields.zip(&self.structs[at]) {
                    let path = format!("{name}.{}", field.name);
                    for (name, id) in Parts::named(field.ty, &path).zip(*ids) {
                        debug.declare(&name, LocalKind::Value(id, kind(field.ty)));
                    }
                }
                return;
            }
            Local::Broken => return,
        };
        debug.declare(name, what);
    }

    /// A query written `at` this statement, whose components are all known.
    pub(super) fn record_query(&mut self, at: Span, query: &Query) {
        let (Some(line), true) = (self.source_line(at), self.debug.is_some()) else {
            return;
        };
        let number = |name: &Name| match self.cx.symbol(&name.text) {
            Some(Symbol::Struct(id)) => self.cx.structs[id]
                .component
                .and_then(Result::ok)
                .map(|n| n as u16),
            _ => None,
        };
        let with = query.with.iter().filter_map(|binding| {
            number(&binding.component).map(|component| QueryPart {
                component,
                mutable: binding.mutable,
            })
        });
        let info = QueryInfo {
            at: line,
            with: with.collect(),
            without: query.without.iter().filter_map(number).collect(),
        };
        if let Some(debug) = &mut self.debug {
            debug.query(at.start, info);
        }
    }
}
