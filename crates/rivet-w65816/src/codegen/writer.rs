//! Writes assembly text and remembers what A and X already hold.

use std::fmt::Write as _;

/// A 16-bit source or destination of an instruction.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Operand {
    Imm(u16),
    /// A word in the direct page or in bank `$7E`.
    Mem(u16),
    /// A word in bank `$7F`.
    Far(u16),
    /// `base,x` in bank `$7F`, with X as below.
    FarIndexed {
        base: u16,
        index: u16,
    },
    /// `base,x` in bank `$7E`, where X must hold twice the word at `index`.
    Indexed {
        base: u16,
        index: u16,
    },
    /// An element of a ROM table, with X as above.
    Rom {
        label: String,
        index: u16,
    },
    /// A fixed place in a ROM table.
    RomAt {
        label: String,
        offset: u32,
    },
}

impl Operand {
    /// The word whose double X has to hold, if any.
    pub fn index(&self) -> Option<u16> {
        match self {
            Operand::Indexed { index, .. }
            | Operand::FarIndexed { index, .. }
            | Operand::Rom { index, .. } => Some(*index),
            _ => None,
        }
    }

    /// The size suffix and operand text.
    fn text(&self) -> (&'static str, String) {
        match self {
            Operand::Imm(value) => ("", format!("#${value:04X}")),
            Operand::Mem(at) if *at < 0x100 => (".b", format!("${at:02X}")),
            Operand::Mem(at) => (".w", format!("${at:04X}")),
            Operand::Indexed { base, .. } => (".w", format!("${base:04X},x")),
            Operand::Far(at) => (".l", format!("$7F{at:04X}")),
            Operand::FarIndexed { base, .. } => (".l", format!("$7F{base:04X},x")),
            Operand::Rom { label, .. } => (".l", format!("{label},x")),
            Operand::RomAt { label, offset } => (".l", format!("{label}+{offset}")),
        }
    }
}

/// Instructions that leave A, and the N and Z flags, describing A.
const SETS_FLAGS_FROM_A: [&str; 12] = [
    "lda", "and", "ora", "eor", "adc", "sbc", "asl", "lsr", "inc", "dec", "tya", "txa",
];

/// The text of one function.
#[derive(Default)]
pub(crate) struct Writer {
    pub text: String,
    /// A equals the word at this address.
    a: Option<u16>,
    /// X equals twice the word at this address.
    x: Option<u16>,
    /// The flags describe A.
    pub flags_from_a: bool,
    labels: u32,
}

impl Writer {
    /// A new local label name.
    pub fn label(&mut self) -> String {
        self.labels += 1;
        format!("@L{}", self.labels)
    }

    /// Places a label; control may arrive from elsewhere, so nothing is known.
    pub fn place(&mut self, label: &str) {
        let _ = writeln!(self.text, "{label}:");
        self.forget();
    }

    /// Forgets the contents of A and X.
    pub fn forget(&mut self) {
        self.a = None;
        self.x = None;
        self.flags_from_a = false;
    }

    /// Forgets what A is a copy of, so that the next load really happens.
    pub fn forget_a(&mut self) {
        self.a = None;
    }

    pub fn comment(&mut self, text: &str) {
        let _ = writeln!(self.text, "; {text}");
    }

    fn line(&mut self, text: &str) {
        let _ = writeln!(self.text, "    {text}");
    }

    /// An instruction without a memory operand, or on the accumulator.
    pub fn op(&mut self, mnemonic: &str) {
        self.line(mnemonic);
        self.flags_from_a = SETS_FLAGS_FROM_A.contains(&mnemonic);
        match mnemonic {
            "asl" | "lsr" | "rol" | "ror" | "inc" | "dec" | "txa" | "tya" | "pla" | "xba" => {
                self.a = None;
            }
            "tax" | "tyx" | "inx" | "dex" | "plx" => self.x = None,
            "nop" | "clc" | "sec" | "tay" => {}
            _ => self.forget(),
        }
    }

    /// A jump or branch; the fall-through keeps what is known.
    pub fn jump(&mut self, mnemonic: &str, target: &str) {
        self.line(&format!("{mnemonic} {target}"));
    }

    /// A subroutine call, after which nothing is known.
    pub fn call(&mut self, target: &str) {
        self.line(&format!("jsl {target}"));
        self.forget();
    }

    /// An instruction with an operand. `X` must already be loaded.
    pub fn with(&mut self, mnemonic: &str, operand: &Operand) {
        if mnemonic == "lda"
            && let Operand::Mem(at) = operand
            && self.a == Some(*at)
        {
            return;
        }
        // There is no long STZ.
        if mnemonic == "stz" && matches!(operand, Operand::Far(_) | Operand::FarIndexed { .. }) {
            self.with("lda", &Operand::Imm(0));
            self.with("sta", operand);
            return;
        }
        let (suffix, text) = operand.text();
        self.line(&format!("{mnemonic}{suffix} {text}"));
        self.flags_from_a = SETS_FLAGS_FROM_A.contains(&mnemonic)
            && !matches!(mnemonic, "asl" | "lsr" | "inc" | "dec");
        let written = match operand {
            Operand::Mem(at) => Some(*at),
            _ => None,
        };
        match mnemonic {
            "lda" => self.a = written,
            "adc" | "sbc" | "and" | "ora" | "eor" => self.a = None,
            "cmp" | "cpx" | "bit" => {}
            "ldx" => self.x = None,
            "sta" | "stz" | "stx" | "inc" | "dec" | "asl" | "lsr" | "rol" | "ror" => {
                if written.is_some() {
                    if self.x == written {
                        self.x = None;
                    }
                    if mnemonic == "sta" {
                        self.a = written;
                    } else if self.a == written {
                        self.a = None;
                    }
                }
            }
            _ => self.forget(),
        }
    }

    /// Makes X twice the word at `index`; changes A.
    pub fn load_x(&mut self, index: u16) {
        if self.x == Some(index) {
            return;
        }
        self.with("lda", &Operand::Mem(index));
        self.op("asl");
        self.op("tax");
        self.x = Some(index);
    }

    /// Makes X twice the word at `index` while keeping A.
    pub fn load_x_keeping_a(&mut self, index: u16) {
        if self.x == Some(index) {
            return;
        }
        let a = self.a;
        self.op("tay");
        self.load_x(index);
        self.op("tya");
        self.a = a;
    }
}
