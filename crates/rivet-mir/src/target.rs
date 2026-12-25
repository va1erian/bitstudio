//! The machines Rivet compiles for.

/// A machine a program is compiled for.
///
/// Lowering is per target: screen size, colours and tile references are
/// constants by the time a backend sees them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Target {
    /// Bytecode for the Rivet virtual machine on a desktop computer.
    Pc,
    /// Sega Mega Drive / Genesis (68000).
    MegaDrive,
    /// Super Nintendo (65816).
    Snes,
}

/// The brightness of the Mega Drive's eight colour levels. The steps of its
/// video chip are uneven (measured on consoles; the table is the one jgenesis
/// uses in `genesis-components/src/vdp/colors.rs`).
const MD_LEVELS: [u8; 8] = [0, 52, 87, 116, 144, 172, 206, 255];

impl Target {
    /// Every target, in the order tools list them.
    pub const ALL: [Target; 3] = [Target::Pc, Target::MegaDrive, Target::Snes];

    /// The targets that are consoles, with memories to run out of.
    pub const CONSOLES: [Target; 2] = [Target::MegaDrive, Target::Snes];

    /// The visible picture in pixels.
    pub const fn screen(self) -> (u16, u16) {
        match self {
            Target::Pc | Target::MegaDrive => (320, 224),
            Target::Snes => (256, 224),
        }
    }

    /// The short name used on command lines and in manifests.
    pub const fn id(self) -> &'static str {
        match self {
            Target::Pc => "pc",
            Target::MegaDrive => "md",
            Target::Snes => "snes",
        }
    }

    /// The name shown to people.
    pub const fn title(self) -> &'static str {
        match self {
            Target::Pc => "PC",
            Target::MegaDrive => "Mega Drive",
            Target::Snes => "Super Nintendo",
        }
    }

    /// The extension of the file a build produces.
    pub const fn extension(self) -> &'static str {
        match self {
            Target::Pc => "rvx",
            Target::MegaDrive => "md",
            Target::Snes => "sfc",
        }
    }

    /// Whether a processor of its own plays sounds and songs, and the program only
    /// says which. On the others the program plays them, a frame at a time.
    pub const fn plays_scores(self) -> bool {
        matches!(self, Target::Snes)
    }

    /// Whether the vertical blank interrupts the program for
    /// [`Program::at_blank`](crate::Program::at_blank), so that music goes on in a
    /// frame that takes long.
    pub const fn calls_at_blanks(self) -> bool {
        matches!(self, Target::MegaDrive)
    }

    /// The target named `id`, as [`Target::id`] spells it.
    pub fn from_id(id: &str) -> Option<Target> {
        Target::ALL.into_iter().find(|t| t.id() == id)
    }

    /// Encodes a 24-bit colour the way this machine stores it: Mega Drive
    /// `0000BBB0GGG0RRR0`, others `0BBBBBGGGGGRRRRR`. Each part becomes the
    /// nearest one the machine can show.
    pub fn color(self, [r, g, b]: [u8; 3]) -> u16 {
        match self {
            Target::MegaDrive => {
                let level = |c: u8| {
                    let nearest = (0..8).min_by_key(|i| MD_LEVELS[*i as usize].abs_diff(c));
                    nearest.expect("there are eight levels")
                };
                level(b) << 9 | level(g) << 5 | level(r) << 1
            }
            Target::Pc | Target::Snes => {
                let level = |c: u8| (u16::from(c) * 31 + 127) / 255;
                level(b) << 10 | level(g) << 5 | level(r)
            }
        }
    }

    /// What a colour encoded by [`Target::color`] looks like on this machine;
    /// 5-bit parts are widened as `rivet-pc/src/video.rs` does.
    pub fn shown(self, color: u16) -> [u8; 3] {
        let bits = |shift: u16, mask: u16| color >> shift & mask;
        match self {
            Target::MegaDrive => [1, 5, 9].map(|shift| MD_LEVELS[usize::from(bits(shift, 7))]),
            Target::Pc | Target::Snes => [0, 5, 10].map(|shift| {
                let level = bits(shift, 31);
                (level << 3 | level >> 2) as u8
            }),
        }
    }

    /// Encodes a playfield cell showing `tile` in `palette`.
    pub const fn cell(self, tile: u16, palette: u16) -> u16 {
        match self {
            Target::MegaDrive => tile | palette << 13,
            Target::Pc | Target::Snes => tile | palette << 10,
        }
    }

    /// The bits OR-ed into a cell to mirror it horizontally.
    pub const fn cell_flip_x(self) -> u16 {
        match self {
            Target::MegaDrive => 1 << 11,
            Target::Pc | Target::Snes => 1 << 14,
        }
    }

    /// The bits OR-ed into a cell to mirror it vertically.
    pub const fn cell_flip_y(self) -> u16 {
        match self {
            Target::MegaDrive => 1 << 12,
            Target::Pc | Target::Snes => 1 << 15,
        }
    }

    /// The bit OR-ed into a cell to draw it above sprites.
    pub const fn cell_over_sprites(self) -> u16 {
        match self {
            Target::MegaDrive => 1 << 15,
            Target::Pc | Target::Snes => 1 << 13,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_use_the_native_bit_layout() {
        assert_eq!(Target::MegaDrive.color([255, 0, 0]), 0x000E);
        assert_eq!(Target::MegaDrive.color([0, 0, 255]), 0x0E00);
        assert_eq!(Target::MegaDrive.color([16, 20, 48]), 0x0200);
        assert_eq!(Target::MegaDrive.color([95, 100, 150]), 0x0844);
        assert_eq!(Target::Snes.color([255, 0, 0]), 0x001F);
        assert_eq!(Target::Snes.color([255, 255, 255]), 0x7FFF);
    }

    #[test]
    fn a_shown_colour_encodes_to_itself() {
        for target in Target::ALL {
            for color in [[255, 255, 255], [0, 0, 0], [200, 30, 99], [16, 20, 48]] {
                let native = target.color(color);
                assert_eq!(target.color(target.shown(native)), native, "{target:?}");
            }
            assert_eq!(target.shown(target.color([255, 0, 255])), [255, 0, 255]);
        }
    }

    #[test]
    fn ids_round_trip() {
        for target in Target::ALL {
            assert_eq!(Target::from_id(target.id()), Some(target));
        }
        assert_eq!(Target::from_id("nes"), None);
    }
}
