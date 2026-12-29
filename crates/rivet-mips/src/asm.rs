//! Reading a runtime that is written by hand.
//!
//! A line is `label: instruction ; comment`, and each part may be missing. Labels that
//! begin with a dot belong to the last one that does not. Besides the instructions of
//! [`Inst`] there are `nop`, `move`, `li`, `la`, `beqz`, `bnez`, and loads and stores
//! with a label in place of an address, which change `at`. The registers of the second
//! processor are numbers. The directives are `section`
//! (`text`, `data`, `bss` or `start`), `db`, `dw`, `ds`, `align` and `name = value`.

mod number;

use std::collections::HashMap;

use crate::inst::Part;
use crate::link::load_address;
use crate::{Branch, DataMemory, Error, Geometry, Immediate, Inst, Item, Memory, MulDiv, Reg};
use crate::{Section, Shift, ThreeReg, Transfer, Value};

/// The most zeros one `ds` makes: all the memory of the larger console.
const MOST_SPACE: i32 = 0x40_0000;

/// Reads a source.
///
/// # Errors
///
/// [`Error::Source`] for the first line that means nothing.
pub fn parse(source: &str) -> Result<Vec<Item>, Error> {
    let mut parser = Parser::default();
    for (index, line) in source.lines().enumerate() {
        let read = parser.line(line);
        read.map_err(|what| Error::Source(index + 1, what))?;
    }
    Ok(parser.items)
}

#[derive(Default)]
struct Parser {
    items: Vec<Item>,
    constants: HashMap<String, i32>,
    /// The last label without a dot.
    scope: String,
}

impl Parser {
    fn line(&mut self, line: &str) -> Result<(), String> {
        let mut code = line.split(';').next().unwrap_or("").trim();
        if let Some((label, rest)) = code.split_once(':') {
            let name = self.label(label.trim())?;
            if !label.trim().starts_with('.') {
                self.scope.clone_from(&name);
            }
            self.items.push(Item::Label(name));
            code = rest.trim();
        }
        if let Some((name, value)) = code.split_once('=') {
            let value = self.number(value)?;
            self.constants.insert(name.trim().into(), value);
            return Ok(());
        }
        let (word, rest) = code.split_once(char::is_whitespace).unwrap_or((code, ""));
        let operands: Vec<&str> = match rest.trim() {
            "" => Vec::new(),
            rest => rest.split(',').map(str::trim).collect(),
        };
        if word.is_empty() || self.directive(word, &operands)? {
            return Ok(());
        }
        let instructions = self.instruction(word, &operands)?;
        self.items.extend(instructions.into_iter().map(Item::Inst));
        Ok(())
    }

    /// Does what `word` says if it is a directive.
    fn directive(&mut self, word: &str, operands: &[&str]) -> Result<bool, String> {
        let one = || match operands {
            [one] => Ok(*one),
            _ => Err(format!("`{word}` takes one operand")),
        };
        match word {
            "section" => {
                let section = match one()? {
                    "text" => Section::Text,
                    "data" => Section::Data,
                    "bss" => Section::Bss,
                    "start" => Section::Start,
                    other => return Err(format!("no section `{other}`")),
                };
                self.items.push(Item::Section(section));
            }
            "db" => {
                let bytes = operands.iter().map(|operand| self.byte(operand));
                let bytes = bytes.collect::<Result<_, _>>()?;
                self.items.push(Item::Bytes(bytes));
            }
            "dw" => {
                for operand in operands {
                    let value = self.value(operand)?;
                    self.items.push(Item::Word(value));
                }
            }
            "ds" => {
                let bytes = self.number(one()?)?;
                if !(0..=MOST_SPACE).contains(&bytes) {
                    return Err(format!("no room for {bytes} bytes"));
                }
                self.items.push(Item::Space(bytes as u32));
            }
            "align" => {
                let to = self.number(one()?)? as u32;
                if !to.is_power_of_two() || to > 0x1000 {
                    return Err(format!("cannot align to {to}"));
                }
                self.items.push(Item::Align(to));
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn instruction(&self, word: &str, operands: &[&str]) -> Result<Vec<Inst>, String> {
        if let Some(op) = Memory::named(word) {
            return self.memory(op, operands);
        }
        if let Some(op) = DataMemory::named(word) {
            let [number, place] = operands else {
                return Err(format!("`{word}` takes a number and a place"));
            };
            let Some((offset, base)) = self.place(place)? else {
                return Err(format!("`{place}` has no register to add it to"));
            };
            let number = self.data(number)?;
            return Ok(vec![Inst::DataMemory(op, number, offset, base)]);
        }
        if word == "la" {
            let [to, place] = operands else {
                return Err("`la` takes a register and a label".into());
            };
            let Value::Symbol(name, add, _) = self.value(place)? else {
                return Err(format!("`{place}` is no label"));
            };
            return Ok(load_address(register(to)?, &name, add).into());
        }
        if word == "li" {
            let [to, number] = operands else {
                return Err("`li` takes a register and a number".into());
            };
            return Ok(Inst::load(register(to)?, self.number(number)?));
        }
        self.plain(word, operands).map(|inst| vec![inst])
    }

    /// An instruction that is one, whatever is in it.
    fn plain(&self, word: &str, operands: &[&str]) -> Result<Inst, String> {
        let reg = |at: usize| register(operands[at]);
        let label = |at: usize| self.label(operands[at]);
        let count = operands.len();
        Ok(match (word, count) {
            ("nop", 0) => Inst::NOP,
            ("move", 2) => Inst::copy(reg(0)?, reg(1)?),
            ("lui", 2) => Inst::Lui(reg(0)?, self.value(operands[1])?),
            ("mfhi", 1) => Inst::Mfhi(reg(0)?),
            ("mflo", 1) => Inst::Mflo(reg(0)?),
            ("mthi", 1) => Inst::Mthi(reg(0)?),
            ("mtlo", 1) => Inst::Mtlo(reg(0)?),
            ("rfe", 0) => Inst::Rfe,
            ("eret", 0) => Inst::Eret,
            ("cache", 2) => {
                let place = self.place(operands[1])?;
                let (offset, base) = place.ok_or("`cache` takes a number and a place")?;
                Inst::Cache(self.data(operands[0])?, offset, base)
            }
            ("j", 1) => Inst::Jump(label(0)?),
            ("jal", 1) => Inst::Call(label(0)?),
            ("jr", 1) => Inst::JumpReg(reg(0)?),
            ("beqz", 2) => Inst::Branch(Branch::Eq, reg(0)?, Reg::ZERO, label(1)?),
            ("bnez", 2) => Inst::Branch(Branch::Ne, reg(0)?, Reg::ZERO, label(1)?),
            _ => {
                if let (Some(op), 3) = (ThreeReg::named(word), count) {
                    Inst::ThreeReg(op, reg(0)?, reg(1)?, reg(2)?)
                } else if let (Some(op), 3) = (Shift::named(word), count) {
                    let by = self.number(operands[2])?;
                    let by = u8::try_from(by).ok().filter(|by| *by < 32);
                    Inst::Shift(op, reg(0)?, reg(1)?, by.ok_or("shifts go up to 31")?)
                } else if let (Some(op), 3) = (Immediate::named(word), count) {
                    Inst::Immediate(op, reg(0)?, reg(1)?, self.value(operands[2])?)
                } else if let (Some(op), 2) = (MulDiv::named(word), count) {
                    Inst::MulDiv(op, reg(0)?, reg(1)?)
                } else if let (Some(op), 0) = (Geometry::named(word), count) {
                    Inst::Geometry(op)
                } else if let (Some(op), 2) = (Transfer::named(word), count) {
                    Inst::Transfer(op, reg(0)?, self.data(operands[1])?)
                } else {
                    return self.branch(word, operands);
                }
            }
        })
    }

    fn branch(&self, word: &str, operands: &[&str]) -> Result<Inst, String> {
        let op = Branch::named(word);
        match (op, operands) {
            (Some(op @ (Branch::Eq | Branch::Ne)), [a, b, to]) => {
                let (a, b) = (register(a)?, register(b)?);
                Ok(Inst::Branch(op, a, b, self.label(to)?))
            }
            (Some(op), [a, to]) if !matches!(op, Branch::Eq | Branch::Ne) => {
                let to = self.label(to)?;
                Ok(Inst::Branch(op, register(a)?, Reg::ZERO, to))
            }
            _ => Err(format!("no `{word}` with {} operands", operands.len())),
        }
    }

    fn memory(&self, op: Memory, operands: &[&str]) -> Result<Vec<Inst>, String> {
        let [value, place] = operands else {
            return Err(format!("`{}` takes a register and a place", op.text()));
        };
        let value = register(value)?;
        if let Some((offset, base)) = self.place(place)? {
            return Ok(vec![Inst::Memory(op, value, offset, base)]);
        }
        let Value::Symbol(name, add, Part::Whole) = self.value(place)? else {
            return Err(format!("`{place}` has no register to add it to"));
        };
        let part = |part| Value::Symbol(name.clone(), add, part);
        Ok(vec![
            Inst::Lui(Reg::AT, part(Part::High)),
            Inst::Memory(op, value, part(Part::Low), Reg::AT),
        ])
    }

    /// `offset(base)`, unless there is no base.
    fn place(&self, text: &str) -> Result<Option<(Value, Reg)>, String> {
        // It is in the last parentheses: `%lo(name)(t0)` has others.
        let Some((offset, base)) = text.strip_suffix(')').and_then(|t| t.rsplit_once('(')) else {
            return Ok(None);
        };
        let offset = match offset {
            "" => Value::Number(0),
            offset => self.value(offset)?,
        };
        Ok(Some((offset, register(base)?)))
    }

    /// The number of a register of another processor.
    fn data(&self, text: &str) -> Result<u8, String> {
        let number = self.number(text)?;
        let known = u8::try_from(number).ok().filter(|number| *number < 32);
        known.ok_or_else(|| format!("there is no register {number}"))
    }

    fn byte(&self, text: &str) -> Result<u8, String> {
        let number = self.number(text)?;
        u8::try_from(number).map_err(|_| format!("{number} is no byte"))
    }

    /// The full name of a label.
    fn label(&self, name: &str) -> Result<String, String> {
        let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.';
        if name.is_empty() || !name.chars().all(word) {
            return Err(format!("`{name}` is no label"));
        }
        let local = name.starts_with('.');
        Ok(if local {
            format!("{}{name}", self.scope)
        } else {
            name.into()
        })
    }

    fn number(&self, text: &str) -> Result<i32, String> {
        number::read(text, &self.constants)
    }

    /// A number, a label with a number added, or part of one in `%hi()` or `%lo()`.
    fn value(&self, text: &str) -> Result<Value, String> {
        for (start, part) in [("%hi(", Part::High), ("%lo(", Part::Low)] {
            let inner = text.strip_prefix(start).and_then(|t| t.strip_suffix(')'));
            if let Some(inner) = inner {
                return match self.value(inner)? {
                    Value::Symbol(name, add, Part::Whole) => Ok(Value::Symbol(name, add, part)),
                    _ => Err(format!("`{inner}` is no label")),
                };
            }
        }
        let end = text.find(['+', '-']).unwrap_or(text.len());
        let name = text[..end].trim();
        let starts_label = name.starts_with(|c: char| c.is_ascii_alphabetic() || "._".contains(c));
        if !starts_label || self.constants.contains_key(name) || name.contains(['|', '<', '*']) {
            return self.number(text).map(Value::Number);
        }
        let add = match text[end..].trim() {
            "" => 0,
            // `name - a + b` has to stay `name + (0 - a + b)`.
            rest => self.number(&format!("0 {rest}"))?,
        };
        Ok(Value::Symbol(self.label(name)?, add, Part::Whole))
    }
}

fn register(name: &str) -> Result<Reg, String> {
    Reg::named(name).ok_or_else(|| format!("`{name}` is no register"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrong(source: &str) -> (usize, String) {
        match parse(source) {
            Err(Error::Source(line, what)) => (line, what),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn labels_with_a_dot_belong_to_the_last_one_without() {
        let items = parse("one: j .end\n.end:\ntwo:\n.end: j .end").expect("it parses");
        let jumps = items.iter().filter_map(|item| match item {
            Item::Inst(Inst::Jump(to)) => Some(to.as_str()),
            _ => None,
        });
        assert_eq!(jumps.collect::<Vec<_>>(), ["one.end", "two.end"]);
    }

    #[test]
    fn shorthands_become_instructions() {
        let source =
            "PORT = $1040\n li t0, $1F800000 | PORT\n lw t1, place + 4\n sh t1, PORT+2(t0)";
        let items = parse(source).expect("it parses");
        let text = items.iter().map(|item| match item {
            Item::Inst(inst) => inst.to_string(),
            other => panic!("{other:?}"),
        });
        let expected = [
            "lui t0, 8064",
            "ori t0, t0, 4160",
            "lui at, %hi(place+4)",
            "lw t1, %lo(place+4)(at)",
            "sh t1, 4162(t0)",
        ];
        assert_eq!(text.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn mistakes_have_a_line() {
        assert_eq!(
            wrong("nop\n frob t0"),
            (2, "no `frob` with 1 operands".into())
        );
        assert_eq!(wrong("move t0, x9").1, "`x9` is no register");
        assert_eq!(wrong("sll t0, t0, 32").1, "shifts go up to 31");
        assert_eq!(wrong("db 256").1, "256 is no byte");
        assert_eq!(wrong("lw t0, 4").1, "`4` has no register to add it to");
        assert_eq!(wrong("section rom").1, "no section `rom`");
        assert_eq!(wrong("ds -1").1, "no room for -1 bytes");
        assert_eq!(wrong("mtc2 t0, 32").1, "there is no register 32");
        assert_eq!(wrong("swc2 14, 4").1, "`4` has no register to add it to");
        assert_eq!(wrong("align 3").1, "cannot align to 3");
    }
}
