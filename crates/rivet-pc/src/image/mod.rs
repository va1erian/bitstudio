//! The program file.

mod decode;
mod encode;
mod listing;
mod space;
mod validate;

use std::fmt;

use rivet_mir::Kind;
use rivet_mir::assets::Assets;
use rivet_mir::{SourceLine, Target};

use crate::op::{Op, RegionId, Slot};

pub(crate) use validate::{TILE_BYTES, VIDEO_TILES};

/// The most variables (and table elements) a program can have.
pub(crate) const MAX_SLOTS: usize = 1 << 22;
/// The most instructions a program can have.
pub(crate) const MAX_CODE: usize = 1 << 22;

/// What the file begins with, by the PC it is for. A 3D program has other assets.
const MAGIC: [(Target, [u8; 4]); 2] = [(Target::Pc, *b"RVX\x1a"), (Target::Pc3d, *b"RV3\x1a")];
const VERSION: u16 = 16;

/// Why a file is not a usable program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageError(pub String);

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ImageError {}

/// A named, bounds-checked range of memory: an array or a constant table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Region {
    pub name: String,
    pub base: u32,
    pub len: u32,
}

/// Where a function starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FuncInfo {
    pub name: String,
    pub entry: u32,
}

/// The source line of the instructions from `pc` on; line 0 means unknown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LineEntry {
    pub pc: u32,
    pub at: SourceLine,
}

/// A compiled program. Every `Image` has passed validation, so the machine can
/// trust its slots, jump targets and references.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// One of the two PCs.
    pub(crate) target: Target,
    pub(crate) title: String,
    pub(crate) files: Vec<String>,
    pub(crate) entry: u32,
    pub(crate) code: Vec<Op>,
    pub(crate) regions: Vec<Region>,
    pub(crate) funcs: Vec<FuncInfo>,
    /// What the program may stop with, for [`Op::Fail`].
    pub(crate) messages: Vec<String>,
    pub(crate) memory_len: u32,
    /// The first memory slots at power on; the rest are 0.
    pub(crate) init: Vec<i32>,
    pub(crate) lines: Vec<LineEntry>,
    pub(crate) assets: Assets,
}

impl Image {
    /// The game's title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Whether the game is one in 3D, whose pad has twelve buttons and not eight.
    pub fn is_3d(&self) -> bool {
        self.target.kind() == Kind::Space
    }

    pub(crate) fn initial_memory(&self) -> Vec<i32> {
        let mut memory = self.init.clone();
        memory.resize(self.memory_len as usize, 0);
        memory
    }

    /// The slot of element `index` of a region, if it has one.
    #[inline]
    pub(crate) fn element(&self, region: RegionId, index: i32) -> Option<Slot> {
        let region = &self.regions[region.0 as usize];
        // A negative index becomes too large to be in range.
        let index = index as u32;
        (index < region.len).then(|| Slot(region.base + index))
    }

    /// The source line of the instruction at `pc`, when known.
    pub(crate) fn line_at(&self, pc: usize) -> Option<SourceLine> {
        let after = self.lines.partition_point(|e| e.pc as usize <= pc);
        let at = self.lines.get(after.checked_sub(1)?)?.at;
        (at.line != 0).then_some(at)
    }

    /// `file:line` of the instruction at `pc`, when known.
    pub(crate) fn location(&self, pc: usize) -> Option<String> {
        let at = self.line_at(pc)?;
        let file = self.files.get(usize::from(at.file))?;
        Some(format!("{file}:{}", at.line))
    }
}
