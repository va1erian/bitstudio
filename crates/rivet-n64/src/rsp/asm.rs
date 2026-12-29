//! Reading a program for the RSP.
//!
//! A line is `label: instruction | instruction ; comment`, and each part may be missing.
//! Labels that begin with a dot belong to the last one that does not. `name = value` names a
//! number, or a register if the value is one: `$v7` for a vector, and `$v7.e3` for one of its
//! lanes. The sections are `section code` and `section data`; in the second, `dw` and `dh` have
//! numbers, `ds` room for so many bytes, and `align` goes on at a multiple. There are no
//! macros but `li` for a number of 16 bits, `move`, `b`, `beqz` and `bnez`.

use std::collections::BTreeMap;

use rivet_mips::Error;

use super::ops::{self, Form};

/// The bytes of each of its two memories.
const MEMORY: usize = 4096;

/// A program for the RSP.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Microcode {
    /// Its instructions.
    pub code: Vec<u8>,
    /// What is in its other memory when it begins.
    pub data: Vec<u8>,
    /// The addresses of the labels in both.
    pub labels: BTreeMap<String, i64>,
}

/// Something that the source names.
#[derive(Clone, Debug)]
enum Named {
    Number(i64),
    Alias(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Code,
    Data,
}

struct Assembler {
    names: BTreeMap<String, Named>,
    /// The last label without a dot.
    scope: String,
    section: Section,
    out: Microcode,
    /// The first time, labels further on are not known yet, and count as 0.
    is_last: bool,
}

/// Makes a program of a source.
///
/// # Errors
///
/// When it cannot be read, or does not fit in the memories.
pub fn assemble(source: &str) -> Result<Microcode, Error> {
    let first = pass(source, BTreeMap::new(), false)?;
    Ok(pass(source, first.names, true)?.out)
}

fn pass(source: &str, names: BTreeMap<String, Named>, is_last: bool) -> Result<Assembler, Error> {
    let mut assembler = Assembler {
        names,
        scope: String::new(),
        section: Section::Code,
        out: Microcode::default(),
        is_last,
    };
    for (number, line) in source.lines().enumerate() {
        let line = line.split(';').next().unwrap_or_default().trim();
        let read = assembler.line(line);
        read.map_err(|what| Error::Source(number + 1, what))?;
    }
    let out = &assembler.out;
    for (what, bytes) in [("code", out.code.len()), ("data", out.data.len())] {
        if bytes > MEMORY {
            return Err(Error::Invalid(format!("{bytes} bytes of {what}")));
        }
    }
    Ok(assembler)
}

type Read<T> = Result<T, String>;

impl Assembler {
    fn line(&mut self, mut line: &str) -> Read<()> {
        if let Some((label, rest)) = line.split_once(':') {
            self.label(label.trim())?;
            line = rest.trim();
        }
        if let Some((name, value)) = line.split_once(" = ") {
            let value = value.trim();
            let named = match value.strip_prefix('$') {
                Some(register) => Named::Alias(register.to_owned()),
                None => Named::Number(self.number(value)?),
            };
            self.names.insert(name.trim().to_owned(), named);
            return Ok(());
        }
        for part in line.split(" | ").map(str::trim).filter(|p| !p.is_empty()) {
            self.statement(part)?;
        }
        Ok(())
    }

    fn label(&mut self, label: &str) -> Read<()> {
        let full = self.full(label);
        if !label.starts_with('.') {
            self.scope = label.to_owned();
        }
        let at = match self.section {
            Section::Code => self.out.code.len(),
            Section::Data => self.out.data.len(),
        } as i64;
        if self.is_last && !matches!(self.names.get(&full), Some(Named::Number(n)) if *n == at) {
            return Err(format!("the room before `{label}` is only known after it"));
        }
        self.out.labels.insert(full.clone(), at);
        self.names.insert(full, Named::Number(at));
        Ok(())
    }

    fn full(&self, name: &str) -> String {
        match name.starts_with('.') {
            true => format!("{}{name}", self.scope),
            false => name.to_owned(),
        }
    }

    fn statement(&mut self, text: &str) -> Read<()> {
        let (name, rest) = text.split_once(' ').unwrap_or((text, ""));
        let words: Vec<&str> = match rest.trim() {
            "" => Vec::new(),
            rest => rest.split(',').map(str::trim).collect(),
        };
        match (name, &words[..]) {
            ("section", ["code"]) => self.section = Section::Code,
            ("section", ["data"]) => self.section = Section::Data,
            ("dw" | "dh", numbers) => {
                let bytes = if name == "dw" { 4 } else { 2 };
                for number in numbers {
                    let number = (self.number(number)? as i32).to_be_bytes();
                    self.bytes().extend(&number[4 - bytes..]);
                }
            }
            ("ds", [count]) => {
                let count = self.number(count)?;
                let end = self.bytes().len() + usize::try_from(count).map_err(|e| e.to_string())?;
                self.bytes().resize(end.min(MEMORY + 1), 0);
            }
            ("align", [to]) => {
                let to = self.number(to)?.max(1) as usize;
                let end = self.bytes().len().next_multiple_of(to);
                self.bytes().resize(end, 0);
            }
            _ => {
                let word = self.instruction(name, &words)?;
                self.out.code.extend(word.to_be_bytes());
            }
        }
        Ok(())
    }

    fn bytes(&mut self) -> &mut Vec<u8> {
        match self.section {
            Section::Code => &mut self.out.code,
            Section::Data => &mut self.out.data,
        }
    }

    fn instruction(&self, name: &str, words: &[&str]) -> Read<u32> {
        match (name, words) {
            ("li", [to, number]) => {
                let is_signed = self.number(number)? < 0x8000;
                let name = if is_signed { "addiu" } else { "ori" };
                self.instruction(name, &[to, "zero", number])
            }
            ("move", [to, from]) => self.instruction("or", &[to, from, "zero"]),
            ("b", [label]) => self.instruction("beq", &["zero", "zero", label]),
            ("beqz", [from, label]) => self.instruction("beq", &[from, "zero", label]),
            ("bnez", [from, label]) => self.instruction("bne", &[from, "zero", label]),
            _ => {
                let (form, bits) = ops::find(name).ok_or(format!("no instruction `{name}`"))?;
                let fields = self.fields(form, words)?;
                Ok(bits | fields)
            }
        }
    }

    fn fields(&self, form: Form, words: &[&str]) -> Read<u32> {
        let fields = match (form, words) {
            (Form::Three, [d, s, t]) => {
                self.scalar(d)? << 11 | self.scalar(s)? << 21 | self.scalar(t)? << 16
            }
            (Form::Shift, [d, t, by]) => {
                let by = self.within(by, 0..32)?;
                self.scalar(d)? << 11 | self.scalar(t)? << 16 | by << 6
            }
            (Form::Number, [t, s, number]) => {
                let number = self.within(number, -0x8000..0x1_0000)? & 0xFFFF;
                self.scalar(t)? << 16 | self.scalar(s)? << 21 | number
            }
            (Form::Upper, [t, number]) => {
                self.scalar(t)? << 16 | self.within(number, 0..0x1_0000)?
            }
            (Form::Memory, [t, place]) => {
                let (offset, base) = self.place(place)?;
                let offset = i16::try_from(offset).map_err(|_| format!("`{place}` is too far"))?;
                self.scalar(t)? << 16 | base << 21 | u32::from(offset as u16)
            }
            (Form::Branch, [s, t, label]) => {
                self.scalar(s)? << 21 | self.scalar(t)? << 16 | self.distance(label)?
            }
            (Form::Sign(condition), [s, label]) => {
                self.scalar(s)? << 21 | condition << 16 | self.distance(label)?
            }
            (Form::Jump, [label]) => self.within(label, 0..MEMORY as i64)? >> 2,
            (Form::Register, [s]) => self.scalar(s)? << 21,
            (Form::Alone, []) => 0,
            (Form::Control, [t, register]) => {
                self.scalar(t)? << 16 | self.within(register, 0..16)? << 11
            }
            (Form::Lane, [t, vector]) => {
                let (register, byte) = self.byte(vector)?;
                self.scalar(t)? << 16 | register << 11 | byte << 7
            }
            (Form::Vector, [d, s, t]) => {
                let (t, lanes) = self.lanes(t)?;
                self.vector(d)? << 6 | self.vector(s)? << 11 | t << 16 | lanes << 21
            }
            (Form::Accumulator, [d, part]) => {
                self.vector(d)? << 6 | (8 + self.within(part, 0..3)?) << 21
            }
            (Form::Single, [d, t]) => {
                let ((d, to), (t, from)) = (self.lanes(d)?, self.lanes(t)?);
                if to < 8 || from < 8 {
                    return Err("one lane of each is wanted".into());
                }
                d << 6 | to << 11 | t << 16 | from << 21
            }
            (Form::Slices(bytes), [t, place]) => {
                let (offset, base) = self.place(place)?;
                // The last quarter of the memory is also before its beginning.
                let is_last = (MEMORY as i64 * 3 / 4..MEMORY as i64).contains(&offset);
                let offset = if is_last {
                    offset - MEMORY as i64
                } else {
                    offset
                };
                if offset % bytes != 0 || !(-64..64).contains(&(offset / bytes)) {
                    return Err(format!("`{place}` cannot be reached"));
                }
                let (t, byte) = self.byte(t)?;
                let steps = (offset / bytes) as u32 & 0x7F;
                base << 21 | t << 16 | byte << 7 | steps
            }
            _ => return Err("other operands are wanted".into()),
        };
        Ok(fields)
    }

    /// What a name stands for in the end.
    fn resolved<'a>(&'a self, name: &'a str) -> &'a str {
        match self.names.get(name) {
            Some(Named::Alias(register)) => register,
            _ => name,
        }
    }

    fn scalar(&self, name: &str) -> Read<u32> {
        ops::scalar(self.resolved(name)).ok_or(format!("no register `{name}`"))
    }

    /// The number of a vector without lanes.
    fn vector(&self, name: &str) -> Read<u32> {
        match self.split(name)? {
            (register, None) => Ok(register),
            _ => Err(format!("`{name}` cannot have lanes here")),
        }
    }

    /// A vector and what comes after its dot, which may be in the name for it.
    fn split<'a>(&'a self, name: &'a str) -> Read<(u32, Option<&'a str>)> {
        let (base, mut lane) = match name.split_once('.') {
            Some((base, lane)) => (base, Some(lane)),
            None => (name, None),
        };
        let mut base = self.resolved(base);
        if let Some((register, inner)) = base.split_once('.') {
            if lane.is_some() {
                return Err(format!("`{name}` has two lanes"));
            }
            (base, lane) = (register, Some(inner));
        }
        let number = base.strip_prefix('v').and_then(|n| n.parse().ok());
        let register = number.filter(|n| *n < 32);
        Ok((register.ok_or(format!("no vector `{name}`"))?, lane))
    }

    fn lanes(&self, name: &str) -> Read<(u32, u32)> {
        let (register, lanes) = self.split(name)?;
        let lanes = match lanes {
            None => 0,
            Some(lanes) => ops::lanes(lanes).ok_or(format!("no lanes `{name}`"))?,
        };
        Ok((register, lanes))
    }

    /// A vector and a byte in it: `.b3`, or the first of a lane, `.e3`.
    fn byte(&self, name: &str) -> Read<(u32, u32)> {
        let (register, byte) = self.split(name)?;
        let byte = match byte.map(|b| b.split_at_checked(1)) {
            None => Some(0),
            Some(Some(("b", n))) => n.parse().ok().filter(|n| *n < 16),
            Some(Some(("e", n))) => n.parse().ok().filter(|n| *n < 8).map(|n: u32| n * 2),
            _ => None,
        };
        Ok((register, byte.ok_or(format!("no byte `{name}`"))?))
    }

    /// `offset(register)`, where the offset may be missing.
    fn place(&self, text: &str) -> Read<(i64, u32)> {
        let wrong = || format!("`{text}` is no place");
        let (offset, base) = text.split_once('(').ok_or_else(wrong)?;
        let base = base.strip_suffix(')').ok_or_else(wrong)?;
        let offset = match offset.trim() {
            "" => 0,
            offset => self.number(offset)?,
        };
        Ok((offset, self.scalar(base.trim())?))
    }

    /// How far a branch goes, in instructions from the one behind it.
    fn distance(&self, label: &str) -> Read<u32> {
        let words = (self.number(label)? - self.out.code.len() as i64 - 4) >> 2;
        Ok(words as u32 & 0xFFFF)
    }

    fn within(&self, text: &str, range: std::ops::Range<i64>) -> Read<u32> {
        let number = self.number(text)?;
        match range.contains(&number) {
            true => Ok(number as u32),
            false => Err(format!("`{text}` is {number}, which is too much")),
        }
    }

    /// Numbers and names, added, subtracted, multiplied, shifted and put together by `or`,
    /// the tightest first.
    fn number(&self, text: &str) -> Read<i64> {
        // From the loosest operators to the tightest, and of those the last one.
        for operators in [&["|"][..], &["<<"], &["+", "-"], &["*"]] {
            let found = operators
                .iter()
                .filter_map(|op| Some((text.rfind(op)?, *op)));
            let Some((at, op)) = found.max().filter(|(at, _)| *at > 0) else {
                continue;
            };
            let [a, b] = [&text[..at], &text[at + op.len()..]].map(|part| self.number(part.trim()));
            let (a, b) = (a?, b?);
            return Ok(match op {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                "<<" => a << b.clamp(0, 31),
                _ => a | b,
            });
        }
        self.single(text.trim())
    }

    fn single(&self, text: &str) -> Read<i64> {
        let (sign, digits) = match text.strip_prefix('-') {
            Some(digits) => (-1, digits),
            None => (1, text),
        };
        if digits.starts_with(|c: char| c.is_ascii_digit()) {
            let parsed = match digits.strip_prefix("0x") {
                Some(hex) => i64::from_str_radix(hex, 16),
                None => digits.parse(),
            };
            return parsed
                .map(|n| n * sign)
                .map_err(|_| format!("`{text}` is no number"));
        }
        match self.names.get(&self.full(digits)) {
            Some(Named::Number(number)) => Ok(number * sign),
            None if !self.is_last => Ok(0),
            _ => Err(format!("nothing is called `{digits}`")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(source: &str) -> Vec<u32> {
        let code = assemble(source).expect("it is right").code;
        let words = code.as_chunks::<4>().0.iter();
        words.map(|word| u32::from_be_bytes(*word)).collect()
    }

    /// Against the formulas of `rsp.inc`, worked out apart from this assembler.
    #[test]
    fn instructions_have_the_right_bits() {
        let source = "x = $v13
            one = $v7.e0
            vmudh x, v10, one | lqv v10, 16(s1)
            vsar v28, 1 | sdv v3.b8, -8(t4)
            vrcph v12.e1, v11.e2 | mfc2 t1, v18.e3
            loop: bnez t0, loop | mtc0 t0, 9
            li a0, 0xCF00 | stv v16.b2, 16(k0)";
        let expected = [
            0x4B07_5347,
            0xCA2A_2001,
            0x4B20_071D,
            0xE983_1C7F,
            0x4B4B_4B32,
            0x4809_9300,
            0x1500_FFFF,
            0x4088_4800,
            0x3404_CF00,
            0xEB50_5901,
        ];
        let found = words(source);
        for (at, (found, expected)) in found.iter().zip(expected).enumerate() {
            assert_eq!(
                *found, expected,
                "the word {at}: {found:08x} {expected:08x}"
            );
        }
    }

    #[test]
    fn data_has_labels_and_room() {
        let source = "section data
            a: dw 1, -1
            b: dh 3
            align 8
            c: ds 4
            section code
            lw t0, c-a(zero)
            li t0, 32-8*2-1<<1|-4+5";
        let program = assemble(source).expect("it is right");
        assert_eq!(program.data.len(), 20);
        assert_eq!(program.labels["c"], 16);
        assert_eq!(program.code, [0x8C, 0x08, 0, 16, 0x24, 0x08, 0, 31]);
    }

    #[test]
    fn mistakes_are_reported_with_their_line() {
        for wrong in [
            "vadd v1, v2, v32",
            "vadd v1.e0, v2, v3",
            "vmov v1, v2.e0",
            "lqv v1, 8(s0)",
            "lw t0, there(zero)",
            "sll t0, t0, 32",
            "addu t0, t1",
            "jump t0",
        ] {
            let error = assemble(&format!("nop\n{wrong}")).err();
            assert!(
                matches!(error, Some(Error::Source(2, _))),
                "{wrong}: {error:?}"
            );
        }
    }

    /// Each label was counted from what the room is without the constant.
    #[test]
    fn room_that_is_only_known_later_is_a_mistake() {
        let error = assemble("section data\nds LATER\nafter: dw 0\nLATER = 4").err();
        assert!(matches!(error, Some(Error::Source(3, _))), "{error:?}");
    }
}
