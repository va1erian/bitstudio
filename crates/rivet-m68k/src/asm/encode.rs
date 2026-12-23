//! Instruction encodings, as in the M68000 Family Programmer's Reference
//! Manual, section 8 ("Instruction Format Summary").

mod branch;
mod data;
mod moves;

use super::Context;
use super::operand::{self, Operand, Size};

/// An instruction being assembled.
pub(super) struct Instruction<'a, 'c> {
    words: Vec<u16>,
    context: &'a mut Context<'c>,
}

impl Instruction<'_, '_> {
    /// Appends `opcode | ea` and the operand's extension words.
    fn with_ea(&mut self, opcode: u16, ea: &Operand, size: Size) -> Result<(), String> {
        self.words.push(opcode);
        let index = self.words.len() - 1;
        let fields = self.extend(ea, size)?;
        self.words[index] |= fields;
        Ok(())
    }

    /// Appends the operand's extension words and returns its mode and register.
    fn extend(&mut self, ea: &Operand, size: Size) -> Result<u16, String> {
        let at = self.context.pc + 2 * self.words.len() as u32;
        let (fields, words) = operand::effective(ea, size, at, self.context.strict)?;
        self.words.extend(words);
        Ok(fields)
    }
}

pub(super) fn instruction(
    name: &str,
    size: Option<char>,
    operands: &[&str],
    context: &mut Context<'_>,
) -> Result<Vec<u16>, String> {
    if let Some(words) = branch::encode(name, size, operands, context)? {
        return Ok(words);
    }
    let width = match size {
        None | Some('w') => Size::Word,
        Some('b') => Size::Byte,
        Some('l') => Size::Long,
        Some(other) => return Err(format!("bad size `.{other}`")),
    };
    let operands = operands
        .iter()
        .map(|text| operand::parse(text, context))
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = Instruction {
        words: Vec::new(),
        context,
    };
    let done = moves::encode(&mut out, name, width, &operands)?
        || data::encode(&mut out, name, width, &operands)?;
    if !done {
        return Err(format!("cannot assemble `{name}` with these operands"));
    }
    Ok(out.words)
}
