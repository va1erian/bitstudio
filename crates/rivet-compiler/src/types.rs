//! The types of the language.

use rivet_mir::Ty;

/// A scalar type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    Bool,
    U8,
    U16,
    I16,
    I32,
    Fix,
    Entity,
    Tile,
    /// Tiles with more than one palette, by the position of their first cell in
    /// the cells table. It has no name: only `tiles` declares one.
    Sheet,
    Stage,
    Color,
    Image,
    Map,
    Sound,
    Music,
    /// Lines of colours, by their place in the table of `raster.rs`; so is a
    /// wave. 0 is neither.
    Gradient,
    Wave,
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
    /// The built-in type called `name`.
    pub fn named(name: &str) -> Option<Type> {
        Some(match name {
            "bool" => Type::Bool,
            "u8" => Type::U8,
            "u16" => Type::U16,
            "i16" => Type::I16,
            "i32" => Type::I32,
            "fix" => Type::Fix,
            "Entity" => Type::Entity,
            "tile" => Type::Tile,
            "stage" => Type::Stage,
            "color" => Type::Color,
            "image" => Type::Image,
            "map" => Type::Map,
            "sound" => Type::Sound,
            "music" => Type::Music,
            "gradient" => Type::Gradient,
            "wave" => Type::Wave,
            "text" => Type::Text,
            "script" => Type::Script,
            _ => return None,
        })
    }

    /// How values are represented.
    pub fn mir(self) -> Ty {
        match self {
            Type::Bool
            | Type::U8
            | Type::Image
            | Type::Stage
            | Type::Enum(_)
            | Type::Unit
            | Type::Never => Ty::U8,
            Type::I16 => Ty::I16,
            Type::I32 | Type::Fix => Ty::I32,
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
