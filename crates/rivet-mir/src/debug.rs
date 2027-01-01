//! What a debugger knows about a program and the MIR does not say: the names,
//! types and scopes of its variables, its components and its systems.
//!
//! It is made beside a [`Program`](crate::Program) and refers to it by number.
//! Nothing of the library is in it, except the components all programs have.

use crate::{FuncId, GlobalId, LocalId, SourceLine};
use serde::{Deserialize, Serialize};

/// The language's side of a program.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DebugInfo {
    /// The enums, which [`Kind::Enum`] numbers.
    pub enums: Vec<EnumNames>,
    /// The names of functions and events used as scripts: value `n` is the
    /// one at `n - 1`, and 0 is `none`.
    pub scripts: Vec<String>,
    /// The program's own variables, in source order. A field of a struct is one
    /// of its own, called `variable.field`. One that nothing uses is left out.
    pub globals: Vec<GlobalInfo>,
    /// The components, by the number that [`LocalKind::Component`] and
    /// [`QueryInfo`] use.
    pub components: Vec<ComponentInfo>,
    /// Where entities are, if the program has any.
    pub entities: Option<EntityStore>,
    /// One for each of [`Program::funcs`](crate::Program::funcs); `None` for
    /// those of the library and those the compiler made.
    pub funcs: Vec<Option<FuncDebug>>,
    /// The systems, in the order they run.
    pub systems: Vec<SystemInfo>,
}

/// How the language shows a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// `true` or `false`.
    Bool,
    /// A whole number.
    Int,
    /// 16.16 fixed point.
    Fix,
    /// An entity's slot; 0xFFFF is `none`.
    Entity,
    /// One of [`DebugInfo::enums`].
    Enum(u16),
    /// One of [`DebugInfo::scripts`].
    Script,
    /// A thing with a number.
    Asset(AssetKind),
}

/// What [`Kind::Asset`] is a number of: a type of the language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetKind {
    /// `tile`
    Tile,
    /// `tiles`
    Tiles,
    /// `stage`
    Stage,
    /// `picture`
    Picture,
    /// `color`
    Color,
    /// `image`
    Image,
    /// `map`
    Map,
    /// `mesh`
    Mesh,
    /// `texture`
    Texture,
    /// `figure`
    Figure,
    /// `movement`
    Movement,
    /// `level`
    Level,
    /// `sound`
    Sound,
    /// `music`
    Music,
    /// `gradient`
    Gradient,
    /// `wave`
    Wave,
    /// `spotlight`
    Spotlight,
    /// `text`
    Text,
}

impl AssetKind {
    /// The type's name.
    pub const fn name(self) -> &'static str {
        match self {
            AssetKind::Tile => "tile",
            AssetKind::Tiles => "tiles",
            AssetKind::Stage => "stage",
            AssetKind::Picture => "picture",
            AssetKind::Color => "color",
            AssetKind::Image => "image",
            AssetKind::Map => "map",
            AssetKind::Mesh => "mesh",
            AssetKind::Texture => "texture",
            AssetKind::Figure => "figure",
            AssetKind::Movement => "movement",
            AssetKind::Level => "level",
            AssetKind::Sound => "sound",
            AssetKind::Music => "music",
            AssetKind::Gradient => "gradient",
            AssetKind::Wave => "wave",
            AssetKind::Spotlight => "spotlight",
            AssetKind::Text => "text",
        }
    }
}

/// The names of an enum's values, from 0 on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnumNames {
    /// The enum.
    pub name: String,
    /// Its members.
    pub members: Vec<String>,
}

/// A variable outside functions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlobalInfo {
    /// Its name, or `variable.field`.
    pub name: String,
    /// Where it is. Whether it is an array, and its length, is in
    /// [`Global::len`](crate::Global::len).
    pub global: GlobalId,
    /// The type of the value or of the elements.
    pub kind: Kind,
}

/// A component.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentInfo {
    /// The struct's name.
    pub name: String,
    /// Its bit among the 32 of an entity: `mask | more << 16`.
    pub bit: u8,
    /// The fields; a tag has none.
    pub fields: Vec<FieldInfo>,
}

/// A field of a component.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldInfo {
    /// Its name.
    pub name: String,
    /// The array with one element for each entity, unless the program never
    /// uses the field.
    pub global: Option<GlobalId>,
    /// Its type.
    pub kind: Kind,
}

/// The arrays that tell which entities there are. Slot `n` is entity `n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityStore {
    /// Bits 0 to 15 of each slot's components; bit 0 means it is in use.
    pub mask: GlobalId,
    /// Bits 16 to 31, unless the program does without them.
    pub more: Option<GlobalId>,
}

/// What a function is in the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FuncKind {
    /// `fn`
    Function,
    /// `on`
    Handler,
    /// `system`
    System,
}

/// A function of the program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuncDebug {
    /// Its name; for a handler, that of the event.
    pub name: String,
    /// What it is.
    pub kind: FuncKind,
    /// The line with its name.
    pub at: SourceLine,
    /// Its parameters and variables, in the order they are declared.
    pub locals: Vec<LocalInfo>,
}

/// A name inside a function.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalInfo {
    /// The name.
    pub name: String,
    /// What it stands for.
    pub kind: LocalKind,
    /// Whether a declaration begins with it. What follows until the next one that does are
    /// further parts of the same variable, such as `at.y` after `at.x`.
    pub begins: bool,
    /// The first and the last line on which it has its value. Of two of one
    /// name, the later in [`FuncDebug::locals`] hides the other.
    pub lines: (u32, u32),
}

/// What a name inside a function stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocalKind {
    /// A value of its own.
    Value(LocalId, Kind),
    /// A component of the entity whose slot is in `entity`.
    Component {
        /// The local with the slot.
        entity: LocalId,
        /// The one of [`DebugInfo::components`].
        component: u16,
    },
}

/// A system.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemInfo {
    /// Its function, which has its name and place.
    pub func: FuncId,
    /// Whether it only runs while a condition holds.
    pub conditional: bool,
    /// The queries written in it, in source order.
    pub queries: Vec<QueryInfo>,
}

/// A loop over entities.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueryInfo {
    /// The line it starts on.
    pub at: SourceLine,
    /// The components an entity must have, in source order.
    pub with: Vec<QueryPart>,
    /// The components it must not have.
    pub without: Vec<u16>,
}

/// A component a query asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueryPart {
    /// The one of [`DebugInfo::components`].
    pub component: u16,
    /// Whether the query may change it.
    pub mutable: bool,
}
