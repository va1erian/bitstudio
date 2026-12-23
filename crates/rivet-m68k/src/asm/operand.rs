//! Addressing modes and their extension words.

use super::{Context, expr};

/// Operand size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    Byte,
    Word,
    Long,
}

impl Size {
    /// The usual two-bit size field.
    pub fn field(self) -> u16 {
        match self {
            Size::Byte => 0,
            Size::Word => 1,
            Size::Long => 2,
        }
    }
}

/// A parsed operand. Values that are not known yet are 0.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Operand {
    Data(u16),
    Address(u16),
    Indirect(u16),
    PostIncrement(u16),
    PreDecrement(u16),
    Displacement(i64, u16),
    /// Displacement, address register, index extension bits.
    Indexed(i64, u16, u16),
    AbsoluteShort(i64),
    AbsoluteLong(i64),
    /// Target address.
    PcRelative(Option<i64>),
    /// Target address, index extension bits.
    PcIndexed(Option<i64>, u16),
    Immediate(i64),
    /// A register list, bit 0 = d0 up to bit 15 = a7.
    List(u16),
    Sr,
    Ccr,
    Usp,
}

/// A register: 0..=7 data, 8..=15 address.
fn register(text: &str) -> Option<u16> {
    let text = text.trim().to_ascii_lowercase();
    if text == "sp" {
        return Some(15);
    }
    let bytes = text.as_bytes();
    if bytes.len() != 2 || !(b'0'..=b'7').contains(&bytes[1]) {
        return None;
    }
    let number = u16::from(bytes[1] - b'0');
    match bytes[0] {
        b'd' => Some(number),
        b'a' => Some(number + 8),
        _ => None,
    }
}

fn register_list(text: &str) -> Option<u16> {
    let mut mask = 0;
    for part in text.split('/') {
        let (first, last) = part.split_once('-').unwrap_or((part, part));
        let (first, last) = (register(first)?, register(last)?);
        if first > last {
            return None;
        }
        (first..=last).for_each(|r| mask |= 1 << r);
    }
    Some(mask)
}

/// The extension bits of an index register such as `d1.w`.
fn index(text: &str) -> Option<u16> {
    let text = text.trim().to_ascii_lowercase();
    let (name, long) = match text.strip_suffix(".l") {
        Some(name) => (name, true),
        None => (text.strip_suffix(".w").unwrap_or(&text), false),
    };
    let number = register(name)?;
    Some(number << 12 | u16::from(long) << 11)
}

/// Splits `prefix(inner)` at the parenthesis that closes at the end.
fn trailing_group(text: &str) -> Option<(&str, &str)> {
    let inner_end = text.strip_suffix(')')?;
    let mut depth = 0;
    for (at, c) in inner_end.char_indices().rev() {
        match c {
            ')' => depth += 1,
            '(' if depth == 0 => return Some((&text[..at], &inner_end[at + 1..])),
            '(' => depth -= 1,
            _ => {}
        }
    }
    None
}

pub(super) fn parse(text: &str, context: &mut Context<'_>) -> Result<Operand, String> {
    let text = text.trim();
    if let Some(immediate) = text.strip_prefix('#') {
        return Ok(Operand::Immediate(
            expr::value(immediate, context)?.unwrap_or(0),
        ));
    }
    match text.to_ascii_lowercase().as_str() {
        "sr" => return Ok(Operand::Sr),
        "ccr" => return Ok(Operand::Ccr),
        "usp" => return Ok(Operand::Usp),
        _ => {}
    }
    if let Some(number) = register(text) {
        return Ok(if number < 8 {
            Operand::Data(number)
        } else {
            Operand::Address(number - 8)
        });
    }
    if let Some(mask) = register_list(text) {
        return Ok(Operand::List(mask));
    }
    if let Some(an) = text.strip_prefix('-').and_then(indirect) {
        return Ok(Operand::PreDecrement(an));
    }
    if let Some(an) = text.strip_suffix('+').and_then(indirect) {
        return Ok(Operand::PostIncrement(an));
    }
    if let Some(an) = indirect(text) {
        return Ok(Operand::Indirect(an));
    }
    if let Some(operand) = based(text, context)? {
        return Ok(operand);
    }
    absolute(text, context)
}

fn indirect(text: &str) -> Option<u16> {
    let inner = text.strip_prefix('(')?.strip_suffix(')')?;
    register(inner).filter(|r| *r >= 8).map(|r| r - 8)
}

/// `d(an)`, `(d,an,xn)`, `d(pc,xn)` and so on.
fn based(text: &str, context: &mut Context<'_>) -> Result<Option<Operand>, String> {
    let Some((prefix, inner)) = trailing_group(text) else {
        return Ok(None);
    };
    let mut parts: Vec<&str> = inner.split(',').map(str::trim).collect();
    let is_base = |p: &str| p.eq_ignore_ascii_case("pc") || register(p).is_some_and(|r| r >= 8);
    let mut displacement = prefix.trim();
    if !is_base(parts[0]) {
        if parts.len() < 2 || !is_base(parts[1]) || !displacement.is_empty() {
            return Ok(None);
        }
        displacement = parts.remove(0);
    }
    let value = if displacement.is_empty() {
        Some(0)
    } else {
        expr::value(displacement, context)?
    };
    let index = match parts.get(1) {
        Some(part) => Some(index(part).ok_or_else(|| format!("bad index `{part}`"))?),
        None => None,
    };
    if parts.len() > 2 {
        return Err(format!("bad operand `{text}`"));
    }
    let operand = if parts[0].eq_ignore_ascii_case("pc") {
        let target = if displacement.is_empty() { None } else { value };
        match index {
            Some(index) => Operand::PcIndexed(target, index),
            None => Operand::PcRelative(target),
        }
    } else {
        let an = register(parts[0]).map_or(0, |r| r - 8);
        match index {
            Some(index) => Operand::Indexed(value.unwrap_or(0), an, index),
            None => Operand::Displacement(value.unwrap_or(0), an),
        }
    };
    Ok(Some(operand))
}

/// Whether `value` is reached by a sign-extended 16-bit address.
fn fits_short(value: i64) -> bool {
    (-0x8000..0x8000).contains(&value) || (0xFFFF_8000..=0xFFFF_FFFF).contains(&value)
}

fn absolute(text: &str, context: &mut Context<'_>) -> Result<Operand, String> {
    let lower = text.to_ascii_lowercase();
    let suffix = [".w", ".l"]
        .into_iter()
        .find(|s| lower.ends_with(s) && text[..text.len() - 2].ends_with(')'));
    let body = &text[..text.len() - suffix.map_or(0, str::len)];
    let value = expr::value(body, context)?;
    let short = match suffix {
        Some(".w") => true,
        Some(_) => false,
        None => context.relax(value.is_none_or(fits_short)),
    };
    let value = value.unwrap_or(0);
    if !short {
        return Ok(Operand::AbsoluteLong(value));
    }
    if context.strict && !fits_short(value) {
        return Err(format!("{value:#x} is not a short address"));
    }
    Ok(Operand::AbsoluteShort(value))
}

/// The mode and register fields, and the extension words. `at` is the address
/// of the first extension word, which PC-relative modes count from.
pub(super) fn effective(
    operand: &Operand,
    size: Size,
    at: u32,
    strict: bool,
) -> Result<(u16, Vec<u16>), String> {
    let check = |ok: bool, what: &str| {
        if ok || !strict {
            Ok(())
        } else {
            Err(format!("{what} out of range"))
        }
    };
    let relative = |target: &Option<i64>| target.map_or(0, |t| t - i64::from(at));
    Ok(match operand {
        Operand::Data(r) => (*r, vec![]),
        Operand::Address(r) => (0o10 | r, vec![]),
        Operand::Indirect(r) => (0o20 | r, vec![]),
        Operand::PostIncrement(r) => (0o30 | r, vec![]),
        Operand::PreDecrement(r) => (0o40 | r, vec![]),
        Operand::Displacement(d, r) => {
            check((-0x8000..0x8000).contains(d), "displacement")?;
            (0o50 | r, vec![*d as u16])
        }
        Operand::Indexed(d, r, index) => {
            check((-0x80..0x80).contains(d), "index displacement")?;
            (0o60 | r, vec![index | (*d as u16 & 0xFF)])
        }
        Operand::AbsoluteShort(a) => (0o70, vec![*a as u16]),
        Operand::AbsoluteLong(a) => (0o71, vec![(*a >> 16) as u16, *a as u16]),
        Operand::PcRelative(target) => {
            let d = relative(target);
            check((-0x8000..0x8000).contains(&d), "PC displacement")?;
            (0o72, vec![d as u16])
        }
        Operand::PcIndexed(target, index) => {
            let d = relative(target);
            check((-0x80..0x80).contains(&d), "PC displacement")?;
            (0o73, vec![index | (d as u16 & 0xFF)])
        }
        Operand::Immediate(v) => {
            let words = match size {
                Size::Byte => {
                    check((-0x80..0x100).contains(v), "immediate")?;
                    vec![*v as u16 & 0xFF]
                }
                Size::Word => {
                    check((-0x8000..0x1_0000).contains(v), "immediate")?;
                    vec![*v as u16]
                }
                Size::Long => {
                    check((-0x8000_0000..0x1_0000_0000).contains(v), "immediate")?;
                    vec![(*v >> 16) as u16, *v as u16]
                }
            };
            (0o74, words)
        }
        Operand::List(_) | Operand::Sr | Operand::Ccr | Operand::Usp => {
            return Err("this operand is not an address".into());
        }
    })
}
