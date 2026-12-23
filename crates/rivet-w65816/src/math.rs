//! The two long multiplications, written out: each 8 by 8 partial product of
//! `MA` and `MB` goes through the hardware multiplier into the 64-bit `MP`.

use std::fmt::Write as _;

/// A routine `name` adding the partial products of byte weight below `limit`.
fn product(name: &str, limit: u32) -> String {
    let mut out = format!("{name}:\n");
    for k in [0, 2, 4, 6, 8] {
        let _ = writeln!(out, "    stz.b MP+{k}");
    }
    for i in 0..4 {
        out.push_str("    sep #$20\n    .a8\n");
        // WRMPYA keeps its value across multiplications.
        let _ = writeln!(out, "    lda.b MA+{i}\n    sta.l $004202");
        for j in (0..4).filter(|j| i + j < limit) {
            let k = i + j;
            let _ = write!(
                out,
                "    sep #$20
    .a8
    lda.b MB+{j}
    sta.l $004203
    nop
    nop
    rep #$20
    .a16
    lda.l $004216
    clc
    adc.b MP+{k}
    sta.b MP+{k}
    bcc {name}_{i}_{j}
"
            );
            for above in (k + 2..8).step_by(2) {
                let _ = writeln!(out, "    inc.b MP+{above}\n    bne {name}_{i}_{j}");
            }
            let _ = writeln!(out, "{name}_{i}_{j}:");
        }
        out.push_str("    rep #$20\n    .a16\n");
    }
    out.push_str("    rts\n");
    out
}

/// `product32` (the low 32 bits) and `product48` (the low 48).
pub(crate) fn products() -> String {
    product("product32", 4) + &product("product48", 6)
}
