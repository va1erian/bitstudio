//! An assembler for the SPC700 instructions that the driver uses.
//!
//! Its syntax is that of the usual manuals: `#` before a number that is meant
//! itself, `!` before a 16-bit address, and an 8-bit address without either. A
//! line is a label, `NAME = value` or an instruction.

use std::collections::HashMap;

/// The values of labels and constants.
pub(super) type Symbols = HashMap<String, u16>;

/// An operand: what it is, and its value if it has one.
#[derive(Clone, Copy, Debug)]
enum Operand {
    None,
    A,
    X,
    Y,
    Ya,
    Sp,
    /// `(x)+`
    AtX,
    /// `#n`
    Number(u16),
    /// `d`, or a label to branch to
    Direct(u16),
    /// `d+x`
    DirectX(u16),
    /// `[d]+y`
    Pointer(u16),
    /// `!a`
    Absolute(u16),
    /// `!a+x`
    AbsoluteX(u16),
    /// `!a+y`
    AbsoluteY(u16),
}

/// The code lines of `source` with their numbers, from 1.
fn lines(source: &str) -> impl Iterator<Item = (usize, &str)> {
    let code = |line: &'_ str| line.split(';').next().unwrap_or("").len();
    (1..)
        .zip(source.lines())
        .map(move |(number, line)| (number, line[..code(line)].trim()))
        .filter(|(_, line)| !line.is_empty())
}

/// Assembles `source` for the address `origin`, and adds its constants and labels
/// to `symbols`. Errors name the line.
pub(super) fn assemble(
    source: &str,
    origin: u16,
    symbols: &mut Symbols,
) -> Result<Vec<u8>, String> {
    let mut at = usize::from(origin);
    for (number, line) in lines(source) {
        let place = |error| format!("line {number}: {error}");
        if let Some(label) = line.strip_suffix(':') {
            symbols.insert(label.into(), at as u16);
        } else if let Some((name, text)) = line.split_once(" = ") {
            let value = value(text, symbols, true).map_err(place)?;
            symbols.insert(name.trim().into(), value);
        } else {
            at += encode(line, 0, symbols, false).map_err(place)?.len();
        }
    }
    let mut out = Vec::new();
    for (number, line) in lines(source) {
        if !line.ends_with(':') && !line.contains(" = ") {
            let at = origin.wrapping_add(out.len() as u16);
            let code = encode(line, at, symbols, true);
            out.extend(code.map_err(|error| format!("line {number}: {error}"))?);
        }
    }
    Ok(out)
}

/// Sums and differences of names and numbers, and before them `<` or `>` for one of
/// the bytes. A name that is not known is an error only if `all_known`.
fn value(text: &str, symbols: &Symbols, all_known: bool) -> Result<u16, String> {
    if let Some(rest) = text.strip_prefix('<') {
        return Ok(value(rest, symbols, all_known)? & 0xFF);
    }
    if let Some(rest) = text.strip_prefix('>') {
        return Ok(value(rest, symbols, all_known)? >> 8);
    }
    let mut sum = 0u16;
    for part in text.split_inclusive(['+', '-']).scan('+', |sign, part| {
        let term = part.trim_end_matches(['+', '-']);
        let own = std::mem::replace(sign, part.chars().last().unwrap_or('+'));
        Some((own, term.trim()))
    }) {
        let (sign, term) = part;
        let number = match term.strip_prefix('$') {
            Some(digits) => u16::from_str_radix(digits, 16).ok(),
            None => term.parse().ok(),
        };
        let known = number.or_else(|| symbols.get(term).copied());
        let number = match known {
            Some(number) => number,
            None if all_known => return Err(format!("unknown `{term}`")),
            None => 0,
        };
        sum = match sign {
            '-' => sum.wrapping_sub(number),
            _ => sum.wrapping_add(number),
        };
    }
    Ok(sum)
}

fn operand(text: &str, symbols: &Symbols, all_known: bool) -> Result<Operand, String> {
    let value = |text| value(text, symbols, all_known);
    Ok(match text {
        "" => Operand::None,
        "a" => Operand::A,
        "x" => Operand::X,
        "y" => Operand::Y,
        "ya" => Operand::Ya,
        "sp" => Operand::Sp,
        "(x)+" => Operand::AtX,
        _ => {
            if let Some(number) = text.strip_prefix('#') {
                Operand::Number(value(number)?)
            } else if let Some(address) = text.strip_prefix('!') {
                if let Some(address) = address.strip_suffix("+x") {
                    Operand::AbsoluteX(value(address)?)
                } else if let Some(address) = address.strip_suffix("+y") {
                    Operand::AbsoluteY(value(address)?)
                } else {
                    Operand::Absolute(value(address)?)
                }
            } else if let Some(pointer) = text.strip_prefix('[') {
                let pointer = pointer.strip_suffix("]+y").ok_or("only [d]+y")?;
                Operand::Pointer(value(pointer)?)
            } else if let Some(address) = text.strip_suffix("+x") {
                Operand::DirectX(value(address)?)
            } else {
                Operand::Direct(value(text)?)
            }
        }
    })
}

/// The bytes of the instruction in `line` at the address `at`. The opcodes are
/// those of jgenesis cpu/spc700-emu/src/instructions.rs, `execute`.
fn encode(line: &str, at: u16, symbols: &Symbols, all_known: bool) -> Result<Vec<u8>, String> {
    use Operand::{
        A, Absolute, AbsoluteX, AbsoluteY, AtX, Direct, DirectX, None, Number, Pointer, Sp, X, Y,
        Ya,
    };
    let (name, rest) = line.split_once(' ').unwrap_or((line, ""));
    let (first, second) = rest.split_once(',').unwrap_or((rest, ""));
    let operand = |text: &str| operand(text.trim(), symbols, all_known);
    let (first, second) = (operand(first)?, operand(second)?);
    let byte = |value: u16| {
        u8::try_from(value).map_err(|_| format!("{value} does not fit a byte in `{line}`"))
    };
    let short = |code: u8, value: u16| Ok(vec![code, byte(value)?]);
    let long = |code: u8, value: u16| {
        let [low, high] = value.to_le_bytes();
        Ok(vec![code, low, high])
    };
    // How far it is from the end of an instruction of `size` bytes.
    let distance = |target: u16, size: u16| {
        let offset = target.wrapping_sub(at).wrapping_sub(size) as i16;
        match i8::try_from(offset) {
            Ok(offset) => Ok(offset as u8),
            Err(_) if !all_known => Ok(0),
            Err(_) => Err(format!("too far for a branch: `{line}`")),
        }
    };
    let branch = |code: u8, target: u16| Ok(vec![code, distance(target, 2)?]);
    if let Some(base) = arithmetic(name)
        && let A = first
    {
        return match second {
            Number(n) => short(base | 0x08, n),
            Direct(d) => short(base | 0x04, d),
            DirectX(d) => short(base | 0x14, d),
            Pointer(d) => short(base | 0x17, d),
            _ => Err(format!("unsupported instruction `{line}`")),
        };
    }
    match (name, first, second) {
        ("bpl", Direct(to), None) => branch(0x10, to),
        ("bra", Direct(to), None) => branch(0x2F, to),
        ("bcc", Direct(to), None) => branch(0x90, to),
        ("bcs", Direct(to), None) => branch(0xB0, to),
        ("bne", Direct(to), None) => branch(0xD0, to),
        ("beq", Direct(to), None) => branch(0xF0, to),
        ("dbnz", Direct(d), Direct(to)) => Ok(vec![0x6E, byte(d)?, distance(to, 3)?]),
        ("call", Absolute(to), None) => long(0x3F, to),
        ("jmp", Absolute(to), None) => long(0x5F, to),
        ("ret", None, None) => Ok(vec![0x6F]),
        ("mov", A, Number(n)) => short(0xE8, n),
        ("mov", A, Direct(d)) => short(0xE4, d),
        ("mov", A, DirectX(d)) => short(0xF4, d),
        ("mov", A, AbsoluteX(a)) => long(0xF5, a),
        ("mov", A, AbsoluteY(a)) => long(0xF6, a),
        ("mov", A, Pointer(d)) => short(0xF7, d),
        ("mov", A, X) => Ok(vec![0x7D]),
        ("mov", A, Y) => Ok(vec![0xDD]),
        ("mov", X, Number(n)) => short(0xCD, n),
        ("mov", X, Direct(d)) => short(0xF8, d),
        ("mov", X, A) => Ok(vec![0x5D]),
        ("mov", Y, Number(n)) => short(0x8D, n),
        ("mov", Y, Direct(d)) => short(0xEB, d),
        ("mov", Y, A) => Ok(vec![0xFD]),
        ("mov", Sp, X) => Ok(vec![0xBD]),
        ("mov", AtX, A) => Ok(vec![0xAF]),
        ("mov", Direct(d), A) => short(0xC4, d),
        ("mov", DirectX(d), A) => short(0xD4, d),
        ("mov", Direct(d), X) => short(0xD8, d),
        // These two have the source first.
        ("mov", Direct(d), Number(n)) => Ok(vec![0x8F, byte(n)?, byte(d)?]),
        ("mov", Direct(d), Direct(from)) => Ok(vec![0xFA, byte(from)?, byte(d)?]),
        ("movw", Ya, Direct(d)) => short(0xBA, d),
        ("movw", Direct(d), Ya) => short(0xDA, d),
        ("addw", Ya, Direct(d)) => short(0x7A, d),
        ("subw", Ya, Direct(d)) => short(0x9A, d),
        ("cmp", X, Number(n)) => short(0xC8, n),
        ("cmp", Y, Number(n)) => short(0xAD, n),
        ("inc", A, None) => Ok(vec![0xBC]),
        ("inc", X, None) => Ok(vec![0x3D]),
        ("inc", Y, None) => Ok(vec![0xFC]),
        ("inc", Direct(d), None) => short(0xAB, d),
        ("inc", DirectX(d), None) => short(0xBB, d),
        ("dec", A, None) => Ok(vec![0x9C]),
        ("dec", X, None) => Ok(vec![0x1D]),
        ("dec", Y, None) => Ok(vec![0xDC]),
        ("dec", DirectX(d), None) => short(0x9B, d),
        ("asl", A, None) => Ok(vec![0x1C]),
        ("lsr", A, None) => Ok(vec![0x5C]),
        ("rol", Direct(d), None) => short(0x2B, d),
        ("lsr", Direct(d), None) => short(0x4B, d),
        ("ror", Direct(d), None) => short(0x6B, d),
        ("xcn", A, None) => Ok(vec![0x9F]),
        ("mul", Ya, None) => Ok(vec![0xCF]),
        ("div", Ya, X) => Ok(vec![0x9E]),
        ("clrc", None, None) => Ok(vec![0x60]),
        ("setc", None, None) => Ok(vec![0x80]),
        ("push", A, None) => Ok(vec![0x2D]),
        ("push", X, None) => Ok(vec![0x4D]),
        ("push", Y, None) => Ok(vec![0x6D]),
        ("pop", A, None) => Ok(vec![0xAE]),
        ("pop", X, None) => Ok(vec![0xCE]),
        ("pop", Y, None) => Ok(vec![0xEE]),
        _ => Err(format!("unsupported instruction `{line}`")),
    }
}

/// The first opcode of an operation on A.
fn arithmetic(name: &str) -> Option<u8> {
    Some(match name {
        "or" => 0x00,
        "and" => 0x20,
        "eor" => 0x40,
        "cmp" => 0x60,
        "adc" => 0x80,
        "sbc" => 0xA0,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{Symbols, assemble};

    fn bytes(source: &str) -> Result<Vec<u8>, String> {
        assemble(source, 0x0200, &mut Symbols::new())
    }

    #[test]
    fn instructions_have_known_bytes() {
        let source = "
            WHERE = $20
        here:
            mov x,#$EF      ; a comment
            mov sp,x
            mov $F1,#$30
            mov a,WHERE+1+x
            cmp a,[WHERE]+y
            mov a,!there-1+y
            adc a,#>there
            dbnz WHERE,here
            beq there
        there:
            ret";
        let wanted = [
            0xCD, 0xEF, 0xBD, 0x8F, 0x30, 0xF1, 0xF4, 0x21, 0x77, 0x20, 0xF6, 0x13, 0x02, 0x88,
            0x02, 0x6E, 0x20, 0xEE, 0xF0, 0x00, 0x6F,
        ];
        assert_eq!(bytes(source).unwrap(), wanted);
    }

    #[test]
    fn mistakes_are_named_with_their_line() {
        let far = format!("here:\n{}bra here", "ret\n".repeat(200));
        for (source, wanted) in [
            ("ret\nbra nowhere", "line 2: unknown `nowhere`"),
            ("mov a,#$100", "line 1: 256 does not fit a byte"),
            ("sleep", "line 1: unsupported instruction `sleep`"),
            (&far, "line 202: too far for a branch"),
        ] {
            let error = bytes(source).unwrap_err();
            assert!(error.contains(wanted), "{error}");
        }
    }
}
