//! Keeping divisions away from the ends of lines, in programs whose lines have
//! colours of their own.
//!
//! The horizontal interrupt sends the colour of the next line (`next_line` in
//! `runtime/lines.s`), and the 68000 only takes it between two instructions. A
//! division is the one instruction long enough to make it late by more than the
//! horizontal blank, so that the line begins in the colour of the one above. Before
//! each division the program therefore looks where the beam is, and lets the end of
//! the line pass if that is too near.

use std::fmt::Write as _;

/// Where in a line a division has to wait for its end, and where that is over: just
/// behind the interrupt, at $A5 (`VDP_HCOUNTER`).
///
/// An instruction that ends more than 40 cycles after that makes its colour late
/// (measured). `divu` takes up to 140 cycles and `divs` 158 (M68000 User's Manual,
/// "Instruction Execution Times"), with some 25 for the operand, the look at the counter
/// and the refresh of memory. A step of the counter is 16/7 cycles.
///
/// In a program with `samples` the Z80 stops the 68000 for 10 cycles more whenever it
/// reads the ROM: for a drum, once in some 65 cycles (`runtime/z80_drum.s`). Earlier than
/// this makes no fewer lines late (measured), and others would wait for nothing.
pub(crate) fn constants(samples: bool) -> &'static str {
    if samples {
        "DIVU_WAITS equ $60\nDIVS_WAITS equ $52\nLINE_ENDED equ $A6\n"
    } else {
        "DIVU_WAITS equ $6C\nDIVS_WAITS equ $62\nLINE_ENDED equ $A6\n"
    }
}

/// From where on in a line `instruction` has to wait: one of the [`constants`].
fn waits_from(instruction: &str) -> Option<&'static str> {
    match instruction.split_whitespace().next()? {
        "divu.w" => Some("DIVU_WAITS"),
        "divs.w" => Some("DIVS_WAITS"),
        _ => None,
    }
}

/// `source` with a wait before every division. It uses no register, and leaves the
/// extend flag alone.
pub(crate) fn keep_free(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    for line in source.lines() {
        if let Some(from) = waits_from(line) {
            // Branches by distance: a label would end the scope of local ones.
            let _ = write!(
                out,
                "    cmpi.b #{from},(VDP_HCOUNTER).l\n    bcs *+12\n    \
                 cmpi.b #LINE_ENDED,(VDP_HCOUNTER).l\n    bcs *-18\n"
            );
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::keep_free;

    /// The division after the wait, the wait itself again, and where both branches go.
    #[test]
    fn the_branches_go_to_the_division_and_to_the_first_look() {
        let constants = "VDP_HCOUNTER equ $C00009\nDIVU_WAITS equ $11\nLINE_ENDED equ $22\n";
        let source = keep_free(&format!("{constants}    divu.w d1,d0\n    rts\n"));
        let code = crate::asm::assemble(&source).expect("it assembles").bytes;
        let look = |bound| [0x0C, 0x39, 0, bound, 0, 0xC0, 0, 0x09];
        // A distance counts from two bytes behind the branch's own address.
        let want = [&look(0x11)[..], &[0x65, 10], &look(0x22), &[0x65, 0xEC]].concat();
        assert_eq!(code[..20], want);
        assert_eq!(code[20..], [0x80, 0xC1, 0x4E, 0x75]);
    }

    #[test]
    fn everything_else_stays() {
        let source = "start:\n    mulu.w d1,d0\n    ; divu.w d1,d0\n    rts\n";
        assert_eq!(keep_free(source), source);
    }
}
