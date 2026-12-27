//! What writes the faces that `runtime/odd.s` has worked on into the list.
//!
//! Their corners are in memory, 16 bytes each, and not in the second processor as those of
//! `faces.rs` are.

use std::fmt::Write as _;

use crate::faces::Kind;

/// The bit of a command for a face that is mixed with what is behind it (psx-spx
/// `graphicsprocessingunitgpu.md`, "Render Polygon Commands").
const MIXED: u32 = 0x02;

/// The bits of a page for adding both colours (the same, "Texpage Attribute").
const ADDED: u32 = 1 << 5;

/// Where a corner has its colour, and the light of the fog.
const COLOR: u32 = 8;
const LIGHT: u32 = 4;

/// The source of all writers.
pub fn source() -> String {
    let mut source = String::new();
    for is_quad in [false, true] {
        for (is_textured, is_light) in [(false, false), (true, false), (true, true)] {
            let kind = Kind {
                is_quad,
                is_textured,
                is_plain: false,
            };
            let mixed = if is_light { MIXED } else { 0 };
            let _ = writeln!(source, "odd_{:02x}:", kind.command() | mixed);
            for line in writer(kind, is_light) {
                let _ = writeln!(source, "    {line}");
            }
        }
    }
    source
}

/// Writes a face behind the list, in front of all that is as deep. `t1` to `t4` are the
/// corners, `s3` its place in the table, and `s6` where it has the places on its texture,
/// with the colours, the page, and white colours of that in the upper halves.
fn writer(kind: Kind, is_light: bool) -> Vec<String> {
    let mut lines = Vec::new();
    let color = if is_light { LIGHT } else { COLOR };
    let command = kind.command() | if is_light { MIXED } else { 0 };
    for corner in 0..kind.corners() {
        let from = format!("t{}", corner + 1);
        let [seen, place] = kind.corner(corner);
        lines.extend([
            format!("lw      v0, {color}({from})"),
            format!("lw      v1, 0({from})"),
        ]);
        if corner == 0 {
            lines.extend([
                "sll     v0, v0, 8".into(),
                "srl     v0, v0, 8".into(),
                format!("lui     at, {}", command << 8),
                "or      v0, v0, at".into(),
            ]);
        }
        lines.extend([
            format!("sw      v0, {}(a2)", kind.color(corner)),
            format!("sw      v1, {seen}(a2)"),
        ]);
        if kind.is_textured {
            lines.push(format!("lhu     v0, 12({from})"));
            lines.extend(attribute(corner, is_light));
            lines.push(format!("sw      v0, {place}(a2)"));
        }
    }
    lines.extend([
        "lw      v0, 0(s3)".into(),
        format!("lui     v1, {}", (kind.words() - 1) << 8),
        "or      v0, v0, v1".into(),
        "sw      v0, 0(a2)".into(),
        "and     v1, a2, t9".into(),
        "sw      v1, 0(s3)".into(),
        format!("addiu   a2, a2, {}", kind.words() * 4),
        "jr      ra".into(),
    ]);
    lines
}

/// Adds to the place in `v0` what the chip wants to know beside it.
fn attribute(corner: usize, is_light: bool) -> Vec<String> {
    let from = match (corner, is_light) {
        (0, false) => 2,
        (0, true) => 10,
        (1, _) => 6,
        _ => return Vec::new(),
    };
    let mut lines = vec![format!("lhu     v1, {from}(s6)")];
    if corner == 1 && is_light {
        lines.push(format!("ori     v1, v1, {ADDED}"));
    }
    lines.extend(["sll     v1, v1, 16", "or      v0, v0, v1"].map(String::from));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_a_writer_for_each_command_of_the_runtime() {
        let source = source();
        rivet_mips::parse(&source).expect("the assembler knows it");
        for line in include_str!("../runtime/odd.s").lines() {
            if let Some((_, writer)) = line.split_once("jal     odd_") {
                assert!(source.contains(&format!("odd_{writer}:")), "{writer}");
            }
        }
    }
}
