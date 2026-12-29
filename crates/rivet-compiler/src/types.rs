//! The types of the language.

use rivet_mir::{Kind, Ty};

/// A scalar type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    Bool,
    U8,
    U16,
    I16,
    I32,
    Fix,
    /// Three `fix`, which are apart from here on: see `parts.rs`.
    Vec,
    Entity,
    Tile,
    /// Tiles with more than one palette, by the position of their first cell in
    /// the cells table.
    Sheet,
    Stage,
    Picture,
    Color,
    Image,
    Map,
    Mesh,
    /// A picture for boards, by the mesh of its first frame.
    Texture,
    /// A model in parts, by its number.
    Figure,
    /// The movements that have a name, by its number; 0 is the first of a figure.
    Movement,
    /// A level of a 3D project, by its number.
    Level,
    Sound,
    Music,
    /// Lines of colours, by their place in the table of `raster.rs`; so are a
    /// wave and a spotlight. 0 is none of them.
    Gradient,
    Wave,
    Spotlight,
    Text,
    /// A script, by its number; 0 is `none`.
    Script,
    /// An enum, by its position in the context.
    Enum(u16),
    /// What a statement evaluates to.
    Unit,
    /// What an expression that never finishes evaluates to.
    Never,
}

impl Type {
    /// The built-in type called `name`. Those that only 2D projects have are also known
    /// in 3D ones, so that they can be told; the other way around, a name is free.
    pub fn named(kind: Kind, name: &str) -> Option<Type> {
        Some(match name {
            "mesh" if kind == Kind::Space => Type::Mesh,
            "texture" if kind == Kind::Space => Type::Texture,
            "figure" if kind == Kind::Space => Type::Figure,
            "movement" if kind == Kind::Space => Type::Movement,
            "level" if kind == Kind::Space => Type::Level,
            "vec" if kind == Kind::Space => Type::Vec,
            "bool" => Type::Bool,
            "u8" => Type::U8,
            "u16" => Type::U16,
            "i16" => Type::I16,
            "i32" => Type::I32,
            "fix" => Type::Fix,
            "Entity" => Type::Entity,
            "tile" => Type::Tile,
            "tiles" => Type::Sheet,
            "stage" => Type::Stage,
            "color" => Type::Color,
            "image" => Type::Image,
            "picture" if kind == Kind::Flat => Type::Picture,
            "map" => Type::Map,
            "sound" => Type::Sound,
            "music" => Type::Music,
            "gradient" => Type::Gradient,
            "wave" => Type::Wave,
            "spotlight" => Type::Spotlight,
            "text" => Type::Text,
            "script" => Type::Script,
            _ => return None,
        })
    }

    /// How values are represented, or each of the [parts](crate::parts::Parts) of one.
    pub fn mir(self) -> Ty {
        match self {
            Type::Bool
            | Type::U8
            | Type::Image
            | Type::Stage
            | Type::Picture
            | Type::Enum(_)
            | Type::Unit
            | Type::Never => Ty::U8,
            Type::I16 => Ty::I16,
            Type::I32 | Type::Fix | Type::Vec => Ty::I32,
            _ => Ty::U16,
        }
    }

    /// Whether it is a whole number type.
    pub fn is_int(self) -> bool {
        matches!(self, Type::U8 | Type::U16 | Type::I16 | Type::I32)
    }

    /// Whether arithmetic is defined on it.
    pub fn is_number(self) -> bool {
        self.is_int() || self == Type::Fix
    }

    /// The whole numbers a literal of this type may have.
    pub fn int_range(self) -> std::ops::RangeInclusive<i64> {
        match self {
            Type::U8 => 0..=255,
            Type::U16 | Type::Tile => 0..=65535,
            Type::I16 | Type::Fix => -32768..=32767,
            _ => i64::from(i32::MIN)..=i64::from(i32::MAX),
        }
    }
}

/// `none`: no entity.
pub const NO_ENTITY: i32 = 0xFFFF;

/// 1.0 as a `fix`.
pub const ONE: i32 = 1 << 16;
