//! The machines Rivet compiles for.

use std::ops::Range;

use serde::{Deserialize, Serialize};

/// The palette in the cells of a PC that show the tiles for letters, which are above those
/// that 10 bits can tell apart. Their colours are in [`Lettering::palette`].
///
/// [`Lettering::palette`]: crate::assets::Lettering::palette
pub const PC_LETTER_CELLS: u16 = 7;

/// What a project is made for. It decides the library, the assets and the machines
/// a program can have.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    /// Playfields and sprites.
    #[default]
    Flat,
    /// Scenes in space.
    Space,
}

impl Kind {
    /// Both.
    pub const ALL: [Kind; 2] = [Kind::Flat, Kind::Space];

    /// The name used in manifests.
    pub const fn id(self) -> &'static str {
        match self {
            Kind::Flat => "2d",
            Kind::Space => "3d",
        }
    }

    /// The name shown to people.
    pub const fn title(self) -> &'static str {
        match self {
            Kind::Flat => "2D",
            Kind::Space => "3D",
        }
    }

    /// The kind named `id`, as [`Kind::id`] spells it.
    pub fn from_id(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.id() == id)
    }

    /// The machines that projects of this kind run on, in the order tools list them.
    pub const fn targets(self) -> &'static [Target] {
        match self {
            Kind::Flat => &Target::FLAT,
            Kind::Space => &Target::SPACE,
        }
    }

    /// The machine named `id`, as [`Target::id`] spells it.
    pub fn target(self, id: &str) -> Option<Target> {
        self.targets().iter().copied().find(|t| t.id() == id)
    }

    /// How many voices play at once.
    pub const fn voices(self) -> usize {
        match self {
            Kind::Flat => 6,
            Kind::Space => 16,
        }
    }

    /// How many of [`Kind::voices`], from the first on, are for the tracks of a song. The
    /// others play effects.
    pub const fn song_voices(self) -> usize {
        match self {
            Kind::Flat => 4,
            Kind::Space => 8,
        }
    }

    /// The room of each of the two copies that a slot for saved games has, for three slots.
    pub const fn save_copy(self) -> usize {
        match self {
            Kind::Flat => 1360,
            // The games of 3D projects can be on a card.
            Kind::Space => CARD_BYTES / 6,
        }
    }

    /// The PC of this kind.
    pub const fn pc(self) -> Target {
        match self {
            Kind::Flat => Target::Pc,
            Kind::Space => Target::Pc3d,
        }
    }
}

/// A machine a program is compiled for.
///
/// Lowering is per target: screen size, colours and tile references are
/// constants by the time a backend sees them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Target {
    /// Bytecode for the Rivet virtual machine on a desktop computer.
    Pc,
    /// Sega Mega Drive / Genesis (68000).
    MegaDrive,
    /// Super Nintendo (65816).
    Snes,
    /// The PC of a 3D project: the same virtual machine with another picture. People
    /// see and write "PC" for both.
    Pc3d,
    /// Sony PlayStation (R3000).
    Ps1,
    /// Nintendo 64 (VR4300).
    Nintendo64,
}

/// The brightness of the Mega Drive's eight colour levels. The steps of its
/// video chip are uneven (measured on consoles; the table is the one jgenesis
/// uses in `genesis-components/src/vdp/colors.rs`).
const MD_LEVELS: [u8; 8] = [0, 52, 87, 116, 144, 172, 206, 255];

/// The size of the memory that outlasts a program, on every machine.
pub const SAVE_BYTES: usize = 8 * 1024;

/// What a game has of that on a memory card: a block of 8 KiB without the two sectors of 128
/// bytes that the menu of a PlayStation shows, in whole sectors for each copy of a saved
/// game.
pub const CARD_BYTES: usize = 6 * 10 * 128;

impl Target {
    /// The machines of 2D projects, in the order tools list them.
    pub const FLAT: [Target; 3] = [Target::Pc, Target::MegaDrive, Target::Snes];

    /// The machines of 3D projects, in the order tools list them.
    pub const SPACE: [Target; 3] = [Target::Pc3d, Target::Ps1, Target::Nintendo64];

    /// The kind of project it belongs to.
    pub const fn kind(self) -> Kind {
        match self {
            Target::Pc | Target::MegaDrive | Target::Snes => Kind::Flat,
            Target::Pc3d | Target::Ps1 | Target::Nintendo64 => Kind::Space,
        }
    }

    /// Whether it is a console, with memories to run out of.
    pub const fn is_console(self) -> bool {
        !matches!(self, Target::Pc | Target::Pc3d)
    }

    /// The visible picture in pixels.
    pub const fn screen(self) -> (u16, u16) {
        match self {
            Target::Pc | Target::MegaDrive => (320, 224),
            Target::Snes => (256, 224),
            Target::Pc3d | Target::Ps1 | Target::Nintendo64 => (320, 240),
        }
    }

    /// The short name used on command lines and in manifests. It is unique within a
    /// [`Kind`].
    pub const fn id(self) -> &'static str {
        match self {
            Target::Pc | Target::Pc3d => "pc",
            Target::MegaDrive => "md",
            Target::Snes => "snes",
            Target::Ps1 => "ps1",
            Target::Nintendo64 => "n64",
        }
    }

    /// The name shown to people.
    pub const fn title(self) -> &'static str {
        match self {
            Target::Pc | Target::Pc3d => "PC",
            Target::MegaDrive => "Mega Drive",
            Target::Snes => "Super Nintendo",
            Target::Ps1 => "PlayStation",
            Target::Nintendo64 => "Nintendo 64",
        }
    }

    /// The extension of the file a build produces.
    pub const fn extension(self) -> &'static str {
        match self {
            Target::Pc | Target::Pc3d => "rvx",
            Target::MegaDrive => "md",
            Target::Snes => "sfc",
            Target::Ps1 => "exe",
            Target::Nintendo64 => "z64",
        }
    }

    /// Whether a processor of its own plays sounds and songs, and the program only
    /// says which. On the others the program plays them, a frame at a time.
    pub const fn plays_scores(self) -> bool {
        matches!(self, Target::Snes)
    }

    /// Whether saved games are on a memory card, which can be missing, full or another one.
    pub const fn saves_on_card(self) -> bool {
        matches!(self, Target::Ps1)
    }

    /// Whether the vertical blank interrupts the program for
    /// [`Program::at_blank`](crate::Program::at_blank), so that music goes on in a
    /// frame that takes long.
    pub const fn calls_at_blanks(self) -> bool {
        matches!(self, Target::MegaDrive | Target::Ps1 | Target::Nintendo64)
    }

    /// Encodes a 24-bit colour the way this machine stores it: Mega Drive
    /// `0000BBB0GGG0RRR0`, others `0BBBBBGGGGGRRRRR`, which the runtime of a Nintendo 64
    /// turns round. Each part becomes the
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
            _ => {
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
            _ => [0, 5, 10].map(|shift| {
                let level = bits(shift, 31);
                (level << 3 | level >> 2) as u8
            }),
        }
    }

    /// The palettes that the pictures of cells can have, by their place in
    /// [`Assets::palette`](crate::assets::Assets::palette).
    ///
    /// A Super Nintendo has 8 for its playfields and 8 more for sprites (jgenesis,
    /// `snes-core/src/ppu.rs`, `resolve_pixel_color`), and one of the playfields' is for
    /// the layer of the letters. A PC has as many, so that pictures made for one are good
    /// for the other. A Mega Drive has 4 for everything (jgenesis,
    /// `genesis-components/src/vdp.rs`).
    pub const fn cell_palettes(self) -> Range<usize> {
        match self {
            Target::Pc | Target::Snes => 0..7,
            Target::MegaDrive | Target::Pc3d | Target::Ps1 | Target::Nintendo64 => 0..4,
        }
    }

    /// The palettes that sprites can have: those of cells, or others behind them. Of the
    /// 8 that a Super Nintendo has, these are the 4 that `Fade` can add light to.
    pub const fn sprite_palettes(self) -> Range<usize> {
        match self {
            Target::Pc | Target::Snes => 7..11,
            Target::MegaDrive | Target::Pc3d | Target::Ps1 | Target::Nintendo64 => 0..4,
        }
    }

    /// How many colours are loaded at once, with the transparent ones.
    pub const fn colors(self) -> usize {
        16 * self.sprite_palettes().end
    }

    /// Encodes a playfield cell showing `tile` in `palette`. A PC has 10 bits for the
    /// tile; those above, which are for letters, are told by a palette that no picture
    /// has, [`PC_LETTER_CELLS`].
    pub const fn cell(self, tile: u16, palette: u16) -> u16 {
        match self {
            Target::MegaDrive => tile | palette << 13,
            Target::Pc if tile > 0x3FF => tile & 0x3FF | PC_LETTER_CELLS << 10,
            _ => tile | palette << 10,
        }
    }

    /// The bits OR-ed into a cell to mirror it horizontally.
    pub const fn cell_flip_x(self) -> u16 {
        match self {
            Target::MegaDrive => 1 << 11,
            _ => 1 << 14,
        }
    }

    /// The bits OR-ed into a cell to mirror it vertically.
    pub const fn cell_flip_y(self) -> u16 {
        match self {
            Target::MegaDrive => 1 << 12,
            _ => 1 << 15,
        }
    }

    /// The bit OR-ed into a cell to draw it above sprites.
    pub const fn cell_over_sprites(self) -> u16 {
        match self {
            Target::MegaDrive => 1 << 15,
            _ => 1 << 13,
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
        for &target in Kind::ALL.iter().flat_map(|kind| kind.targets()) {
            for color in [[255, 255, 255], [0, 0, 0], [200, 30, 99], [16, 20, 48]] {
                let native = target.color(color);
                assert_eq!(target.color(target.shown(native)), native, "{target:?}");
            }
            assert_eq!(target.shown(target.color([255, 0, 255])), [255, 0, 255]);
        }
    }

    #[test]
    fn ids_round_trip() {
        for kind in Kind::ALL {
            assert_eq!(Kind::from_id(kind.id()), Some(kind));
            for &target in kind.targets() {
                assert_eq!(kind.target(target.id()), Some(target));
                assert_eq!(target.kind(), kind);
            }
            assert_eq!(kind.targets()[0], kind.pc());
        }
        assert_eq!(Kind::from_id("4d"), None);
        assert_eq!(Kind::Flat.target("ps1"), None);
        assert_eq!(Kind::Space.target("snes"), None);
    }
}
