//! Putting code and data at their addresses.

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::inst::Part;
use rivet_mir::Ty;

use crate::{Error, Immediate, Inst, Processor, Reg, Value, delays};

/// Where something is kept. A program is [`Section::Text`], then [`Section::Data`] and
/// [`Section::Start`], which shares its place with [`Section::Bss`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// Code and what never changes.
    Text,
    /// Variables that do not begin with 0. What is near the end of it is close to
    /// [`Reg::GP`].
    Data,
    /// Variables that begin with 0, once the program has made them so. What is near its beginning is close to
    /// [`Reg::GP`], which points there.
    Bss,
    /// What nobody needs once the program has started. It lies where the variables come
    /// afterwards.
    Start,
}

/// A piece of a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// What follows goes to this section.
    Section(Section),
    /// A name for the next address.
    Label(String),
    /// An instruction.
    Inst(Inst),
    /// 32 bits.
    Word(Value),
    /// Numbers of a type, in the byte order of the processor.
    Numbers(Ty, Vec<i32>),
    /// Other data.
    Bytes(Vec<u8>),
    /// So many zeros.
    Space(u32),
    /// Zeros up to a multiple of this.
    Align(u32),
}

/// A linked program.
#[derive(Clone, Debug)]
pub struct Linked {
    /// Text, data and what is only for the start.
    pub bytes: Vec<u8>,
    /// Where the variables begin that are to be 0, and what is only for the start.
    pub bss: u32,
    /// The first address behind both.
    pub end: u32,
    /// Every label, and `__gp`, `__bss` and `__end`.
    pub symbols: HashMap<String, u32>,
    /// Addresses, bits and text of the instructions, with the labels.
    pub listing: String,
}

/// Puts the pieces of a program at `base` and the addresses behind it.
///
/// # Errors
///
/// If a label is not there, there twice, or too far away.
pub fn link(items: Vec<Item>, base: u32, processor: Processor) -> Result<Linked, Error> {
    let [text, data, bss, first] = by_section(items);
    let text = delays::fill(text, processor);
    let mut symbols = HashMap::new();
    let mut at = base;
    at = place(&text, at, &mut symbols)?;
    at = place(&data, at, &mut symbols)?;
    let start = at;
    let end = place(&bss, at, &mut symbols)?;
    let first_end = place(&first, at, &mut symbols)?;
    for (name, value) in [("__gp", start), ("__bss", start), ("__end", end)] {
        symbols.insert(name.into(), value);
    }
    let mut writer = Writer {
        processor,
        base,
        symbols: &symbols,
        bytes: Vec::with_capacity((first_end - base) as usize),
        listing: String::new(),
    };
    writer.section(&text)?;
    writer.section(&data)?;
    writer.section(&first)?;
    let (bytes, listing) = (writer.bytes, writer.listing);
    Ok(Linked {
        bytes,
        bss: start,
        end: end.max(first_end),
        symbols,
        listing,
    })
}

fn by_section(items: Vec<Item>) -> [Vec<Item>; 4] {
    let mut sections = [const { Vec::new() }; 4];
    let mut to = Section::Text;
    for item in items {
        match item {
            Item::Section(section) => to = section,
            item => sections[to as usize].push(item),
        }
    }
    sections
}

/// How many bytes `item` takes at the address `at`.
fn size(item: &Item, at: u32) -> u32 {
    match item {
        Item::Section(_) | Item::Label(_) => 0,
        Item::Inst(_) | Item::Word(_) => 4,
        Item::Numbers(ty, values) => ty.bytes() * values.len() as u32,
        Item::Bytes(bytes) => bytes.len() as u32,
        Item::Space(bytes) => *bytes,
        Item::Align(to) => at.next_multiple_of(*to) - at,
    }
}

/// Finds the address of every label in a section that begins at `at`, and returns
/// where the next one does.
fn place(items: &[Item], mut at: u32, symbols: &mut HashMap<String, u32>) -> Result<u32, Error> {
    for item in items {
        if let Item::Label(name) = item
            && symbols.insert(name.clone(), at).is_some()
        {
            return Err(Error::Link(format!("`{name}` is defined twice")));
        }
        if matches!(item, Item::Inst(_) | Item::Word(_)) && !at.is_multiple_of(4) {
            return Err(Error::Link(format!("a word at the odd address {at:08X}")));
        }
        at += size(item, at);
    }
    Ok(at.next_multiple_of(4))
}

struct Writer<'s> {
    processor: Processor,
    base: u32,
    symbols: &'s HashMap<String, u32>,
    bytes: Vec<u8>,
    listing: String,
}

impl Writer<'_> {
    fn at(&self) -> u32 {
        self.base + self.bytes.len() as u32
    }

    fn address(&self, name: &str) -> Result<u32, Error> {
        let found = self.symbols.get(name).copied();
        found.ok_or_else(|| Error::Link(format!("`{name}` is not defined")))
    }

    fn section(&mut self, items: &[Item]) -> Result<(), Error> {
        for item in items {
            match item {
                Item::Section(_) => {}
                Item::Label(name) => {
                    let _ = writeln!(self.listing, "{name}:");
                }
                Item::Inst(inst) => {
                    let word = self.encode(inst)?;
                    let _ = writeln!(self.listing, "{:08X}  {word:08X}  {inst}", self.at());
                    self.bytes.extend(self.processor.bytes(word));
                }
                Item::Word(value) => {
                    let word = self.resolve(value)?;
                    self.bytes.extend(self.processor.bytes(word as u32));
                }
                Item::Numbers(ty, values) => {
                    for value in values {
                        self.number(*ty, *value as u32);
                    }
                }
                Item::Bytes(bytes) => self.bytes.extend(bytes),
                Item::Space(_) | Item::Align(_) => {
                    let zeros = size(item, self.at()) as usize;
                    self.bytes.resize(self.bytes.len() + zeros, 0);
                }
            }
        }
        let zeros = size(&Item::Align(4), self.at()) as usize;
        self.bytes.resize(self.bytes.len() + zeros, 0);
        Ok(())
    }

    fn number(&mut self, ty: Ty, value: u32) {
        match ty.bytes() {
            1 => self.bytes.push(value as u8),
            2 => self.bytes.extend(self.processor.half(value as u16)),
            _ => self.bytes.extend(self.processor.bytes(value)),
        }
    }

    fn resolve(&self, value: &Value) -> Result<i32, Error> {
        let (name, add, part) = match value {
            Value::Number(number) => return Ok(*number),
            Value::Symbol(name, add, part) => (name, *add, *part),
        };
        let address = self.address(name)?.wrapping_add_signed(add);
        Ok(match part {
            Part::Whole => address as i32,
            Part::High => (address.wrapping_add(0x8000) >> 16) as i32,
            Part::Low => i32::from(address as i16),
            Part::Near => address.wrapping_sub(self.address("__gp")?) as i32,
        })
    }

    fn encode(&self, inst: &Inst) -> Result<u32, Error> {
        let mut word = inst.bits();
        if let Some(value) = inst.value() {
            let number = self.resolve(value)?;
            // Whether the 16 bits have a sign is up to the instruction.
            if !(-0x8000..0x1_0000).contains(&number) {
                return Err(Error::Link(format!("{number} is too large in `{inst}`")));
            }
            word |= number as u32 & 0xFFFF;
        }
        if let Some(label) = inst.label() {
            let to = self.address(label)?;
            word |= match inst {
                Inst::Branch(..) => self.distance(to, inst)?,
                _ => to >> 2 & 0x03FF_FFFF,
            };
        }
        Ok(word)
    }

    /// How far a branch goes, counted in instructions from the one behind it.
    fn distance(&self, to: u32, inst: &Inst) -> Result<u32, Error> {
        let words = (i64::from(to) - i64::from(self.at()) - 4) >> 2;
        let near = i16::try_from(words);
        near.map(|words| u32::from(words as u16))
            .map_err(|_| Error::Link(format!("`{inst}` goes too far")))
    }
}

/// How far from [`Reg::GP`] generated variables may be to be used through it. An offset
/// has 15 bits and a sign; the rest is for what a runtime puts between.
pub(crate) const REACH: u32 = 0x7000;

/// Loads the address of a label into `to`.
pub(crate) fn load_address(to: Reg, name: &str, add: i32) -> [Inst; 2] {
    let part = |part| Value::Symbol(name.into(), add, part);
    [
        Inst::Lui(to, part(Part::High)),
        Inst::Immediate(Immediate::Addiu, to, to, part(Part::Low)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    fn words(source: &str) -> Vec<u32> {
        let items = parse(source).expect("the source is right");
        let linked = link(items, 0x8001_0000, Processor::R3000);
        let bytes = linked.expect("it links").bytes;
        let words = bytes.as_chunks::<4>().0.iter();
        words.map(|word| u32::from_le_bytes(*word)).collect()
    }

    /// The start code that ran in two emulators (docs/ps1-hardware.md) and others that
    /// GNU's assembler made.
    #[test]
    fn instructions_have_the_right_bits() {
        let source = "
            lui t0, $1F80
            addiu t1, zero, $0B88
            sw t1, $1060(t0)
            lui t2, $8003
            jr t2
            sllv t0, t1, t2
            sra t0, t1, 31
            mult a0, a1
            mfhi v0
            mflo v1
            lhu s8, -2(gp)
            nor t0, t1, zero
            mtc0 t0, 12
            nop
            nop
            mfc0 k0, 14
            mthi t0
            mtlo t1
            rfe
            mtc2 t1, 6
            ctc2 t2, 31
            nop
            nop
            mfc2 t3, 24
            cfc2 t4, 5
            lwc2 14, -4(a0)
            nop
            nop
            swc2 22, 20(a1)
            rtps";
        let expected = [
            0x3C08_1F80,
            0x2409_0B88,
            0xAD09_1060,
            0x3C0A_8003,
            0x0140_0008,
            0,
            0x0149_4004,
            0x0009_47C3,
            0x0085_0018,
            0x0000_1010,
            0x0000_1812,
            0x979E_FFFE,
            0x0120_4027,
            0x4088_6000,
            0,
            0,
            0x401A_7000,
            0x0100_0011,
            0x0120_0013,
            0x4200_0010,
            0x4889_3000,
            0x48CA_F800,
            0,
            0,
            0x480B_C000,
            0x484C_2800,
            0xC88E_FFFC,
            0,
            0,
            0xE8B6_0014,
            0x4A18_0001,
        ];
        assert_eq!(words(source), expected);
    }

    #[test]
    fn branches_count_from_the_slot_and_jumps_keep_their_region() {
        let source = "
            here: bltz t0, here
            bgez t0, there
            j here
            there: jal there";
        let expected = [
            0x0500_FFFF,
            0,
            0x0501_0003,
            0,
            0x0800_4000,
            0,
            0x0C00_4006,
            0,
        ];
        assert_eq!(words(source), expected);
    }

    #[test]
    fn an_address_is_made_of_two_halves() {
        // The lower half of $8001FFF8 is negative, so the upper one is one more.
        let source = "la t0, far\n ds $FFF0\nfar: dw far";
        let words = words(source);
        assert_eq!(words[..2], [0x3C08_8002, 0x2508_FFF8]);
        assert_eq!(words.last(), Some(&0x8001_FFF8));
    }

    #[test]
    fn mistakes_are_reported() {
        let linked = |source: &str| link(parse(source).expect("it parses"), 0, Processor::R3000);
        let of = |source: &str| match linked(source) {
            Err(Error::Link(what)) => what,
            other => panic!("{other:?}"),
        };
        assert_eq!(of("j away"), "`away` is not defined");
        assert_eq!(of("x: nop\nx: nop"), "`x` is defined twice");
        assert!(of("x: ds $40000\n beq t0, t1, x").contains("too far"));
        assert!(of("addiu t0, t0, $10000").contains("too large"));
    }
}
