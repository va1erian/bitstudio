//! The instructions: what they read and write, how they look and their bits.
//!
//! Encodings are those of psx-spx, `cpuspecifications.md`, "CPU Opcode Encoding", and of the
//! VR4300 user's manual, chapter 16, for what only that processor has.

use std::fmt;

use crate::Reg;

/// Which part of an address a [`Value`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// All of it.
    Whole,
    /// What `lui` loads so that adding [`Part::Low`], which has a sign, gives all.
    High,
    /// The low half.
    Low,
    /// The distance from [`Reg::GP`].
    Near,
}

/// A number, or a place that is only known when everything is linked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// A number.
    Number(i32),
    /// A label and what to add to it.
    Symbol(String, i32, Part),
}

impl From<i32> for Value {
    fn from(number: i32) -> Value {
        Value::Number(number)
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (name, add, part) = match self {
            Value::Number(number) => return write!(f, "{number}"),
            Value::Symbol(name, add, part) => (name, *add, *part),
        };
        let place = match add {
            0 => name.clone(),
            _ => format!("{name}{add:+}"),
        };
        match part {
            Part::Whole => f.write_str(&place),
            Part::High => write!(f, "%hi({place})"),
            Part::Low => write!(f, "%lo({place})"),
            Part::Near => write!(f, "%gp({place})"),
        }
    }
}

/// Makes an enum of operations with their names and codes.
macro_rules! operations {
    ($(#[$doc:meta])* $name:ident { $($(#[$each:meta])* $op:ident = $text:literal, $code:literal;)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($(#[$each])* $op,)* }

        impl $name {
            /// The mnemonic.
            pub const fn text(self) -> &'static str {
                match self { $($name::$op => $text,)* }
            }

            /// The bits that select it.
            pub(crate) const fn code(self) -> u32 {
                match self { $($name::$op => $code,)* }
            }

            /// The operation with this mnemonic.
            pub fn named(text: &str) -> Option<Self> {
                match text { $($text => Some($name::$op),)* _ => None }
            }
        }
    };
}

mod gte;

pub use gte::{DataMemory, Geometry, Transfer};

operations!(
    /// `d = s op t`; the variable shifts are `d = t op s`.
    ThreeReg {
        /// Addition.
        Addu = "addu", 0x21;
        /// Subtraction.
        Subu = "subu", 0x23;
        /// Bitwise and.
        And = "and", 0x24;
        /// Bitwise or.
        Or = "or", 0x25;
        /// Bitwise exclusive or.
        Xor = "xor", 0x26;
        /// The complement of the bitwise or.
        Nor = "nor", 0x27;
        /// 1 if less, with signs, else 0.
        Slt = "slt", 0x2A;
        /// 1 if less, without signs, else 0.
        Sltu = "sltu", 0x2B;
        /// Shift left by a register.
        Sllv = "sllv", 0x04;
        /// Shift right by a register, filling with zeros.
        Srlv = "srlv", 0x06;
        /// Shift right by a register, filling with the sign.
        Srav = "srav", 0x07;
    }
);

operations!(
    /// `d = t op count`.
    Shift {
        /// Left.
        Sll = "sll", 0x00;
        /// Right, filling with zeros.
        Srl = "srl", 0x02;
        /// Right, filling with the sign.
        Sra = "sra", 0x03;
    }
);

operations!(
    /// `t = s op 16 bits`, which have a sign for the first three.
    Immediate {
        /// Addition.
        Addiu = "addiu", 0x09;
        /// 1 if less, with signs, else 0.
        Slti = "slti", 0x0A;
        /// 1 if less, without signs, else 0.
        Sltiu = "sltiu", 0x0B;
        /// Bitwise and.
        Andi = "andi", 0x0C;
        /// Bitwise or.
        Ori = "ori", 0x0D;
        /// Bitwise exclusive or.
        Xori = "xori", 0x0E;
    }
);

operations!(
    /// Between a register and memory.
    Memory {
        /// Loads a byte without a sign.
        Lbu = "lbu", 0x24;
        /// Loads 16 bits with a sign.
        Lh = "lh", 0x21;
        /// Loads 16 bits without a sign.
        Lhu = "lhu", 0x25;
        /// Loads 32 bits.
        Lw = "lw", 0x23;
        /// Loads 64 bits, on MIPS III.
        Ld = "ld", 0x37;
        /// Stores a byte.
        Sb = "sb", 0x28;
        /// Stores 16 bits.
        Sh = "sh", 0x29;
        /// Stores 32 bits.
        Sw = "sw", 0x2B;
        /// Stores 64 bits, on MIPS III.
        Sd = "sd", 0x3F;
    }
);

impl Memory {
    /// Whether it brings something into a register.
    pub const fn loads(self) -> bool {
        !matches!(self, Memory::Sb | Memory::Sh | Memory::Sw | Memory::Sd)
    }
}

operations!(
    /// Work whose result goes to `hi` and `lo`.
    MulDiv {
        /// 64 bits of a product, with signs.
        Mult = "mult", 0x18;
        /// The same without signs.
        Multu = "multu", 0x19;
        /// Quotient in `lo` and remainder in `hi`, with signs.
        Div = "div", 0x1A;
        /// The same without signs.
        Divu = "divu", 0x1B;
    }
);

operations!(
    /// Whether to jump. All but the first two compare with zero.
    Branch {
        /// If two registers are equal.
        Eq = "beq", 0x04;
        /// If they are not.
        Ne = "bne", 0x05;
        /// If `s <= 0`.
        Lez = "blez", 0x06;
        /// If `s > 0`.
        Gtz = "bgtz", 0x07;
        /// If `s < 0`.
        Ltz = "bltz", 0x01;
        /// If `s >= 0`.
        Gez = "bgez", 0x101;
    }
);

/// An instruction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inst {
    /// `d, s, t`.
    ThreeReg(ThreeReg, Reg, Reg, Reg),
    /// `d, t, count`.
    Shift(Shift, Reg, Reg, u8),
    /// `t, s, number`.
    Immediate(Immediate, Reg, Reg, Value),
    /// `t` gets the number as its upper half, and zeros.
    Lui(Reg, Value),
    /// `t, offset(base)`.
    Memory(Memory, Reg, Value, Reg),
    /// `s, t`.
    MulDiv(MulDiv, Reg, Reg),
    /// Fetches the remainder, or the upper half of a product.
    Mfhi(Reg),
    /// Fetches the quotient, or the lower half of a product.
    Mflo(Reg),
    /// Puts back what [`Inst::Mfhi`] fetches.
    Mthi(Reg),
    /// Puts back what [`Inst::Mflo`] fetches.
    Mtlo(Reg),
    /// Ends an interrupt on MIPS I: the state of the processor is what it was before.
    Rfe,
    /// Ends an interrupt on MIPS III, and goes on where it came. It has no slot behind it.
    Eret,
    /// Tells a cache of MIPS III what to do with the line of `offset(base)`.
    Cache(u8, Value, Reg),
    /// `s, t` and a label up to 128 KiB away.
    Branch(Branch, Reg, Reg, String),
    /// Goes to a label.
    Jump(String),
    /// Calls a label.
    Call(String),
    /// Goes where a register says.
    JumpReg(Reg),
    /// Work for the second processor.
    Geometry(Geometry),
    /// A register and the number of one of another processor.
    Transfer(Transfer, Reg, u8),
    /// The number of a register of the second processor, `offset(base)`.
    DataMemory(DataMemory, u8, Value, Reg),
}

impl Inst {
    /// Nothing, for one cycle.
    pub const NOP: Inst = Inst::Shift(Shift::Sll, Reg::ZERO, Reg::ZERO, 0);

    /// Copies a register.
    pub const fn copy(to: Reg, from: Reg) -> Inst {
        Inst::ThreeReg(ThreeReg::Addu, to, from, Reg::ZERO)
    }

    /// Loads a number.
    pub fn load(to: Reg, number: i32) -> Vec<Inst> {
        let short = |op, number| Inst::Immediate(op, to, Reg::ZERO, Value::Number(number));
        let (high, low) = ((number as u32 >> 16) as i32, number & 0xFFFF);
        match number {
            -0x8000..0x8000 => vec![short(Immediate::Addiu, number)],
            0x8000..0x1_0000 => vec![short(Immediate::Ori, number)],
            _ if low == 0 => vec![Inst::Lui(to, high.into())],
            _ => vec![
                Inst::Lui(to, high.into()),
                Inst::Immediate(Immediate::Ori, to, to, low.into()),
            ],
        }
    }

    /// The register that has a new value afterwards.
    pub const fn writes(&self) -> Option<Reg> {
        match self {
            Inst::ThreeReg(_, to, ..)
            | Inst::Shift(_, to, ..)
            | Inst::Immediate(_, to, ..)
            | Inst::Lui(to, _)
            | Inst::Mfhi(to)
            | Inst::Mflo(to) => Some(*to),
            Inst::Memory(op, to, ..) if op.loads() => Some(*to),
            Inst::Transfer(op, to, _) if op.fetches() => Some(*to),
            Inst::Call(_) => Some(Reg::RA),
            _ => None,
        }
    }

    /// Whether it needs the value of `reg`.
    pub fn reads(&self, reg: Reg) -> bool {
        let sources = match self {
            Inst::ThreeReg(_, _, a, b) | Inst::MulDiv(_, a, b) | Inst::Branch(_, a, b, _) => {
                [*a, *b]
            }
            Inst::Memory(op, value, _, base) if !op.loads() => [*value, *base],
            Inst::Shift(_, _, a, _)
            | Inst::Immediate(_, _, a, _)
            | Inst::Memory(_, _, _, a)
            | Inst::Mthi(a)
            | Inst::Mtlo(a)
            | Inst::JumpReg(a) => [*a, Reg::ZERO],
            Inst::Transfer(op, value, _) if !op.fetches() => [*value, Reg::ZERO],
            Inst::DataMemory(_, _, _, base) | Inst::Cache(_, _, base) => [*base, Reg::ZERO],
            Inst::Lui(..)
            | Inst::Mfhi(_)
            | Inst::Mflo(_)
            | Inst::Rfe
            | Inst::Eret
            | Inst::Jump(_)
            | Inst::Call(_)
            | Inst::Geometry(_)
            | Inst::Transfer(..) => [Reg::ZERO; 2],
        };
        reg != Reg::ZERO && sources.contains(&reg)
    }

    /// Whether the instruction behind it runs before what it leads to.
    pub const fn jumps(&self) -> bool {
        matches!(
            self,
            Inst::Branch(..) | Inst::Jump(_) | Inst::Call(_) | Inst::JumpReg(_)
        )
    }

    /// Whether it gives something to the second processor, or switches it on.
    pub const fn supplies(&self) -> bool {
        match self {
            Inst::Transfer(op, ..) => !op.fetches(),
            Inst::DataMemory(op, ..) => matches!(op, DataMemory::Lwc2),
            _ => false,
        }
    }

    /// Whether it wants something that the second processor has.
    pub const fn consults(&self) -> bool {
        match self {
            Inst::Geometry(_) => true,
            Inst::Transfer(op, ..) => op.fetches(),
            Inst::DataMemory(op, ..) => matches!(op, DataMemory::Swc2),
            _ => false,
        }
    }

    /// Whether what it brings into a register is not there yet for the next instruction.
    pub const fn is_late(&self) -> bool {
        match self {
            Inst::Memory(op, ..) => op.loads(),
            Inst::Transfer(op, ..) => op.fetches(),
            _ => false,
        }
    }

    /// The number or place in it.
    pub(crate) const fn value(&self) -> Option<&Value> {
        match self {
            Inst::Immediate(_, _, _, value)
            | Inst::Lui(_, value)
            | Inst::Memory(_, _, value, _)
            | Inst::DataMemory(_, _, value, _)
            | Inst::Cache(_, value, _) => Some(value),
            _ => None,
        }
    }

    /// The label it goes to.
    pub(crate) const fn label(&self) -> Option<&String> {
        match self {
            Inst::Branch(_, _, _, label) | Inst::Jump(label) | Inst::Call(label) => Some(label),
            _ => None,
        }
    }

    /// Its bits, without those of [`Inst::value`] and [`Inst::label`].
    pub(crate) const fn bits(&self) -> u32 {
        const fn registers(s: Reg, t: Reg, d: Reg) -> u32 {
            s.number() << 21 | t.number() << 16 | d.number() << 11
        }
        match self {
            Inst::ThreeReg(op, d, a, b) => match op {
                ThreeReg::Sllv | ThreeReg::Srlv | ThreeReg::Srav => {
                    registers(*b, *a, *d) | op.code()
                }
                _ => registers(*a, *b, *d) | op.code(),
            },
            Inst::Shift(op, d, t, count) => {
                registers(Reg::ZERO, *t, *d) | (*count as u32) << 6 | op.code()
            }
            Inst::Immediate(op, t, s, _) => op.code() << 26 | registers(*s, *t, Reg::ZERO),
            Inst::Lui(t, _) => 0x0F << 26 | registers(Reg::ZERO, *t, Reg::ZERO),
            Inst::Memory(op, t, _, base) => op.code() << 26 | registers(*base, *t, Reg::ZERO),
            Inst::MulDiv(op, s, t) => registers(*s, *t, Reg::ZERO) | op.code(),
            Inst::Mfhi(d) => registers(Reg::ZERO, Reg::ZERO, *d) | 0x10,
            Inst::Mflo(d) => registers(Reg::ZERO, Reg::ZERO, *d) | 0x12,
            Inst::Mthi(s) => registers(*s, Reg::ZERO, Reg::ZERO) | 0x11,
            Inst::Mtlo(s) => registers(*s, Reg::ZERO, Reg::ZERO) | 0x13,
            Inst::Rfe => 0x4200_0010,
            Inst::Eret => 0x4200_0018,
            Inst::Cache(op, _, base) => 0x2F << 26 | base.number() << 21 | (*op as u32) << 16,
            // `bltz` and `bgez` share a code and differ in the place of `t`.
            Inst::Branch(op, s, t, _) => {
                let code = op.code();
                (code & 0x3F) << 26 | registers(*s, *t, Reg::ZERO) | (code >> 8) << 16
            }
            Inst::Jump(_) => 0x02 << 26,
            Inst::Call(_) => 0x03 << 26,
            Inst::JumpReg(s) => registers(*s, Reg::ZERO, Reg::ZERO) | 0x08,
            Inst::Geometry(op) => op.code(),
            Inst::Transfer(op, t, d) => op.code() | t.number() << 16 | (*d as u32) << 11,
            Inst::DataMemory(op, t, _, base) => {
                op.code() << 26 | base.number() << 21 | (*t as u32) << 16
            }
        }
    }
}

impl fmt::Display for Inst {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if *self == Inst::NOP {
            return f.write_str("nop");
        }
        match self {
            Inst::ThreeReg(op, d, a, b) => write!(f, "{} {d}, {a}, {b}", op.text()),
            Inst::Shift(op, d, t, count) => write!(f, "{} {d}, {t}, {count}", op.text()),
            Inst::Immediate(op, t, s, value) => write!(f, "{} {t}, {s}, {value}", op.text()),
            Inst::Lui(t, value) => write!(f, "lui {t}, {value}"),
            Inst::Memory(op, t, value, base) => write!(f, "{} {t}, {value}({base})", op.text()),
            Inst::MulDiv(op, s, t) => write!(f, "{} {s}, {t}", op.text()),
            Inst::Mfhi(d) => write!(f, "mfhi {d}"),
            Inst::Mflo(d) => write!(f, "mflo {d}"),
            Inst::Mthi(s) => write!(f, "mthi {s}"),
            Inst::Mtlo(s) => write!(f, "mtlo {s}"),
            Inst::Rfe => f.write_str("rfe"),
            Inst::Eret => f.write_str("eret"),
            Inst::Cache(op, value, base) => write!(f, "cache {op}, {value}({base})"),
            Inst::Branch(op @ (Branch::Eq | Branch::Ne), s, t, label) => {
                write!(f, "{} {s}, {t}, {label}", op.text())
            }
            Inst::Branch(op, s, _, label) => write!(f, "{} {s}, {label}", op.text()),
            Inst::Jump(label) => write!(f, "j {label}"),
            Inst::Call(label) => write!(f, "jal {label}"),
            Inst::JumpReg(s) => write!(f, "jr {s}"),
            Inst::Geometry(op) => f.write_str(op.text()),
            Inst::Transfer(op, t, d) => write!(f, "{} {t}, {d}", op.text()),
            Inst::DataMemory(op, t, value, base) => write!(f, "{} {t}, {value}({base})", op.text()),
        }
    }
}
