//! A small assembler for the 68000.
//!
//! Sources are laid out repeatedly until nothing moves. Branches start short
//! and absolute addresses start as `(xxx).w`; either only ever grows, so the
//! process converges.

mod encode;
mod expr;
mod operand;
mod source;

use std::collections::HashMap;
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
    /// Which relaxable operands have had to grow, by order of appearance.
    grown: &'a mut Vec<bool>,
    next_slot: usize,
    changed: bool,
    /// The last pass: undefined symbols and ranges are errors.
    pub strict: bool,
}

impl Context<'_> {
    /// The value of a symbol; `None` if it is not (yet) defined.
    pub fn lookup(&self, name: &str) -> Option<i64> {
        if name.starts_with('.') {
            self.symbols.get(&format!("{}{name}", self.scope)).copied()
        } else {
            self.symbols.get(name).copied()
        }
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

struct Pass {
    bytes: Vec<u8>,
    symbols: HashMap<String, i64>,
    listing: String,
    changed: bool,
}

/// Assembles `text`, placing its first byte at address 0.
///
/// # Errors
///
/// On the first line that cannot be assembled.
pub fn assemble(text: &str) -> Result<Assembly, AsmError> {
    let lines = source::parse(text)?;
    let mut symbols = HashMap::new();
    let mut grown = Vec::new();
    for _ in 0..64 {
        let pass = run(&lines, &symbols, &mut grown, false)?;
        let settled = !pass.changed && pass.symbols == symbols;
        symbols = pass.symbols;
        if settled {
            let last = run(&lines, &symbols, &mut grown, true)?;
            return Ok(Assembly {
                bytes: last.bytes,
                symbols: last.symbols,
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
    lines: &[Line<'_>],
    known: &HashMap<String, i64>,
    grown: &mut Vec<bool>,
    strict: bool,
) -> Result<Pass, AsmError> {
    let mut symbols = known.clone();
    let mut defined = std::collections::HashSet::new();
    let mut bytes = Vec::new();
    let mut listing = String::new();
    let mut scope = String::new();
    let mut next_slot = 0;
    let mut changed = false;
    for line in lines {
        let fail = |message| AsmError {
            line: line.number,
            message,
        };
        let start = bytes.len();
        if let Some(label) = line.label {
            let name = if label.starts_with('.') {
                format!("{scope}{label}")
            } else {
                if !matches!(line.statement, Statement::Equate(_)) {
                    scope = label.to_string();
                }
                label.to_string()
            };
            if !defined.insert(name.clone()) {
                return Err(fail(format!("`{name}` is defined twice")));
            }
            if !matches!(line.statement, Statement::Equate(_)) {
                symbols.insert(name, start as i64);
            }
        }
        let mut context = Context {
            pc: start as u32,
            scope: &scope,
            symbols: &symbols,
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
        symbols,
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
