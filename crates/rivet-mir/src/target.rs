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

impl Target {
    /// Every target, in the order tools list them.
    pub const ALL: [Target; 3] = [Target::Pc, Target::MegaDrive, Target::Snes];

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

    /// The target named `id`, as [`Target::id`] spells it.
    pub fn from_id(id: &str) -> Option<Target> {
        Target::ALL.into_iter().find(|t| t.id() == id)
    }

    /// Encodes a 24-bit colour the way this machine stores it: Mega Drive
    /// `0000BBB0GGG0RRR0`, others `0BBBBBGGGGGRRRRR`.
    pub fn color(self, [r, g, b]: [u8; 3]) -> u16 {
        let level = |c: u8, max: u16| (u16::from(c) * max + 127) / 255;
        match self {
            Target::MegaDrive => level(b, 7) << 9 | level(g, 7) << 5 | level(r, 7) << 1,
            Target::Pc | Target::Snes => level(b, 31) << 10 | level(g, 31) << 5 | level(r, 31),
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
        assert_eq!(Target::Snes.color([255, 0, 0]), 0x001F);
        assert_eq!(Target::Snes.color([255, 255, 255]), 0x7FFF);
    }

    #[test]
    fn ids_round_trip() {
        for target in Target::ALL {
            assert_eq!(Target::from_id(target.id()), Some(target));
        }
        assert_eq!(Target::from_id("nes"), None);
    }
}
