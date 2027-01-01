//! The text form of a level.
//!
//! ```text
//! # The yard at dusk.
//! light 0.5 -0.8 0.4  #ffd6aa #605c80
//! fog 4 15
//! backdrop #585070
//! near 40
//!
//! mesh ground models/ground.mesh
//! mesh crate models/crate.mesh
//! mesh shelf models/shelf.mesh beyond 26 models/shelf_far.mesh
//!
//! put ground 0 0 0 behind=3
//! put crate -6 0 7.5 yaw=1200 tint=#ffe0c0
//! put crate 2 0.5 1 ghost
//! put crate 0 0 9 name=door
//! thing gem 3 0.8 4 phase=9000
//! ```
//!
//! Places are in units: `x` to the right, `y` up and `z` away. `put` places a mesh, which
//! stays there and stops whoever walks into it, unless it is a `ghost`; one that is `hidden`
//! does so without being seen. It is turned by its `yaw`, `pitch` and `roll`, 65536 being a
//! full turn. A program switches all those with a `name` on and off. `thing` places what a
//! function of the program makes, as in a map; see [`ThingSpec`].
//!
//! A mesh that is `beyond` some distance can be another one, with fewer faces.
//!
//! `light` has the way that light goes, its colour and that of the shade; `fog` where things
//! begin to fade into the `backdrop` and where they are gone; `near` how far around the
//! camera things live. What is left out is as [`Level::default`] says.
//!
//! A `#` before a space, or at the beginning of a line, starts a comment. Comments stay with
//! the line below them, and a line that nobody changed is written as it was read.

mod change;
mod read;
#[cfg(test)]
mod tests;
mod write;

pub use change::SettingKind;

use rivet_assets::ThingSpec;

use crate::note::Note;

/// The parts of a unit that lengths in a level are counted in. A person writes `0.8` or
/// `0.125`, and that is what is written back.
pub const PARTS: i32 = 1000;

/// How far from the middle something may be placed, in [`PARTS`].
pub const MAX_PLACE: i32 = 500 * PARTS;

/// The longest distance that something can be seen from, in [`PARTS`].
pub const MAX_SIGHT: i32 = 256 * PARTS;

/// The most meshes that are put in one level, and the most things.
pub const MAX_PLACED: usize = 512;

/// The most that `behind` may be, in [`PARTS`].
pub const MAX_BEHIND: i32 = 15 * PARTS;

/// Three lengths, in [`PARTS`].
pub type Place = [i32; 3];

/// A level: what it looks like, the meshes it is made of, and what is placed in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Level {
    /// How it looks, each kind of them at most once.
    pub(crate) settings: Vec<Line<Setting>>,
    /// The meshes that are put in it.
    pub meshes: Vec<Line<MeshFile>>,
    /// What is in it, in the order of the file.
    pub placed: Vec<Line<Placed>>,
    /// The comments below the last line.
    pub(crate) end: Vec<String>,
}

/// A line of a level, and what stands around it in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line<T> {
    /// What it says.
    pub what: T,
    pub(crate) note: Note,
}

/// Light, fog and what else a level is seen in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    /// Where light goes, its colour and that of the shade.
    Light(Light),
    /// Where things begin to fade, and where they are gone, in [`PARTS`].
    Fog([i32; 2]),
    /// The colour behind everything.
    Backdrop([u8; 3]),
    /// How far around the camera things live, in [`PARTS`].
    Near(i32),
}

/// The light of a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Light {
    /// The way that it goes, of any length but none, each part at most [`MAX_PLACE`].
    pub way: Place,
    /// Its colour.
    pub color: [u8; 3],
    /// The colour where it does not come to.
    pub shade: [u8; 3],
}

/// A mesh of a level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeshFile {
    /// What the lines that put it somewhere call it.
    pub name: String,
    /// Its file, from the project's folder.
    pub path: String,
    /// What is drawn in its stead where it is small.
    pub far: Option<Far>,
}

/// A mesh with fewer faces, for one that is far away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Far {
    /// How far ahead of the camera, in [`PARTS`], up to [`MAX_SIGHT`].
    pub from: i32,
    /// Its file, from the project's folder.
    pub path: String,
}

/// Something in a level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    /// What it is.
    pub what: What,
    /// Where it is, in [`PARTS`].
    pub at: Place,
}

/// What can be in a level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// A mesh, which stays where it is.
    Piece(Piece),
    /// What a function of the program makes.
    Thing(ThingSpec),
}

/// A mesh that is put somewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// Which of [`Level::meshes`] it is.
    pub mesh: usize,
    /// Its yaw, pitch and roll, 65536 being a full turn.
    pub turn: [u16; 3],
    /// White leaves the colours of the mesh as they are.
    pub tint: [u8; 3],
    /// How many [`PARTS`] farther away it counts as when faces are sorted.
    pub behind: i32,
    /// Whether one sees and touches it.
    pub presence: Presence,
    /// What a program calls it that switches it on and off. Several may have the same.
    pub name: Option<String>,
}

/// How a mesh that is put somewhere is there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Presence {
    /// One sees it, and cannot walk through it.
    #[default]
    Solid,
    /// One sees it, and walks through it.
    Ghost,
    /// One does not see it, and cannot walk through it.
    Hidden,
}

impl Presence {
    /// How it is written, which a solid one is not.
    pub fn word(self) -> Option<&'static str> {
        match self {
            Presence::Solid => None,
            Presence::Ghost => Some("ghost"),
            Presence::Hidden => Some("hidden"),
        }
    }
}

impl<T> Line<T> {
    /// One that no file has yet.
    pub fn new(what: T) -> Line<T> {
        let note = Note::default();
        Line { what, note }
    }

    /// The line of the file that it was read from, counted from 1.
    pub fn number(&self) -> Option<usize> {
        Some(self.note.number).filter(|number| *number > 0)
    }
}

impl Piece {
    /// One that is not turned and leaves its mesh as it is.
    pub fn new(mesh: usize) -> Piece {
        Piece {
            mesh,
            turn: [0; 3],
            tint: [255; 3],
            behind: 0,
            presence: Presence::Solid,
            name: None,
        }
    }
}

impl Level {
    /// The light; without one, all colours are as they are.
    pub fn light(&self) -> Option<Light> {
        self.setting(|setting| match setting {
            Setting::Light(light) => Some(light),
            _ => None,
        })
    }

    /// Where fog begins and where nothing is seen any more; without fog, both are
    /// [`MAX_SIGHT`].
    pub fn fog(&self) -> [i32; 2] {
        let fog = self.setting(|setting| match setting {
            Setting::Fog(fog) => Some(fog),
            _ => None,
        });
        fog.unwrap_or([MAX_SIGHT; 2])
    }

    /// The colour behind everything, black if the level says nothing.
    pub fn backdrop(&self) -> [u8; 3] {
        let color = self.setting(|setting| match setting {
            Setting::Backdrop(color) => Some(color),
            _ => None,
        });
        color.unwrap_or_default()
    }

    /// How far around the camera things live: 40 units if the level says nothing.
    pub fn near(&self) -> i32 {
        let near = self.setting(|setting| match setting {
            Setting::Near(near) => Some(near),
            _ => None,
        });
        near.unwrap_or(40 * PARTS)
    }

    fn setting<T>(&self, wanted: impl Fn(Setting) -> Option<T>) -> Option<T> {
        self.settings.iter().find_map(|line| wanted(line.what))
    }

    /// The meshes that are put somewhere, and their lines.
    pub fn pieces(&self) -> impl Iterator<Item = (&Piece, &Line<Placed>)> {
        self.placed.iter().filter_map(|line| match &line.what.what {
            What::Piece(piece) => Some((piece, line)),
            What::Thing(_) => None,
        })
    }

    /// What functions of the program make, and their lines.
    pub fn things(&self) -> impl Iterator<Item = (&ThingSpec, &Line<Placed>)> {
        self.placed.iter().filter_map(|line| match &line.what.what {
            What::Thing(spec) => Some((spec, line)),
            What::Piece(_) => None,
        })
    }
}
