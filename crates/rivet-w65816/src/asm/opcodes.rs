//! The 65816 opcode matrix (WDC W65C816S data sheet, "Opcode Matrix").

/// An addressing mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// No operand, or the accumulator.
    Imp,
    /// Immediate whose width follows the M flag.
    ImmM,
    /// Immediate whose width follows the X flag.
    ImmX,
    /// Immediate that is always one byte.
    Imm8,
    /// Immediate that is always two bytes (`pea`).
    Imm16,
    Dp,
    DpX,
    DpY,
    /// `(dp)`
    DpInd,
    /// `(dp,x)`
    DpIndX,
    /// `(dp),y`
    DpIndY,
    /// `[dp]`
    DpLong,
    /// `[dp],y`
    DpLongY,
    /// `n,s`
    Sr,
    /// `(n,s),y`
    SrIndY,
    Abs,
    AbsX,
    AbsY,
    Long,
    LongX,
    /// `(addr)`
    AbsInd,
    /// `(addr,x)`
    AbsIndX,
    /// `[addr]`
    AbsLongInd,
    Rel8,
    Rel16,
    /// `mvn src,dst`
    Move,
}

use Mode::*;

/// The modes of `ora`, `and`, `eor`, `adc`, `sta`, `lda`, `cmp` and `sbc`, with
/// their offsets from each instruction's base opcode.
#[rustfmt::skip]
const ALU: [(Mode, u8); 15] = [
    (DpIndX, 0x01), (Sr, 0x03), (Dp, 0x05), (DpLong, 0x07), (ImmM, 0x09),
    (Abs, 0x0D), (Long, 0x0F), (DpIndY, 0x11), (DpInd, 0x12), (SrIndY, 0x13),
    (DpX, 0x15), (DpLongY, 0x17), (AbsY, 0x19), (AbsX, 0x1D), (LongX, 0x1F),
];

const ALU_BASES: [(&str, u8); 8] = [
    ("ora", 0x00),
    ("and", 0x20),
    ("eor", 0x40),
    ("adc", 0x60),
    ("sta", 0x80),
    ("lda", 0xA0),
    ("cmp", 0xC0),
    ("sbc", 0xE0),
];

/// Every other instruction.
#[rustfmt::skip]
const OTHERS: &[(&str, Mode, u8)] = &[
    ("asl", Dp, 0x06), ("asl", Imp, 0x0A), ("asl", Abs, 0x0E), ("asl", DpX, 0x16), ("asl", AbsX, 0x1E),
    ("rol", Dp, 0x26), ("rol", Imp, 0x2A), ("rol", Abs, 0x2E), ("rol", DpX, 0x36), ("rol", AbsX, 0x3E),
    ("lsr", Dp, 0x46), ("lsr", Imp, 0x4A), ("lsr", Abs, 0x4E), ("lsr", DpX, 0x56), ("lsr", AbsX, 0x5E),
    ("ror", Dp, 0x66), ("ror", Imp, 0x6A), ("ror", Abs, 0x6E), ("ror", DpX, 0x76), ("ror", AbsX, 0x7E),
    ("dec", Dp, 0xC6), ("dec", Imp, 0x3A), ("dec", Abs, 0xCE), ("dec", DpX, 0xD6), ("dec", AbsX, 0xDE),
    ("inc", Dp, 0xE6), ("inc", Imp, 0x1A), ("inc", Abs, 0xEE), ("inc", DpX, 0xF6), ("inc", AbsX, 0xFE),
    ("ldx", ImmX, 0xA2), ("ldx", Dp, 0xA6), ("ldx", Abs, 0xAE), ("ldx", DpY, 0xB6), ("ldx", AbsY, 0xBE),
    ("ldy", ImmX, 0xA0), ("ldy", Dp, 0xA4), ("ldy", Abs, 0xAC), ("ldy", DpX, 0xB4), ("ldy", AbsX, 0xBC),
    ("stx", Dp, 0x86), ("stx", Abs, 0x8E), ("stx", DpY, 0x96),
    ("sty", Dp, 0x84), ("sty", Abs, 0x8C), ("sty", DpX, 0x94),
    ("stz", Dp, 0x64), ("stz", DpX, 0x74), ("stz", Abs, 0x9C), ("stz", AbsX, 0x9E),
    ("cpx", ImmX, 0xE0), ("cpx", Dp, 0xE4), ("cpx", Abs, 0xEC),
    ("cpy", ImmX, 0xC0), ("cpy", Dp, 0xC4), ("cpy", Abs, 0xCC),
    ("bit", ImmM, 0x89), ("bit", Dp, 0x24), ("bit", Abs, 0x2C), ("bit", DpX, 0x34), ("bit", AbsX, 0x3C),
    ("tsb", Dp, 0x04), ("tsb", Abs, 0x0C), ("trb", Dp, 0x14), ("trb", Abs, 0x1C),
    ("bpl", Rel8, 0x10), ("bmi", Rel8, 0x30), ("bvc", Rel8, 0x50), ("bvs", Rel8, 0x70),
    ("bcc", Rel8, 0x90), ("bcs", Rel8, 0xB0), ("bne", Rel8, 0xD0), ("beq", Rel8, 0xF0),
    ("bra", Rel8, 0x80), ("brl", Rel16, 0x82), ("per", Rel16, 0x62),
    ("jmp", Abs, 0x4C), ("jmp", AbsInd, 0x6C), ("jmp", AbsIndX, 0x7C),
    ("jml", Long, 0x5C), ("jml", AbsLongInd, 0xDC),
    ("jsr", Abs, 0x20), ("jsr", AbsIndX, 0xFC), ("jsl", Long, 0x22),
    ("rts", Imp, 0x60), ("rtl", Imp, 0x6B), ("rti", Imp, 0x40),
    ("brk", Imm8, 0x00), ("cop", Imm8, 0x02), ("wdm", Imm8, 0x42),
    ("rep", Imm8, 0xC2), ("sep", Imm8, 0xE2),
    ("pea", Imm16, 0xF4), ("pei", DpInd, 0xD4),
    ("mvn", Move, 0x54), ("mvp", Move, 0x44),
    ("php", Imp, 0x08), ("plp", Imp, 0x28), ("pha", Imp, 0x48), ("pla", Imp, 0x68),
    ("phx", Imp, 0xDA), ("plx", Imp, 0xFA), ("phy", Imp, 0x5A), ("ply", Imp, 0x7A),
    ("phb", Imp, 0x8B), ("plb", Imp, 0xAB), ("phd", Imp, 0x0B), ("pld", Imp, 0x2B),
    ("phk", Imp, 0x4B),
    ("clc", Imp, 0x18), ("sec", Imp, 0x38), ("cli", Imp, 0x58), ("sei", Imp, 0x78),
    ("clv", Imp, 0xB8), ("cld", Imp, 0xD8), ("sed", Imp, 0xF8), ("xce", Imp, 0xFB),
    ("xba", Imp, 0xEB), ("nop", Imp, 0xEA), ("wai", Imp, 0xCB), ("stp", Imp, 0xDB),
    ("tax", Imp, 0xAA), ("tay", Imp, 0xA8), ("txa", Imp, 0x8A), ("tya", Imp, 0x98),
    ("txs", Imp, 0x9A), ("tsx", Imp, 0xBA), ("txy", Imp, 0x9B), ("tyx", Imp, 0xBB),
    ("tcd", Imp, 0x5B), ("tdc", Imp, 0x7B), ("tcs", Imp, 0x1B), ("tsc", Imp, 0x3B),
    ("inx", Imp, 0xE8), ("iny", Imp, 0xC8), ("dex", Imp, 0xCA), ("dey", Imp, 0x88),
];

/// The opcode of `mnemonic` in `mode`, if the processor has it.
pub(crate) fn opcode(mnemonic: &str, mode: Mode) -> Option<u8> {
    if let Some((_, base)) = ALU_BASES.iter().find(|(name, _)| *name == mnemonic) {
        // `sta #` does not exist; its slot belongs to `bit #`.
        if mnemonic == "sta" && mode == ImmM {
            return None;
        }
        return ALU
            .iter()
            .find(|(m, _)| *m == mode)
            .map(|(_, offset)| base + offset);
    }
    OTHERS
        .iter()
        .find(|(name, m, _)| *name == mnemonic && *m == mode)
        .map(|(_, _, code)| *code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_covers_every_opcode_exactly_once() {
        let mut seen = [0u32; 256];
        for (name, _) in ALU_BASES {
            for (mode, _) in ALU {
                if let Some(code) = opcode(name, mode) {
                    seen[usize::from(code)] += 1;
                }
            }
        }
        for (_, _, code) in OTHERS {
            seen[usize::from(*code)] += 1;
        }
        let wrong: Vec<usize> = (0..256).filter(|&i| seen[i] != 1).collect();
        assert!(wrong.is_empty(), "opcodes not defined once: {wrong:02X?}");
    }
}
