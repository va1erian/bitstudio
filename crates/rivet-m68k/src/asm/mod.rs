//! A small assembler for the 68000.
//!
//! Sources are laid out repeatedly until nothing moves. Branches start short
//! and absolute addresses start as `(xxx).w`; either only ever grows, so the
//! process ends. It grows only when a distance that it cannot be shorter than
//! says so (see [`Context::lookup`]). The exception is a distance across an
//! `align` to more than 2, whose padding may take in what grew before it: such
//! a branch may be longer than it needs to be, never shorter.

mod encode;
mod expr;
mod operand;
mod source;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use source::{Line, Statement};

/// An assembly error at a 1-based source line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsmError {
    /// The line in the assembled text.
    pub line: usize,
    /// What is wrong.
    pub message: String,
}

impl std::fmt::Display for AsmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for AsmError {}

/// Assembled code.
#[derive(Debug)]
pub struct Assembly {
    /// The bytes, starting at address 0.
    pub bytes: Vec<u8>,
    /// Every label and constant.
    pub symbols: HashMap<String, i64>,
    /// Address, bytes and source of every line.
    pub listing: String,
}

/// What an instruction needs to know while it is being encoded.
pub(crate) struct Context<'a> {
    /// Address of the current statement.
    pub pc: u32,
    /// The last non-local label, which scopes `.local` ones.
    pub scope: &'a str,
    symbols: &'a HashMap<String, i64>,
    /// The symbols that name an address, rather than a constant.
    addresses: &'a HashSet<String>,
    /// The names that this pass has reached.
    reached: &'a HashSet<String>,
    /// How much further on the current statement is than in the pass before.
    moved: i64,
    /// Which relaxable operands have had to grow, by order of appearance.
    grown: &'a mut Vec<bool>,
    next_slot: usize,
    changed: bool,
    /// The last pass: undefined symbols and ranges are errors.
    pub strict: bool,
}

impl Context<'_> {
    /// The value of a symbol; `None` if it is not (yet) defined.
    ///
    /// A label further on still has its address from the pass before, but the
    /// code up to here may have grown since and pushed it along. Without that,
    /// it looks nearer than it is, even right behind a branch, which then grows
    /// for good because it has no short form for a distance of zero.
    pub fn lookup(&self, name: &str) -> Option<i64> {
        let name = full_name(self.scope, name);
        let value = *self.symbols.get(name.as_ref())?;
        let ahead = self.addresses.contains(name.as_ref()) && !self.reached.contains(name.as_ref());
        Some(if ahead { value + self.moved } else { value })
    }

    /// Claims the next relaxable operand. It stays small while `fits`.
    pub fn relax(&mut self, fits: bool) -> bool {
        let slot = self.next_slot;
        self.next_slot += 1;
        if slot >= self.grown.len() {
            self.grown.resize(slot + 1, false);
        }
        if !fits && !self.grown[slot] {
            self.grown[slot] = true;
            self.changed = true;
        }
        !self.grown[slot]
    }
}

/// `.local` names belong to the last label that is not one.
fn full_name<'a>(scope: &str, name: &'a str) -> Cow<'a, str> {
    if name.starts_with('.') {
        Cow::Owned(format!("{scope}{name}"))
    } else {
        Cow::Borrowed(name)
    }
}

/// The full name of the label of `line`, which may begin a new scope.
fn enter<'a>(line: &Line<'a>, scope: &mut String) -> Option<Cow<'a, str>> {
    let label = line.label?;
    let name = full_name(scope, label);
    if !label.starts_with('.') && !matches!(line.statement, Statement::Equate(_)) {
        *scope = label.to_string();
    }
    Some(name)
}

/// The names of the labels that are addresses.
fn addresses(lines: &[Line<'_>]) -> HashSet<String> {
    let mut scope = String::new();
    let named = lines.iter().filter_map(|line| {
        let name = enter(line, &mut scope)?;
        (!matches!(line.statement, Statement::Equate(_))).then(|| name.into_owned())
    });
    named.collect()
}

/// What does not change from one pass to the next.
struct Source<'a> {
    lines: Vec<Line<'a>>,
    addresses: HashSet<String>,
}

/// Where a pass put things, which the next one measures by.
#[derive(Default)]
struct Layout {
    symbols: HashMap<String, i64>,
    /// The address of every line.
    starts: Vec<i64>,
}

struct Pass {
    bytes: Vec<u8>,
    layout: Layout,
    listing: String,
    /// Whether an operand had to grow.
    changed: bool,
}

/// How many passes may move labels without growing an operand. Growing happens
/// once per operand at most, so this bounds the whole process.
const MAX_IDLE_PASSES: usize = 64;

/// Assembles `text`, placing its first byte at address 0.
///
/// # Errors
///
/// On the first line that cannot be assembled.
pub fn assemble(text: &str) -> Result<Assembly, AsmError> {
    let lines = source::parse(text)?;
    let source = Source {
        addresses: addresses(&lines),
        lines,
    };
    let mut before = Layout::default();
    let mut grown = Vec::new();
    let mut idle = 0;
    while idle < MAX_IDLE_PASSES {
        let pass = run(&source, &before, &mut grown, false)?;
        let settled = !pass.changed && pass.layout.symbols == before.symbols;
        idle += usize::from(!pass.changed);
        before = pass.layout;
        if settled {
            let last = run(&source, &before, &mut grown, true)?;
            return Ok(Assembly {
                bytes: last.bytes,
                symbols: last.layout.symbols,
                listing: last.listing,
            });
        }
    }
    Err(AsmError {
        line: 0,
        message: "layout does not settle".into(),
    })
}

fn run(
    source: &Source<'_>,
    before: &Layout,
    grown: &mut Vec<bool>,
    strict: bool,
) -> Result<Pass, AsmError> {
    let mut symbols = before.symbols.clone();
    let mut starts = Vec::with_capacity(source.lines.len());
    let mut reached = HashSet::new();
    let mut bytes = Vec::new();
    let mut listing = String::new();
    let mut scope = String::new();
    let mut next_slot = 0;
    let mut changed = false;
    for (index, line) in source.lines.iter().enumerate() {
        let fail = |message| AsmError {
            line: line.number,
            message,
        };
        let start = bytes.len();
        starts.push(start as i64);
        if let Some(name) = enter(line, &mut scope) {
            if !reached.insert(name.to_string()) {
                return Err(fail(format!("`{name}` is defined twice")));
            }
            if !matches!(line.statement, Statement::Equate(_)) {
                symbols.insert(name.into_owned(), start as i64);
            }
        }
        let mut context = Context {
            pc: start as u32,
            scope: &scope,
            symbols: &symbols,
            addresses: &source.addresses,
            reached: &reached,
            moved: before.starts.get(index).map_or(0, |was| start as i64 - was),
            grown,
            next_slot,
            changed: false,
            strict,
        };
        let equate = source::emit(&line.statement, &mut context, &mut bytes).map_err(fail)?;
        next_slot = context.next_slot;
        changed |= context.changed;
        if let (Some(value), Some(label)) = (equate, line.label) {
            symbols.insert(label.to_string(), value);
        }
        if strict {
            list(&mut listing, start, &bytes[start..], line.text);
        }
    }
    Ok(Pass {
        bytes,
        layout: Layout { symbols, starts },
        listing,
        changed,
    })
}

fn list(listing: &mut String, address: usize, bytes: &[u8], text: &str) {
    if bytes.is_empty() {
        let _ = writeln!(listing, "{:28}{text}", "");
        return;
    }
    let mut hex = String::new();
    for byte in bytes.iter().take(8) {
        let _ = write!(hex, "{byte:02X}");
    }
    if bytes.len() > 8 {
        hex.push('+');
    }
    let _ = writeln!(listing, "{address:08X}  {hex:18}{text}");
}

#[cfg(test)]
mod tests;
