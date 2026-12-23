//! Branches, `dbcc` and `scc`: everything named after a condition.

use super::super::Context;
use super::super::expr;
use super::super::operand::{self, Operand, Size};

const CONDITIONS: [&str; 16] = [
    "t", "f", "hi", "ls", "cc", "cs", "ne", "eq", "vc", "vs", "pl", "mi", "ge", "lt", "gt", "le",
];

fn condition(name: &str) -> Option<u16> {
    let name = match name {
        "hs" => "cc",
        "lo" => "cs",
        "ra" => "f",
        other => other,
    };
    CONDITIONS.iter().position(|c| *c == name).map(|i| i as u16)
}

/// The displacement from the word after the opcode to `text`.
fn displacement(text: &str, context: &Context<'_>) -> Result<Option<i64>, String> {
    Ok(expr::value(text, context)?.map(|target| target - i64::from(context.pc) - 2))
}

fn word_displacement(value: Option<i64>, context: &Context<'_>) -> Result<u16, String> {
    let value = value.unwrap_or(0);
    if context.strict && !(-0x8000..0x8000).contains(&value) {
        return Err("branch out of range".into());
    }
    Ok(value as u16)
}

pub(super) fn encode(
    name: &str,
    size: Option<char>,
    operands: &[&str],
    context: &mut Context<'_>,
) -> Result<Option<Vec<u16>>, String> {
    let branch = match name {
        "bra" => Some(0),
        "bsr" => Some(1),
        _ => name
            .strip_prefix('b')
            .and_then(condition)
            .filter(|c| *c > 1),
    };
    if let (Some(code), [target]) = (branch, operands) {
        return relative(0x6000 | code << 8, size, target, context).map(Some);
    }
    if let (Some(code), [register, target]) =
        (name.strip_prefix("db").and_then(condition), operands)
    {
        let Operand::Data(register) = operand::parse(register, context)? else {
            return Err("dbcc counts in a data register".into());
        };
        let value = displacement(target, context)?;
        let word = word_displacement(value, context)?;
        return Ok(Some(vec![0x50C8 | code << 8 | register, word]));
    }
    if let (Some(code), [target]) = (name.strip_prefix('s').and_then(condition), operands) {
        let ea = operand::parse(target, context)?;
        let (fields, extension) =
            operand::effective(&ea, Size::Byte, context.pc + 2, context.strict)?;
        let mut words = vec![0x50C0 | code << 8 | fields];
        words.extend(extension);
        return Ok(Some(words));
    }
    Ok(None)
}

fn relative(
    opcode: u16,
    size: Option<char>,
    target: &str,
    context: &mut Context<'_>,
) -> Result<Vec<u16>, String> {
    let value = displacement(target, context)?;
    // A zero byte displacement announces a word displacement.
    let fits = |d: i64| (-0x80..0x80).contains(&d) && d != 0;
    let short = match size {
        Some('s' | 'b') => true,
        Some('w') => false,
        None => context.relax(value.is_none_or(fits)),
        Some(other) => return Err(format!("bad branch size `.{other}`")),
    };
    if !short {
        return Ok(vec![opcode, word_displacement(value, context)?]);
    }
    let value = value.unwrap_or(2);
    if context.strict && !fits(value) {
        return Err("short branch out of range".into());
    }
    Ok(vec![opcode | (value as u16 & 0xFF)])
}
