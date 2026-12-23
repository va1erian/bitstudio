//! A small two-pass 65816 assembler.
//!
//! Operand sizes are explicit (`.b` direct page, `.w` absolute, the default,
//! `.l` long), so an instruction's size never depends on a symbol's value.
//! Only the `jeq`-style pseudo branches change size, and they only grow.

mod expr;
mod opcodes;
mod parse;

use std::collections::HashMap;
use std::fmt::Write as _;

use expr::Ex;
use opcodes::Mode;
use parse::Item;

/// An assembly error with its 1-based source line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AsmError {
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for AsmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

/// Assembled code.
#[derive(Debug, Default)]
pub(crate) struct Output {
    /// Contiguous runs of bytes and their 24-bit addresses.
    pub segments: Vec<(u32, Vec<u8>)>,
    pub symbols: HashMap<String, u32>,
    pub listing: String,
}

impl Output {
    /// The number of bytes emitted or reserved.
    pub fn len(&self) -> usize {
        self.segments.iter().map(|(_, bytes)| bytes.len()).sum()
    }
}

struct Source<'a> {
    items: Vec<(usize, Item)>,
    text: Vec<&'a str>,
}

fn read(source: &str) -> Result<Source<'_>, AsmError> {
    let mut items = Vec::new();
    let (mut widths, mut scope) = (parse::Widths::default(), String::new());
    let text: Vec<&str> = source.lines().collect();
    for (index, line) in text.iter().enumerate() {
        let code = line.split(';').next().unwrap_or("");
        let mut parsed = Vec::new();
        parse::line(code, &mut widths, &mut scope, &mut parsed).map_err(|message| AsmError {
            line: index + 1,
            message,
        })?;
        items.extend(parsed.into_iter().map(|item| (index + 1, item)));
    }
    Ok(Source { items, text })
}

/// Assigns an address to every item, given which jumps are long.
struct Layout {
    addresses: Vec<u32>,
    symbols: HashMap<String, u32>,
}

/// Resolves a symbol from labels and constants. Unknown names are an error,
/// or zero when measuring a fragment.
fn lookup(
    name: &str,
    symbols: &HashMap<String, u32>,
    constants: &HashMap<&str, &Ex>,
    lenient: bool,
    depth: u32,
) -> Result<i64, String> {
    if let Some(value) = symbols.get(name) {
        return Ok(i64::from(*value));
    }
    match constants.get(name) {
        Some(expr) if depth < 16 => {
            expr.eval(&|n| lookup(n, symbols, constants, lenient, depth + 1))
        }
        _ if lenient => Ok(0),
        _ => Err(format!("unknown symbol `{name}`")),
    }
}

fn layout(
    source: &Source,
    long: &[bool],
    constants: &HashMap<&str, &Ex>,
    lenient: bool,
) -> Result<Layout, AsmError> {
    let mut symbols = HashMap::new();
    let mut addresses = Vec::with_capacity(source.items.len());
    let mut address = 0u32;
    for (index, (line, item)) in source.items.iter().enumerate() {
        let error = |message| AsmError {
            line: *line,
            message,
        };
        addresses.push(address);
        let value = |e: &Ex| {
            e.eval(&|n| lookup(n, &symbols, constants, lenient, 0))
                .map_err(error)
        };
        match item {
            Item::Label(name) => {
                if symbols.insert(name.clone(), address).is_some() {
                    return Err(error(format!("`{name}` is defined twice")));
                }
            }
            Item::Constant(..) => {}
            Item::Instruction { size, .. } => address += 1 + size,
            Item::Jump { branch, .. } => {
                address += match (long[index], *branch) {
                    (false, _) => 2,
                    (true, 0x80) => 3,
                    (true, _) => 5,
                };
            }
            Item::Data { width, values } => address += width * values.len() as u32,
            Item::Reserve(count) => address += value(count)? as u32,
            Item::Org(target) => {
                address = value(target)? as u32;
                addresses[index] = address;
            }
        }
    }
    Ok(Layout { addresses, symbols })
}

/// Assembles `source`. With `lenient`, unknown symbols are zero, which is
/// enough to measure a fragment's size.
pub(crate) fn assemble(source: &str, lenient: bool) -> Result<Output, AsmError> {
    let source = read(source)?;
    let constants: HashMap<&str, &Ex> = source
        .items
        .iter()
        .filter_map(|(_, item)| match item {
            Item::Constant(name, value) => Some((name.as_str(), value)),
            _ => None,
        })
        .collect();
    let mut long = vec![false; source.items.len()];
    loop {
        let laid = layout(&source, &long, &constants, lenient)?;
        let mut grown = false;
        for (index, (_, item)) in source.items.iter().enumerate() {
            let Item::Jump { target, .. } = item else {
                continue;
            };
            let known = target.eval(&|n| lookup(n, &laid.symbols, &constants, false, 0));
            let reach = known.map(|to| to - i64::from(laid.addresses[index]) - 2);
            let fits = match reach {
                Ok(offset) => (-128..=127).contains(&offset),
                Err(_) => false,
            };
            if !long[index] && !fits {
                long[index] = true;
                grown = true;
            }
        }
        if !grown {
            return emit(&source, &long, &constants, laid, lenient).map_err(|mut e| {
                e.message = format!("{} in `{}`", e.message, source.text[e.line - 1].trim());
                e
            });
        }
    }
}

fn emit(
    source: &Source,
    long: &[bool],
    constants: &HashMap<&str, &Ex>,
    laid: Layout,
    lenient: bool,
) -> Result<Output, AsmError> {
    let mut output = Output::default();
    let mut shown = 0;
    for (index, (line, item)) in source.items.iter().enumerate() {
        let address = laid.addresses[index];
        let error = |message: String| AsmError {
            line: *line,
            message,
        };
        let value = |e: &Ex| {
            e.eval(&|n| lookup(n, &laid.symbols, constants, lenient, 0))
                .map_err(error)
        };
        let relative = |target: i64, next: u32, bits: u32| {
            let offset = target - i64::from(next);
            let limit = 1i64 << (bits - 1);
            if lenient || (-limit..limit).contains(&offset) {
                Ok(offset)
            } else {
                Err(error(format!("branch out of range by {offset}")))
            }
        };
        let mut bytes = Vec::new();
        match item {
            Item::Instruction {
                code,
                mode,
                size,
                args,
            } => {
                bytes.push(*code);
                let operand = match mode {
                    Mode::Imp => 0,
                    Mode::Rel8 => relative(value(&args[0])?, address + 2, 8)?,
                    Mode::Rel16 => relative(value(&args[0])?, address + 3, 16)?,
                    // Source is written first; the destination bank is encoded first.
                    Mode::Move => value(&args[1])? & 0xFF | (value(&args[0])? & 0xFF) << 8,
                    _ => value(&args[0])?,
                };
                bytes.extend_from_slice(&operand.to_le_bytes()[..*size as usize]);
            }
            Item::Jump { branch, target } => {
                let target = value(target)?;
                if long[index] {
                    if *branch != 0x80 {
                        // The inverse condition differs in bit 5 of the opcode.
                        bytes.extend([branch ^ 0x20, 3]);
                    }
                    bytes.push(0x4C);
                    bytes.extend_from_slice(&target.to_le_bytes()[..2]);
                } else {
                    bytes.extend([*branch, relative(target, address + 2, 8)? as u8]);
                }
            }
            Item::Data { width, values } => {
                for item in values {
                    let value = value(item)?;
                    bytes.extend_from_slice(&value.to_le_bytes()[..*width as usize]);
                }
            }
            Item::Reserve(count) => bytes.resize(value(count)? as usize, 0),
            Item::Label(_) | Item::Constant(..) | Item::Org(_) => {}
        }
        list(
            &mut output.listing,
            source,
            *line,
            &mut shown,
            address,
            &bytes,
        );
        append(&mut output.segments, address, &bytes);
    }
    output.symbols = laid.symbols;
    Ok(output)
}

fn append(segments: &mut Vec<(u32, Vec<u8>)>, address: u32, bytes: &[u8]) {
    if bytes.is_empty() {
        return;
    }
    match segments.last_mut() {
        Some((start, data)) if *start + data.len() as u32 == address => data.extend(bytes),
        _ => segments.push((address, bytes.to_vec())),
    }
}

/// One listing row: address, up to four bytes, and the source line.
fn list(out: &mut String, source: &Source, line: usize, shown: &mut usize, at: u32, bytes: &[u8]) {
    if *shown == line {
        return;
    }
    *shown = line;
    let hex: Vec<String> = bytes.iter().take(5).map(|b| format!("{b:02X}")).collect();
    let more = if bytes.len() > 5 { "+" } else { " " };
    let _ = writeln!(
        out,
        "{at:06X}  {:<14}{more} {}",
        hex.join(" "),
        source.text[line - 1]
    );
}

#[cfg(test)]
mod tests;
