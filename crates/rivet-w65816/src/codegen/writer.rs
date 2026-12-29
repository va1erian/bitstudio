//! Writes assembly text and remembers what A and X already hold.

use std::collections::HashMap;
use std::fmt::Write as _;

use super::temps::Temps;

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
            Operand::Far(at) => (".l", format!("FAR+${at:04X}")),
            Operand::FarIndexed { base, .. } => (".l", format!("FAR+${base:04X},x")),
            Operand::Rom { label, .. } => (".l", format!("{label},x")),
            Operand::RomAt { label, offset } => (".l", format!("{label}+{offset}")),
        }
    }
}

/// Instructions after which N and Z describe A, by the handlers of jgenesis'
/// `wdc65816-emu` (`instructions/load.rs` and `alu.rs`).
const SETS_FLAGS_FROM_A: [&str; 14] = [
    "lda", "and", "ora", "eor", "adc", "sbc", "asl", "lsr", "inc", "dec", "tya", "txa", "tax",
    "tay",
];

/// Instructions that leave N and Z alone, by the same handlers.
const KEEPS_FLAGS: [&str; 6] = ["sta", "stz", "stx", "nop", "clc", "sec"];

/// What the registers are known to hold at a point of the program.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Known {
    /// A equals the word at this address.
    a: Option<u16>,
    /// X equals twice the word at this address.
    x: Option<u16>,
    /// The N and Z flags describe A.
    flags: bool,
}

impl Known {
    /// What holds whichever of two ways led here.
    fn meet(self, other: Known) -> Known {
        Known {
            a: self.a.filter(|_| self.a == other.a),
            x: self.x.filter(|_| self.x == other.x),
            flags: self.flags && other.flags,
        }
    }
}

/// The text around a piece that is being written, and what holds at its end.
pub(crate) struct Detached {
    text: String,
    known: Option<Known>,
}

/// The text of one function.
#[derive(Default)]
pub(crate) struct Writer {
    pub text: String,
    /// What holds here, or `None` behind a jump that is always taken.
    known: Option<Known>,
    /// What holds at the jumps to each label that is not placed yet.
    arriving: HashMap<String, Known>,
    temps: Temps,
    labels: u32,
}

impl Writer {
    /// A new local label name.
    pub fn label(&mut self) -> String {
        self.labels += 1;
        format!("@L{}", self.labels)
    }

    /// Places a label that every jump to it comes before.
    pub fn place(&mut self, label: &str) {
        let _ = writeln!(self.text, "{label}:");
        let jumped = self.arriving.remove(label);
        self.known = match (self.known, jumped) {
            (Some(here), Some(there)) => Some(here.meet(there)),
            (here, there) => Some(here.or(there).unwrap_or_default()),
        };
    }

    /// Places a label that jumps further down go back to.
    pub fn place_top(&mut self, label: &str) {
        let _ = writeln!(self.text, "{label}:");
        self.forget();
    }

    /// Notes that control goes from here to `label`, by a jump or because the
    /// text written now will be moved.
    pub fn arrive(&mut self, label: &str) {
        let here = self.known.unwrap_or_default();
        self.arriving
            .entry(label.to_owned())
            .and_modify(|known| *known = known.meet(here))
            .or_insert(here);
    }

    /// Notes that control does not get here.
    pub fn unreachable(&mut self) {
        self.known = None;
    }

    /// Starts a piece of text that will be put elsewhere, and returns what
    /// [`Writer::attach`] needs to go on here.
    pub fn detach(&mut self) -> Detached {
        Detached {
            text: std::mem::take(&mut self.text),
            known: self.known.replace(Known::default()),
        }
    }

    /// Goes on where `around` was left, and returns the text written since.
    pub fn attach(&mut self, around: Detached) -> String {
        self.known = around.known;
        std::mem::replace(&mut self.text, around.text)
    }

    /// Forgets the contents of A and X.
    pub fn forget(&mut self) {
        self.known = Some(Known::default());
    }

    /// Forgets what A is a copy of, so that the next load really happens.
    pub fn forget_a(&mut self) {
        self.now().a = None;
    }

    /// Whether the N and Z flags describe A.
    pub fn flags_from_a(&mut self) -> bool {
        self.now().flags
    }

    /// Whether A is known to equal `operand`.
    pub fn holds(&mut self, operand: &Operand) -> bool {
        matches!(operand, Operand::Mem(at) if self.now().a == Some(*at))
    }

    fn now(&mut self) -> &mut Known {
        self.known.get_or_insert_default()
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
        if mnemonic == "rtl" {
            return self.unreachable();
        }
        let now = self.now();
        now.flags =
            SETS_FLAGS_FROM_A.contains(&mnemonic) || now.flags && KEEPS_FLAGS.contains(&mnemonic);
        match mnemonic {
            "asl" | "lsr" | "rol" | "ror" | "inc" | "dec" | "txa" | "tya" | "pla" | "xba" => {
                now.a = None;
            }
            "tax" | "tyx" | "inx" | "dex" | "plx" => now.x = None,
            "nop" | "clc" | "sec" | "tay" => {}
            _ => self.forget(),
        }
    }

    /// A jump or branch; the fall-through keeps what is known.
    pub fn jump(&mut self, mnemonic: &str, target: &str) {
        self.line(&format!("{mnemonic} {target}"));
        self.arrive(target);
        if matches!(mnemonic, "bra" | "jra") {
            self.unreachable();
        }
    }

    /// A subroutine call, after which nothing is known.
    pub fn call(&mut self, target: &str) {
        self.line(&format!("jsl {target}"));
        self.forget();
    }

    /// An instruction with an operand. `X` must already be loaded.
    pub fn with(&mut self, mnemonic: &str, operand: &Operand) {
        if mnemonic == "lda" && self.holds(operand) {
            return;
        }
        // There is no long STZ.
        if mnemonic == "stz" && matches!(operand, Operand::Far(_) | Operand::FarIndexed { .. }) {
            self.with("lda", &Operand::Imm(0));
            self.with("sta", operand);
            return;
        }
        let (suffix, text) = operand.text();
        let start = self.text.len();
        self.line(&format!("{mnemonic}{suffix} {text}"));
        if let Operand::Mem(at) = operand {
            match mnemonic {
                "sta" | "stz" | "stx" => self.temps.stored(*at, start..self.text.len()),
                _ => self.temps.read(*at),
            }
        }
        self.learn(mnemonic, operand);
    }

    /// Updates what is known after an instruction with an operand.
    fn learn(&mut self, mnemonic: &str, operand: &Operand) {
        let place = match operand {
            Operand::Mem(at) => Some(*at),
            _ => None,
        };
        let now = self.now();
        match mnemonic {
            "lda" => now.a = place,
            "adc" | "sbc" | "and" | "ora" | "eor" => now.a = None,
            "cmp" | "cpx" | "bit" => {}
            "ldx" => now.x = None,
            "sta" | "stz" | "stx" | "inc" | "dec" | "asl" | "lsr" | "rol" | "ror" => {
                // Words may overlap: the middle of an `I32` is used as one.
                let changed = |at: &u16| place.is_some_and(|p| p.abs_diff(*at) < 2);
                now.x = now.x.filter(|at| !changed(at));
                now.a = now.a.filter(|at| !changed(at));
                if mnemonic == "sta" && place.is_some() {
                    now.a = place;
                }
            }
            _ => return self.forget(),
        }
        now.flags = SETS_FLAGS_FROM_A.contains(&mnemonic)
            && !matches!(mnemonic, "asl" | "lsr" | "inc" | "dec")
            || now.flags && KEEPS_FLAGS.contains(&mnemonic);
    }

    /// Ends the use of the temporaries from address `first` up, and takes out
    /// the stores into those that were never read.
    pub fn release(&mut self, first: u16) {
        self.temps.release(first, &mut self.text);
    }

    /// Makes X twice the word at `index`; changes A.
    pub fn load_x(&mut self, index: u16) {
        if self.now().x == Some(index) {
            return;
        }
        self.with("lda", &Operand::Mem(index));
        self.op("asl");
        self.op("tax");
        self.now().x = Some(index);
    }

    /// Makes X twice the word at `index` while keeping A.
    pub fn load_x_keeping_a(&mut self, index: u16) {
        if self.now().x == Some(index) {
            return;
        }
        let a = self.now().a;
        self.op("tay");
        self.load_x(index);
        self.op("tya");
        self.now().a = a;
    }
}
