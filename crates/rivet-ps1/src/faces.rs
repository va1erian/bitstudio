//! The loops that draw faces.
//!
//! There is one for each kind of face, so that none of them asks what a face is like
//! while it draws. They differ in how often each step comes, and are written from one
//! description here. `runtime/mesh.s` says what is in the registers.

use std::fmt::Write as _;

use rivet_mir::space::Mix;

use crate::vram::DRAWING;

/// The bytes of a point as it is seen: its place on the screen, and how far away it is.
pub const SEEN: u32 = 8;

/// What makes faces alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Kind {
    /// Four corners and not three.
    pub is_quad: bool,
    pub is_textured: bool,
    /// All corners have the same colour.
    pub is_plain: bool,
    /// How it is mixed with what is behind it.
    pub mix: Option<Mix>,
}

/// The bits for a way to mix, in the page of a texture and in a drawing mode (psx-spx
/// `graphicsprocessingunitgpu.md`, "Texpage Attribute" and "GP0(E1h) - Draw Mode setting").
pub const fn mode(mix: Option<Mix>) -> u16 {
    match mix {
        None | Some(Mix::Half) => 0,
        Some(Mix::Add) => 1 << 5,
    }
}

impl Kind {
    pub const fn corners(self) -> usize {
        if self.is_quad { 4 } else { 3 }
    }

    /// How many colours a face has.
    pub const fn colors(self) -> usize {
        if self.is_plain { 1 } else { self.corners() }
    }

    /// The drawing chip's command (psx-spx `graphicsprocessingunitgpu.md`, "Render
    /// Polygon Commands").
    pub const fn command(self) -> u32 {
        0x20 | (self.is_quad as u32) << 3
            | (self.is_textured as u32) << 2
            | (!self.is_plain as u32) << 4
            | (self.mix.is_some() as u32) << 1
    }

    /// What tells its loops from those of other kinds.
    fn name(self) -> String {
        let mix = self.mix.map(|mix| format!("_{}", mix.name()));
        format!("{:02x}{}", self.command(), mix.unwrap_or_default())
    }

    /// The label of its loop.
    pub fn label(self) -> String {
        format!("draw_{}", self.name())
    }

    /// The label of the loop for a mesh with lamps.
    fn lit_label(self) -> String {
        format!("lit_{}", self.name())
    }

    /// What is drawn of it with lamps, which give each corner a colour of its own.
    fn lit(self) -> Kind {
        let is_plain = false;
        Kind { is_plain, ..self }
    }

    /// Whether the chip has to be told how to mix it. The page of a texture says that, too.
    fn has_mode(self) -> bool {
        self.mix.is_some() && !self.is_textured
    }

    /// The words of a face in the list before its first colour: the one that leads to the
    /// next, and perhaps a drawing mode.
    fn front(self) -> usize {
        1 + usize::from(self.has_mode())
    }

    /// The words of a face in the list.
    pub fn words(self) -> usize {
        let places = if self.is_textured { self.corners() } else { 0 };
        self.front() + self.corners() + self.colors() + places
    }

    /// Where a corner is in the list: its place on the screen, and in the texture.
    pub fn corner(self, corner: usize) -> [usize; 2] {
        let step = (self.words() - self.front() - usize::from(self.is_plain)) / self.corners();
        let place = self.front() + 1 + corner * step;
        [place * 4, place * 4 + 4]
    }

    /// Where a colour is in the list.
    pub fn color(self, number: usize) -> usize {
        match number {
            0 => self.front() * 4,
            _ => self.corner(number)[0] - 4,
        }
    }

    /// The bytes of a face in the program: offsets of its points among those that are
    /// seen, the normal, the colours, and places in the texture.
    fn bytes(self) -> usize {
        16 + 4 * (self.words() - self.front() - self.corners())
    }

    /// The source of its loop. Before it is where the one for lamps is.
    pub fn source(self) -> String {
        let other = format!("dw {}\n", self.lit_label());
        other + &self.turns(&self.label(), self.packet(), self)
    }

    /// The source of the loop for a mesh with lamps.
    pub fn lit_source(self) -> String {
        self.turns(&self.lit_label(), self.lit_packet(), self.lit())
    }

    /// A loop that writes `drawn` with `packet`.
    fn turns(self, label: &str, packet: Vec<String>, drawn: Kind) -> String {
        let mut source = format!("{label}:\n.face:\n");
        for part in [self.points(), self.depth(), packet, self.end(drawn)] {
            for line in part {
                // Writing to a string cannot fail.
                let _ = writeln!(source, "    {line}");
            }
        }
        source + ".check:\n" + &self.check()
    }

    /// Leaves the loop's turn if the face looks away. The depths of the corners are in
    /// `t6`, `t7`, `v0` and `v1` then.
    fn points(self) -> Vec<String> {
        let mut lines = vec![
            "lw      t0, 0(a0)",
            "lw      t1, 4(a0)",
            "andi    t2, t0, $FFFF",
            "srl     t3, t0, 16",
            "andi    t4, t1, $FFFF",
            "addu    t2, t2, s0",
            "addu    t3, t3, s0",
            "addu    t4, t4, s0",
            "lwc2    12, 0(t2)",
            "lwc2    13, 0(t3)",
            "lwc2    14, 0(t4)",
        ];
        if self.is_quad {
            lines.extend(["srl     t5, t1, 16", "addu    t5, t5, s0"]);
        }
        lines.extend(["lw      t6, 4(t2)", "lw      t7, 4(t3)", "nclip"]);
        lines.push("lw      v0, 4(t4)");
        if self.is_quad {
            lines.push("lw      v1, 4(t5)");
        }
        lines.extend([
            "beqz    s1, .check",
            "mfc2    at, 24",
            "xor     at, at, s8",
            "blez    at, .next",
        ]);
        lines.into_iter().map(String::from).collect()
    }

    /// Finds the place in the table for `t6`, by the mean depth of the corners.
    fn depth(self) -> Vec<String> {
        let mut lines = vec![".seen:", "addu    t6, t6, t7", "addu    t6, t6, v0"];
        if self.is_quad {
            lines.extend(["addu    t6, t6, v1", "srl     t6, t6, 8"]);
        } else {
            // A third of a 64th is 341 of 65536, which are 1 and 20 and 320. With 21 of 4096,
            // as the GTE would have it, triangles are 1.6% nearer than they should be.
            lines.extend([
                "sll     at, t6, 2",
                "addu    at, at, t6",
                "sll     at, at, 2",
                "addu    t6, t6, at",
                "sll     at, at, 4",
                "addu    t6, t6, at",
                "srl     t6, t6, 16",
            ]);
        }
        lines.extend([
            "sll     t6, t6, 2",
            "addu    t6, t6, a3",
            "sltu    at, t8, a2",
            "bnez    at, mesh_full",
        ]);
        lines.into_iter().map(String::from).collect()
    }

    /// Where the entry for the depth of a face is from the one that `t6` has. What is
    /// mixed comes after all that is as deep, also in other meshes.
    fn entry(self) -> i32 {
        if self.mix.is_some() { -4 } else { 0 }
    }

    /// Writes the face behind the list, in front of all that is as deep. The second
    /// processor works on a colour while the rest is copied.
    fn packet(self) -> Vec<String> {
        let place = |corner: usize| self.corner(corner)[0];
        let mut lines: Vec<String> = (0..3)
            .map(|corner| format!("swc2    {}, {}(a2)", 12 + corner, place(corner)))
            .collect();
        lines.extend(["lwc2    0, 8(a0)", "lwc2    1, 12(a0)"].map(String::from));
        let mut copies = self.copies(self).into_iter();
        for number in 0..self.colors() {
            lines.push(format!("lwc2    6, {}(a0)", 16 + number * 4));
            lines.extend(copies.by_ref().take(2));
            lines.push("nccs".into());
            lines.extend(copies.by_ref().take(8));
            lines.push(format!("swc2    22, {}(a2)", self.color(number)));
        }
        lines.extend(copies);
        lines
    }

    /// The same with the light of lamps, which is as much farther on than a point as `gp`
    /// says. The light that falls on all of the face is in `t0` and `t1`: red with green
    /// above it, and blue.
    fn lit_packet(self) -> Vec<String> {
        let drawn = self.lit();
        let mut lines: Vec<String> = (0..3)
            .map(|corner| format!("swc2    {}, {}(a2)", 12 + corner, drawn.corner(corner)[0]))
            .collect();
        lines.extend(["lwc2    0, 8(a0)", "lwc2    1, 12(a0)"].map(String::from));
        let mut copies = self.copies(drawn).into_iter();
        lines.extend(copies.by_ref().take(2));
        lines.push("ncs".into());
        lines.extend(copies);
        lines.extend(
            [
                "mfc2    t0, 9",
                "mfc2    v0, 10",
                "mfc2    t1, 11",
                "sll     v0, v0, 16",
                "or      t0, t0, v0",
                "mtc2    zero, 8",
            ]
            .map(String::from),
        );
        for corner in 0..self.corners() {
            lines.extend([
                format!("addu    at, t{}, gp", corner + 2),
                "lw      v0, 0(at)".into(),
                "lw      v1, 4(at)".into(),
                "addu    v0, v0, t0".into(),
                "addu    v1, v1, t1".into(),
            ]);
            // The colour before has to be fetched before the next begins.
            if let Some(before) = corner.checked_sub(1) {
                lines.push(format!("swc2    22, {}(a2)", drawn.color(before)));
            }
            if corner < self.colors() {
                lines.push(format!("lwc2    6, {}(a0)", 16 + corner * 4));
            }
            lines.extend(
                [
                    "mtc2    v0, 9",
                    "srl     v0, v0, 16",
                    "mtc2    v0, 10",
                    "mtc2    v1, 11",
                    "dcpl",
                ]
                .map(String::from),
            );
        }
        lines.push(format!(
            "swc2    22, {}(a2)",
            drawn.color(self.corners() - 1)
        ));
        if self.is_plain {
            lines.push(format!("li      v0, {}", drawn.command()));
            lines.push(format!("sb      v0, {}(a2)", drawn.color(0) + 3));
        }
        lines
    }

    /// What of a face does not need the second processor, if it is written as `drawn`.
    fn copies(self, drawn: Kind) -> Vec<String> {
        let mut words = Vec::new();
        if self.is_quad {
            words.push(("0(t5)".to_string(), drawn.corner(3)[0]));
        }
        if self.is_textured {
            let first = 16 + self.colors() * 4;
            let places = (0..self.corners()).map(|n| (format!("{}(a0)", first + n * 4), n));
            words.extend(places.map(|(from, n)| (from, drawn.corner(n)[1])));
        }
        let mut lines = Vec::new();
        for two in words.chunks(2) {
            let pairs = || ["v0", "v1"].into_iter().zip(two);
            lines.extend(pairs().map(|(reg, (from, _))| format!("lw      {reg}, {from}")));
            lines.extend(pairs().map(|(reg, (_, to))| format!("sw      {reg}, {to}(a2)")));
        }
        if self.has_mode() {
            lines.push(format!(
                "li      v0, {}",
                DRAWING | u32::from(mode(self.mix))
            ));
            lines.push("sw      v0, 4(a2)".into());
        }
        let entry = self.entry();
        lines.extend([
            format!("lw      v0, {entry}(t6)"),
            format!("lui     v1, {}", (drawn.words() - 1) << 8),
            "or      v0, v0, v1".into(),
            "sw      v0, 0(a2)".into(),
            "and     v1, a2, t9".into(),
            format!("sw      v1, {entry}(t6)"),
        ]);
        lines
    }

    fn end(self, drawn: Kind) -> Vec<String> {
        vec![
            format!("addiu   a2, a2, {}", drawn.words() * 4),
            ".next:".into(),
            format!("addiu   a0, a0, {}", self.bytes()),
            "addiu   a1, a1, -1".into(),
            "bnez    a1, .face".into(),
            "j       mesh_group".into(),
        ]
    }

    /// Goes on only if nothing is odd about any corner, or if it is just close and no
    /// texture bends. `runtime/odd.s` draws the others.
    fn check(self) -> String {
        let depths = &["t6", "t7", "v0", "v1"][..self.corners()];
        let mut lines: Vec<String> = vec!["or      at, t6, t7".into()];
        lines.extend(
            depths[2..]
                .iter()
                .map(|depth| format!("or      at, at, {depth}")),
        );
        // All but the highest bit, which is `CLOSE`.
        lines.extend(
            [
                "sll     t0, at, 1",
                "srl     t0, t0, 17",
                "bnez    t0, .odd",
                "mfc2    t0, 24",
                "xor     t0, t0, s8",
                "blez    t0, .next",
                "bgez    at, .seen",
            ]
            .map(String::from),
        );
        lines.extend(
            depths
                .iter()
                .map(|depth| format!("andi    {depth}, {depth}, $FFFF")),
        );
        if self.is_textured {
            let corners = if self.is_quad { "four" } else { "three" };
            lines.push(format!("jal     bent_{corners}"));
            lines.push("beqz    at, .seen".into());
        } else {
            lines.push("j       .seen".into());
        }
        let places = if self.is_textured {
            16 + self.colors() * 4
        } else {
            0
        };
        let step = if self.is_plain { 0 } else { 4 };
        let mix = usize::from(Mix::number(self.mix));
        let what = mix << 24 | step << 16 | places << 8 | self.corners();
        lines.extend([
            ".odd:".into(),
            format!("li      t1, {what}"),
            "jal     odd_face".into(),
            "j       .next".into(),
        ]);
        lines.iter().map(|line| format!("    {line}\n")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mir::space::{Corner, Face};

    #[test]
    fn a_face_takes_as_many_words_as_everywhere() {
        let mixes = [None, Some(Mix::Half), Some(Mix::Add)];
        for (bits, mix) in (0..8).flat_map(|bits| mixes.map(|mix| (bits, mix))) {
            let kind = Kind {
                is_quad: bits & 1 != 0,
                is_textured: bits & 2 != 0,
                is_plain: bits & 4 != 0,
                mix,
            };
            let corner = |n: usize| Corner {
                color: [if kind.is_plain { 0 } else { n as u8 }; 3],
                ..Corner::default()
            };
            let face = Face {
                corners: (0..kind.corners()).map(corner).collect(),
                normal: [0; 3],
                texture: kind.is_textured.then_some(0),
                mix,
            };
            assert_eq!(kind.words(), face.words(), "{kind:?}");
            let last = kind.corner(kind.corners() - 1)[usize::from(kind.is_textured)];
            assert_eq!(last + 4, kind.words() * 4, "{kind:?}");
            assert_eq!(kind.color(0) + 4, kind.corner(0)[0], "{kind:?}");
            rivet_mips::parse(&kind.source()).expect("the assembler knows it");
            rivet_mips::parse(&kind.lit_source()).expect("the assembler knows it");
        }
    }

    #[test]
    fn commands_are_those_of_the_chip() {
        let kind = |is_quad, is_textured, is_plain| Kind {
            is_quad,
            is_textured,
            is_plain,
            mix: None,
        };
        assert_eq!(kind(false, false, true).command(), 0x20);
        assert_eq!(kind(true, true, true).command(), 0x2C);
        assert_eq!(kind(true, true, false).command(), 0x3C);
        let mix = Some(Mix::Half);
        assert_eq!(
            Kind {
                mix,
                ..kind(true, true, false)
            }
            .command(),
            0x3E
        );
    }
}
