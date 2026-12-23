//! Arithmetic, logic, shifts and bit operations.

use super::Instruction;
use crate::asm::operand::{Operand, Size};

pub(super) fn encode(
    out: &mut Instruction<'_, '_>,
    name: &str,
    size: Size,
    operands: &[Operand],
) -> Result<bool, String> {
    Ok(single(out, name, size, operands)?
        || dual(out, name, size, operands)?
        || shift(out, name, size, operands)?
        || bit(out, name, operands)?)
}

fn single(
    out: &mut Instruction<'_, '_>,
    name: &str,
    size: Size,
    operands: &[Operand],
) -> Result<bool, String> {
    let opcode = match name {
        "negx" => 0x4000,
        "clr" => 0x4200,
        "neg" => 0x4400,
        "not" => 0x4600,
        "tst" => 0x4A00,
        _ => return Ok(false),
    };
    let [ea] = operands else { return Ok(false) };
    out.with_ea(opcode | size.field() << 6, ea, size)?;
    Ok(true)
}

/// The quick (`addq`) and immediate (`addi`) forms.
fn immediate(
    out: &mut Instruction<'_, '_>,
    name: &str,
    size: Size,
    value: i64,
    target: &Operand,
) -> Result<bool, String> {
    if let "addq" | "subq" = name {
        if out.context.strict && !(1..=8).contains(&value) {
            return Err("quick value must be 1 to 8".into());
        }
        let subtract = u16::from(name == "subq") << 8;
        let data = (value as u16 & 7) << 9;
        out.with_ea(0x5000 | data | subtract | size.field() << 6, target, size)?;
        return Ok(true);
    }
    let opcode = match name.strip_suffix('i').unwrap_or(name) {
        "or" => 0x0000,
        "and" => 0x0200,
        "sub" => 0x0400,
        "add" => 0x0600,
        "eor" => 0x0A00,
        "cmp" => 0x0C00,
        _ => return Ok(false),
    };
    let (size, ea) = match target {
        Operand::Ccr => (Size::Byte, 0o74),
        Operand::Sr => (Size::Word, 0o74),
        Operand::Address(_) => return Ok(false),
        _ => (size, 0),
    };
    out.words.push(opcode | size.field() << 6 | ea);
    out.extend(&Operand::Immediate(value), size)?;
    if ea == 0 {
        let fields = out.extend(target, size)?;
        out.words[0] |= fields;
    }
    Ok(true)
}

fn dual(
    out: &mut Instruction<'_, '_>,
    name: &str,
    size: Size,
    operands: &[Operand],
) -> Result<bool, String> {
    use Operand::{Address, Data, Immediate, PostIncrement, PreDecrement};
    let [source, target] = operands else {
        return Ok(false);
    };
    if let Immediate(value) = source {
        // `add #1,a0` is `adda`; multiplication takes immediates as sources.
        if immediate(out, name, size, *value, target)? {
            return Ok(true);
        }
    }
    let field = size.field() << 6;
    match (name, source, target) {
        ("addx" | "subx", Data(y), Data(x)) => {
            let base = if name == "addx" { 0xD100 } else { 0x9100 };
            out.words.push(base | x << 9 | field | y);
        }
        ("addx" | "subx", PreDecrement(y), PreDecrement(x)) => {
            let base = if name == "addx" { 0xD108 } else { 0x9108 };
            out.words.push(base | x << 9 | field | y);
        }
        ("cmpm", PostIncrement(y), PostIncrement(x)) => out.words.push(0xB108 | x << 9 | field | y),
        ("mulu" | "muls" | "divu" | "divs", _, Data(d)) => {
            let opcode = match name {
                "mulu" => 0xC0C0,
                "muls" => 0xC1C0,
                "divu" => 0x80C0,
                _ => 0x81C0,
            };
            out.with_ea(opcode | d << 9, source, Size::Word)?;
        }
        ("add" | "adda" | "sub" | "suba" | "cmp" | "cmpa", _, Address(a)) => {
            if size == Size::Byte {
                return Err("no byte operations on address registers".into());
            }
            let base = match &name[..3] {
                "add" => 0xD0C0,
                "sub" => 0x90C0,
                _ => 0xB0C0,
            };
            let long = u16::from(size == Size::Long) << 8;
            out.with_ea(base | a << 9 | long, source, size)?;
        }
        ("add" | "sub" | "and" | "or" | "cmp", _, Data(d)) => {
            let base = match name {
                "add" => 0xD000,
                "sub" => 0x9000,
                "and" => 0xC000,
                "or" => 0x8000,
                _ => 0xB000,
            };
            out.with_ea(base | d << 9 | field, source, size)?;
        }
        ("add" | "sub" | "and" | "or" | "eor", Data(d), _) => {
            let base = match name {
                "add" => 0xD100,
                "sub" => 0x9100,
                "and" => 0xC100,
                "or" => 0x8100,
                _ => 0xB100,
            };
            out.with_ea(base | d << 9 | field, target, size)?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn shift(
    out: &mut Instruction<'_, '_>,
    name: &str,
    size: Size,
    operands: &[Operand],
) -> Result<bool, String> {
    let (kind, left) = match name {
        "asr" => (0, 0),
        "asl" => (0, 1),
        "lsr" => (1, 0),
        "lsl" => (1, 1),
        "roxr" => (2, 0),
        "roxl" => (2, 1),
        "ror" => (3, 0),
        "rol" => (3, 1),
        _ => return Ok(false),
    };
    let base = 0xE000 | left << 8;
    let register = base | size.field() << 6 | kind << 3;
    match operands {
        [Operand::Immediate(count), Operand::Data(d)] => {
            if out.context.strict && !(1..=8).contains(count) {
                return Err("shift count must be 1 to 8".into());
            }
            out.words.push(register | (*count as u16 & 7) << 9 | d);
        }
        [Operand::Data(count), Operand::Data(d)] => {
            out.words.push(register | 0x20 | count << 9 | d);
        }
        [ea] => out.with_ea(base | 0xC0 | kind << 9, ea, Size::Word)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn bit(out: &mut Instruction<'_, '_>, name: &str, operands: &[Operand]) -> Result<bool, String> {
    let code = match name {
        "btst" => 0x00,
        "bchg" => 0x40,
        "bclr" => 0x80,
        "bset" => 0xC0,
        _ => return Ok(false),
    };
    match operands {
        [Operand::Data(d), ea] => out.with_ea(0x0100 | d << 9 | code, ea, Size::Byte)?,
        [Operand::Immediate(n), ea] => {
            out.words.extend([0x0800 | code, *n as u16 & 0xFF]);
            let fields = out.extend(ea, Size::Byte)?;
            out.words[0] |= fields;
        }
        _ => return Ok(false),
    }
    Ok(true)
}
