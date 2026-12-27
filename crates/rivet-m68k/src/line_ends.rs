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

/// From where on in a line `instruction` has to wait: a constant of `runtime/lines.s`.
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
