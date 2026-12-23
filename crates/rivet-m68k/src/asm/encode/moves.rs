//! Moves, address calculations, jumps and control instructions.

use super::Instruction;
use crate::asm::operand::{Operand, Size};

pub(super) fn encode(
    out: &mut Instruction<'_, '_>,
    name: &str,
    size: Size,
    operands: &[Operand],
) -> Result<bool, String> {
    use Operand::{Address, Ccr, Data, Immediate, List, Sr, Usp};
    match (name, operands) {
        ("rts", []) => out.words.push(0x4E75),
        ("rte", []) => out.words.push(0x4E73),
        ("nop", []) => out.words.push(0x4E71),
        ("reset", []) => out.words.push(0x4E70),
        ("illegal", []) => out.words.push(0x4AFC),
        ("stop", [Immediate(v)]) => out.words.extend([0x4E72, *v as u16]),
        ("trap", [Immediate(v)]) => out.words.push(0x4E40 | (*v as u16 & 15)),
        ("jmp", [ea]) => out.with_ea(0x4EC0, ea, size)?,
        ("jsr", [ea]) => out.with_ea(0x4E80, ea, size)?,
        ("pea", [ea]) => out.with_ea(0x4840, ea, size)?,
        ("lea", [ea, Address(a)]) => out.with_ea(0x41C0 | a << 9, ea, size)?,
        ("swap", [Data(d)]) => out.words.push(0x4840 | d),
        ("ext", [Data(d)]) if size != Size::Byte => out
            .words
            .push(if size == Size::Long { 0x48C0 } else { 0x4880 } | d),
        ("exg", [Data(x), Data(y)]) => out.words.push(0xC140 | x << 9 | y),
        ("exg", [Address(x), Address(y)]) => out.words.push(0xC148 | x << 9 | y),
        ("exg", [Data(x), Address(y)]) => out.words.push(0xC188 | x << 9 | y),
        ("moveq", [Immediate(v), Data(d)]) => {
            if out.context.strict && !(-128..128).contains(v) {
                return Err("moveq value out of range".into());
            }
            out.words.push(0x7000 | d << 9 | (*v as u16 & 0xFF));
        }
        ("move", [source, Sr]) => out.with_ea(0x46C0, source, Size::Word)?,
        ("move", [source, Ccr]) => out.with_ea(0x44C0, source, Size::Word)?,
        ("move", [Sr, target]) => out.with_ea(0x40C0, target, Size::Word)?,
        ("move", [Address(a), Usp]) => out.words.push(0x4E60 | a),
        ("move", [Usp, Address(a)]) => out.words.push(0x4E68 | a),
        ("move" | "movea", [source, target]) => {
            if size == Size::Byte && matches!(target, Address(_)) {
                return Err("no byte moves to an address register".into());
            }
            moving(out, size, source, target)?;
        }
        ("movem", [List(mask), target]) => movem(out, 0x4880, size, *mask, target)?,
        ("movem", [source, List(mask)]) => movem(out, 0x4C80, size, *mask, source)?,
        ("movem", [Data(d), target]) => movem(out, 0x4880, size, 1 << d, target)?,
        ("movem", [Address(a), target]) => movem(out, 0x4880, size, 0x100 << a, target)?,
        ("movem", [source, Data(d)]) => movem(out, 0x4C80, size, 1 << d, source)?,
        ("movem", [source, Address(a)]) => movem(out, 0x4C80, size, 0x100 << a, source)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn moving(
    out: &mut Instruction<'_, '_>,
    size: Size,
    source: &Operand,
    target: &Operand,
) -> Result<(), String> {
    let field = match size {
        Size::Byte => 0x1000,
        Size::Word => 0x3000,
        Size::Long => 0x2000,
    };
    out.words.push(field);
    let from = out.extend(source, size)?;
    let to = out.extend(target, size)?;
    if matches!(target, Operand::Immediate(_) | Operand::PcRelative(_)) {
        return Err("cannot move to this operand".into());
    }
    out.words[0] |= from | (to & 7) << 9 | (to & 0o70) << 3;
    Ok(())
}

fn movem(
    out: &mut Instruction<'_, '_>,
    opcode: u16,
    size: Size,
    mask: u16,
    ea: &Operand,
) -> Result<(), String> {
    let long = u16::from(size == Size::Long) << 6;
    // Predecrement stores the list in the opposite bit order.
    let mask = match ea {
        Operand::PreDecrement(_) => mask.reverse_bits(),
        _ => mask,
    };
    out.words.extend([opcode | long, mask]);
    let fields = out.extend(ea, size)?;
    out.words[0] |= fields;
    Ok(())
}
