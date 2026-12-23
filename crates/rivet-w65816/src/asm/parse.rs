//! Turns assembly text into items with resolved addressing modes.

use super::expr::{self, Ex, is_symbol_char, qualify};
use super::opcodes::{Mode, opcode};

/// What one source line means.
#[derive(Debug)]
pub(crate) enum Item {
    Label(String),
    Constant(String, Ex),
    Instruction {
        code: u8,
        mode: Mode,
        /// Operand bytes.
        size: u32,
        args: Vec<Ex>,
    },
    /// `jeq` and friends: a short branch, or an inverted branch over `jmp`.
    Jump {
        branch: u8,
        target: Ex,
    },
    Data {
        width: u32,
        values: Vec<Ex>,
    },
    Reserve(Ex),
    Org(Ex),
}

/// The immediate widths selected by `.a8`, `.i16` and so on.
pub(crate) struct Widths {
    a: u32,
    index: u32,
}

impl Default for Widths {
    fn default() -> Self {
        Widths { a: 2, index: 2 }
    }
}

/// Parses one line (without its comment) into zero, one or two items.
pub(crate) fn line(
    text: &str,
    widths: &mut Widths,
    scope: &mut String,
    out: &mut Vec<Item>,
) -> Result<(), String> {
    let mut text = text.trim();
    let end = text.find(|c| !is_symbol_char(c)).unwrap_or(text.len());
    if end > 0 && text[end..].starts_with(':') {
        let name = &text[..end];
        if !name.starts_with('@') {
            *scope = name.to_string();
        }
        out.push(Item::Label(qualify(name, scope)));
        text = text[end + 1..].trim();
    }
    if text.is_empty() {
        return Ok(());
    }
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    let (word, operand) = (&text[..end], text[end..].trim());
    if let Some(value) = operand.strip_prefix('=') {
        let value = expr::parse(value, scope)?;
        out.push(Item::Constant(qualify(word, scope), value));
    } else if word.starts_with('.') {
        directive(word, operand, widths, scope, out)?;
    } else {
        out.push(instruction(word, operand, widths, scope)?);
    }
    Ok(())
}

fn directive(
    word: &str,
    operand: &str,
    widths: &mut Widths,
    scope: &str,
    out: &mut Vec<Item>,
) -> Result<(), String> {
    let data = |width| -> Result<Item, String> {
        let values = split_commas(operand)
            .into_iter()
            .map(|v| expr::parse(v, scope))
            .collect::<Result<_, _>>()?;
        Ok(Item::Data { width, values })
    };
    match word {
        ".a8" => widths.a = 1,
        ".a16" => widths.a = 2,
        ".i8" => widths.index = 1,
        ".i16" => widths.index = 2,
        ".byte" => out.push(data(1)?),
        ".word" => out.push(data(2)?),
        ".long" => out.push(data(3)?),
        ".res" => out.push(Item::Reserve(expr::parse(operand, scope)?)),
        ".org" => out.push(Item::Org(expr::parse(operand, scope)?)),
        _ => return Err(format!("unknown directive `{word}`")),
    }
    Ok(())
}

/// Splits at commas that are not inside brackets.
fn split_commas(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0i32, 0);
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(text[start..].trim());
    parts
}

/// `(inner)` when the parentheses enclose the whole text.
fn enclosed(text: &str, open: char, close: char) -> Option<&str> {
    let inner = text.strip_prefix(open)?.strip_suffix(close)?;
    let mut depth = 0i32;
    for c in inner.chars() {
        depth += i32::from(c == open) - i32::from(c == close);
        if depth < 0 {
            return None;
        }
    }
    Some(inner.trim())
}

/// The requested operand size in bytes, from a `.b`, `.w` or `.l` suffix.
fn suffix(word: &str) -> Result<(&str, Option<u32>), String> {
    match word.split_once('.') {
        None => Ok((word, None)),
        Some((name, "b")) => Ok((name, Some(1))),
        Some((name, "w")) => Ok((name, Some(2))),
        Some((name, "l")) => Ok((name, Some(3))),
        Some(_) => Err(format!("bad size suffix in `{word}`")),
    }
}

fn instruction(word: &str, operand: &str, widths: &Widths, scope: &str) -> Result<Item, String> {
    let (name, size) = suffix(word)?;
    let jump = match name {
        "jeq" => Some(0xF0),
        "jne" => Some(0xD0),
        "jcc" => Some(0x90),
        "jcs" => Some(0xB0),
        "jmi" => Some(0x30),
        "jpl" => Some(0x10),
        "jvc" => Some(0x50),
        "jvs" => Some(0x70),
        "jra" => Some(0x80),
        _ => None,
    };
    if let Some(branch) = jump {
        let target = expr::parse(operand, scope)?;
        return Ok(Item::Jump { branch, target });
    }
    let (mode, texts) = addressing(name, operand, size)?;
    let code = opcode(name, mode).ok_or_else(|| format!("`{name}` has no {mode:?} mode"))?;
    let size = match mode {
        Mode::Imp => 0,
        Mode::ImmM => size.unwrap_or(widths.a),
        Mode::ImmX => size.unwrap_or(widths.index),
        Mode::Imm8 | Mode::Rel8 => 1,
        Mode::Dp | Mode::DpX | Mode::DpY | Mode::DpInd | Mode::DpIndX | Mode::DpIndY => 1,
        Mode::DpLong | Mode::DpLongY | Mode::Sr | Mode::SrIndY => 1,
        Mode::Imm16 | Mode::Abs | Mode::AbsX | Mode::AbsY => 2,
        Mode::AbsInd | Mode::AbsIndX | Mode::AbsLongInd | Mode::Rel16 | Mode::Move => 2,
        Mode::Long | Mode::LongX => 3,
    };
    let args = texts
        .into_iter()
        .map(|t| expr::parse(t, scope))
        .collect::<Result<_, _>>()?;
    Ok(Item::Instruction {
        code,
        mode,
        size,
        args,
    })
}

/// Picks the addressing mode from the operand's shape and the size suffix.
fn addressing<'a>(
    name: &str,
    operand: &'a str,
    size: Option<u32>,
) -> Result<(Mode, Vec<&'a str>), String> {
    use Mode::*;
    if operand.is_empty() || operand == "a" {
        return Ok(match name {
            "brk" => (Imm8, vec!["0"]),
            _ => (Imp, vec![]),
        });
    }
    if let Some(value) = operand.strip_prefix('#') {
        let mode = [ImmM, ImmX, Imm8, Imm16]
            .into_iter()
            .find(|&m| opcode(name, m).is_some());
        return Ok((mode.ok_or("no immediate mode")?, vec![value]));
    }
    if opcode(name, Rel8).is_some() {
        return Ok((Rel8, vec![operand]));
    }
    if opcode(name, Rel16).is_some() {
        return Ok((Rel16, vec![operand]));
    }
    let parts = split_commas(operand);
    let index = parts.get(1).map(|p| p.to_ascii_lowercase());
    let index = index.as_deref();
    let base = parts[0];
    if let Some(inner) = enclosed(base, '(', ')') {
        let inner_parts = split_commas(inner);
        let inner_index = inner_parts.get(1).map(|p| p.to_ascii_lowercase());
        let first = inner_parts[0];
        return match (inner_index.as_deref(), index) {
            (Some("s"), Some("y")) => Ok((SrIndY, vec![first])),
            (Some("x"), None) if opcode(name, AbsIndX).is_some() => Ok((AbsIndX, vec![first])),
            (Some("x"), None) => Ok((DpIndX, vec![first])),
            (None, Some("y")) => Ok((DpIndY, vec![first])),
            (None, None) if opcode(name, AbsInd).is_some() => Ok((AbsInd, vec![first])),
            (None, None) => Ok((DpInd, vec![first])),
            _ => Err(format!("bad operand `{operand}`")),
        };
    }
    if let Some(inner) = enclosed(base, '[', ']') {
        return match index {
            Some("y") => Ok((DpLongY, vec![inner])),
            None if opcode(name, AbsLongInd).is_some() => Ok((AbsLongInd, vec![inner])),
            None => Ok((DpLong, vec![inner])),
            _ => Err(format!("bad operand `{operand}`")),
        };
    }
    if opcode(name, Move).is_some() {
        return Ok((Move, parts));
    }
    let long = size == Some(3) || (size.is_none() && matches!(name, "jml" | "jsl"));
    let direct = size == Some(1);
    let mode = match index {
        None if long => Long,
        None if direct => Dp,
        None => Abs,
        Some("x") if long => LongX,
        Some("x") if direct => DpX,
        Some("x") => AbsX,
        Some("y") if direct => DpY,
        Some("y") => AbsY,
        Some("s") => Sr,
        _ => return Err(format!("bad operand `{operand}`")),
    };
    Ok((mode, vec![base]))
}
