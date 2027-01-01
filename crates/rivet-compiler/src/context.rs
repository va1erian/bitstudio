//! What the compiler knows about a program while lowering it.

use std::collections::{HashMap, HashSet};

use rivet_mir::score::Score;
use rivet_mir::{FuncId, Global, GlobalId, Table, TableId, Target, Ty};
use rivet_syntax::ast::{Expr, Name, TypeRef, Variable};
use rivet_syntax::{Diagnostic, FileLine, Span};

use crate::computed::{Bound, Chosen};
use crate::figures::Names;
use crate::instruments::Instruments;
use crate::interface::Interfaces;
use crate::limits::numbers;
use crate::listing::Literal;
use crate::nearest::{Guesses, Wanted};
use crate::parts::Parts;
use crate::raster::Raster;
use crate::rows::Row;
use crate::settings::Field;
use crate::structs::{self, Instance, StructInfo, StructTable};
use crate::tables::Size;
use crate::texts::{FAR_TABLES, Texts};
use crate::types::Type;
use crate::unused::Uses;

/// Something went wrong and has been reported.
#[derive(Clone, Copy, Debug)]
pub struct Reported;

pub type Checked<T> = Result<T, Reported>;

/// The event of the prelude that the program's entry calls, once.
pub const START: &str = "start";

/// What a name declared outside functions means.
#[derive(Clone, Copy, Debug)]
pub enum Symbol {
    Const(usize),
    /// A known value, such as an asset.
    Value(Type, Parts<i32>),
    /// A ROM table: element type and length.
    Table(Type, Parts<TableId>, Size),
    /// A global variable: its type, and the length of an array.
    Global(Type, Parts<GlobalId>, Option<Size>),
    /// A global that is a struct or an array of them, by its place among them.
    Instance(usize),
    /// A constant array of structs, by its place among them.
    StructTable(usize),
    Enum(u16),
    Struct(usize),
    Event(usize),
    Function(usize),
    /// A name whose value could not be made, which has been reported: what uses
    /// it is not a second problem.
    Unknown,
}

impl Symbol {
    /// A known value that is one number.
    pub fn number(ty: Type, value: i32) -> Symbol {
        Symbol::Value(ty, Parts::One(value))
    }

    /// A ROM table of such values.
    pub fn table(ty: Type, table: TableId, len: u16) -> Symbol {
        Symbol::Table(ty, Parts::One(table), Size::Count(len))
    }
}

/// A constant, evaluated when first used.
pub struct Constant<'a> {
    pub variable: &'a Variable,
    pub state: ConstState,
}

#[derive(Clone, Copy)]
pub enum ConstState {
    Waiting,
    Evaluating,
    Failed,
    Done(Symbol),
}

pub struct EnumInfo<'a> {
    pub name: &'a str,
    pub members: Vec<&'a str>,
}

/// A field stored in a global: one per entity, or a member of a struct global.
pub struct FieldInfo {
    pub name: String,
    pub ty: Type,
    /// The length of an array, or of the array of structs it belongs to; only fields of
    /// a global have them.
    pub len: Option<Size>,
    pub global: Parts<GlobalId>,
}

pub struct ComponentInfo<'a> {
    pub name: &'a str,
    /// The struct that it is.
    pub strct: usize,
    pub fields: Vec<FieldInfo>,
    /// The bit in the 32-bit component mask; bit 0 means "alive".
    pub bit: u32,
}

pub struct EventInfo {
    pub params: Vec<Type>,
    pub handlers: Vec<FuncId>,
}

pub struct FunctionInfo {
    pub params: Vec<Type>,
    pub ret: Type,
    pub id: FuncId,
}

/// The tables that collect texts, maps, notes and the cells of tile sheets. Values of those types are
/// positions in them, except that those of sounds and songs are numbers where the
/// machine plays them by itself.
pub struct Pools {
    pub text: TableId,
    /// The size of each map and where its blocks are, and the cells of the blocks;
    /// see `maps.rs`.
    pub maps: TableId,
    pub blocks: TableId,
    pub notes: TableId,
    pub cells: TableId,
    pub more_cells: TableId,
    /// The steps of the tracks, a byte each.
    pub steps: TableId,
    /// All tables of the places of blocks, the blocks and the cells.
    pub spill: crate::spill::Spill,
    /// Where the lines of gradients, waves and spotlights are; see `raster.rs`.
    pub rasters: TableId,
    /// The texts that do not fit in `text`; see `texts.rs`.
    pub far_texts: [TableId; FAR_TABLES],
}

/// How many constants may wait for each other, so that hostile input cannot
/// exhaust the stack.
pub const MAX_CONSTANT_CHAIN: u32 = 64;

/// What a value of type `script` runs.
pub struct Script {
    /// A function or an event.
    pub runs: Symbol,
    /// The values it is given, in parts.
    pub with: Vec<(i32, Ty)>,
}

impl Script {
    fn is(&self, symbol: Symbol, with: &[(i32, Ty)]) -> bool {
        let same = match (self.runs, symbol) {
            (Symbol::Function(a), Symbol::Function(b)) | (Symbol::Event(a), Symbol::Event(b)) => {
                a == b
            }
            _ => false,
        };
        same && self.with == with
    }
}

/// A function that makes things.
pub struct KindInfo<'a> {
    pub name: &'a str,
    /// Which of its values, counted without the place, is a turn like that of a mesh.
    pub yaw: Option<usize>,
}

pub struct Context<'a> {
    /// How many constants are being evaluated.
    pub evaluating: u32,
    /// The names that the computed array being worked out gives, and what they are.
    pub bound: Option<Vec<Bound<'a>>>,
    /// The `if`s and `match`es of a computed array that have been lowered, by file and
    /// place.
    pub chosen: HashMap<(u16, u32), Chosen>,
    /// The work that computed arrays have taken, which has a limit.
    pub computed: usize,
    pub target: Target,
    pub entities: u16,
    /// How many tiles letters of their own width can be drawn into.
    pub letter_tiles: u16,
    /// Width and height of the canvas in pixels, if there is one.
    pub canvas: Option<(u16, u16)>,
    /// Names and the file that declares them.
    pub symbols: HashMap<&'a str, (Symbol, u16)>,
    /// The prelude's functions and variables, which are declared after the
    /// program's types and constants have their names.
    pub library: HashSet<&'a str>,
    /// The sounds and songs. While they are made, one that is not declared yet can be told
    /// from a name that means nothing.
    pub sounds: HashSet<&'a str>,
    pub constants: Vec<Constant<'a>>,
    pub enums: Vec<EnumInfo<'a>>,
    pub structs: Vec<StructInfo<'a>>,
    /// The globals that are structs or arrays of them.
    pub instances: Vec<Instance>,
    pub struct_tables: Vec<StructTable>,
    /// Whether there were too many variables, which was reported.
    pub is_full: bool,
    pub components: Vec<ComponentInfo<'a>>,
    pub events: Vec<EventInfo>,
    pub functions: Vec<FunctionInfo>,
    /// What is used as a value of type `script`, which is its place here plus 1.
    pub scripts: Vec<Script>,
    /// The functions with `@place`. A kind is its place here.
    pub kinds: Vec<KindInfo<'a>>,
    /// The names of meshes in levels. A switch is its place here, counted from 1.
    pub switches: Vec<String>,
    /// The names of the movements and parts of figures.
    pub figures: Names,
    /// Whether the file of a level could not be read, so that names may be missing.
    pub lacks_a_level: bool,
    /// Width, height and frame count by `image` value.
    pub images: Vec<(u32, u32, u32)>,
    /// The `tiles` whose names are a cell, as theirs are consecutive.
    pub rows: HashMap<String, Row>,
    pub globals: Vec<Global>,
    pub tables: Vec<Table>,
    pub pools: Pools,
    pub instruments: Instruments<'a>,
    /// The sounds and songs, where the machine plays them by itself.
    pub score: Score,
    pub raster: Raster,
    pub texts: Texts,
    /// For each table that no longer fits, where the declaration is that made it so.
    pub crossed: HashMap<usize, Span>,
    pub problems: &'a mut Vec<Diagnostic>,
    pub guesses: Guesses,
    pub uses: Uses<'a>,
    /// What is marked `@saved`.
    pub saving: crate::saved::Saving,
    /// What the settings came to, by the position of their values.
    pub literals: HashMap<Span, Literal>,
    /// The line of a map or a level whose thing is being read.
    pub placing: Option<FileLine>,
    /// The sources that have versions for other machines.
    pub interfaces: Interfaces,
    /// In a program with tests, what is known of them.
    pub testing: Option<crate::testing::Testing>,
}

impl<'a> Context<'a> {
    pub fn error<T>(&mut self, span: Span, message: impl Into<String>) -> Checked<T> {
        self.problems.push(Diagnostic::new(span, message));
        Err(Reported)
    }

    pub fn error_help<T>(
        &mut self,
        span: Span,
        message: impl Into<String>,
        help: impl Into<String>,
    ) -> Checked<T> {
        self.problems
            .push(Diagnostic::new(span, message).help(help));
        Err(Reported)
    }

    /// A constant within the limits of `field`.
    pub fn number(&mut self, value: &'a Expr, field: &Field) -> Checked<i16> {
        let number = self.eval(value, Type::I16)? as i16;
        if !(field.low..=field.high).contains(&number) {
            let message = format!("this goes from {} to {}", field.low, field.high);
            return self.error(value.span, message);
        }
        self.literals.insert(value.span, Literal::Number(number));
        Ok(number)
    }

    /// The name of a type, for messages.
    pub fn show(&self, ty: Type) -> String {
        match ty {
            Type::Enum(id) => self.enums[usize::from(id)].name.into(),
            Type::Unit | Type::Never => "no value".into(),
            Type::Entity => "Entity".into(),
            Type::Sheet => "tiles".into(),
            other => format!("{other:?}").to_lowercase(),
        }
    }

    pub fn declare(&mut self, name: &'a Name, symbol: Symbol) {
        let text = name.text.as_str();
        let what = match self.symbols.get(text) {
            Some((_, crate::PRELUDE_FILE)) => "part of the language",
            Some(_) => "already declared",
            None if crate::builtins::is_reserved(self.target.kind(), text) => {
                "part of the language"
            }
            None if name.span.file != crate::PRELUDE_FILE && self.library.contains(text) => {
                "part of the language"
            }
            None => {
                self.symbols.insert(text, (symbol, name.span.file));
                return;
            }
        };
        let message = format!("`{text}` is {what}");
        let _ = if text == START {
            let help = "write `on start { .. }` to run something at the beginning";
            self.error_help::<()>(name.span, message, help)
        } else {
            self.error::<()>(name.span, message)
        };
    }

    /// The value of type `script` that runs a function or an event with these values.
    /// Those that do the same are one.
    pub fn script(&mut self, runs: Symbol, with: Vec<(i32, Ty)>) -> i32 {
        let same = |script: &Script| script.is(runs, &with);
        let at = self.scripts.iter().position(same).unwrap_or_else(|| {
            self.scripts.push(Script { runs, with });
            self.scripts.len() - 1
        });
        at as i32 + 1
    }

    /// What `name` was declared as. Who asks uses it.
    pub fn symbol(&self, name: &str) -> Option<Symbol> {
        let (name, (symbol, _)) = self.symbols.get_key_value(name)?;
        self.uses.name(name);
        Some(*symbol)
    }

    /// The struct that a type names, if it does.
    pub fn struct_named(&mut self, name: &Name) -> Option<usize> {
        match self.within(name.span.file, |cx| cx.symbol(&name.text)) {
            Some(Symbol::Struct(id)) => Some(id),
            _ => None,
        }
    }

    /// Resolves a scalar type.
    pub fn scalar(&mut self, name: &Name) -> Checked<Type> {
        if let Some(ty) = Type::named(self.target.kind(), &name.text) {
            return Ok(ty);
        }
        match self.within(name.span.file, |cx| cx.symbol(&name.text)) {
            Some(Symbol::Enum(id)) => Ok(Type::Enum(id)),
            Some(Symbol::Struct(_)) => self.error_help(
                name.span,
                format!("`{}` is a struct, not a single value", name.text),
                "pass its fields, or the index of an array that has it; \
                 for a component, pass the entity and use `entity[Component].field`",
            ),
            _ => {
                let message = format!("there is no type `{}`", name.text);
                self.unknown(&name.text, name.span, Wanted::Enum, message)
            }
        }
    }

    /// Resolves a type and the length of an array.
    pub fn type_ref(&mut self, ty: &'a TypeRef) -> Checked<(Type, Option<Size>)> {
        let scalar = self.scalar(&ty.name)?;
        let Some(len) = &ty.len else {
            return Ok((scalar, None));
        };
        Ok((scalar, Some(self.size(len)?)))
    }

    /// Resolves a type that cannot be an array here.
    pub fn plain_type(&mut self, ty: &'a TypeRef) -> Checked<Type> {
        match self.type_ref(ty)? {
            (scalar, None) => Ok(scalar),
            _ => self.error(ty.name.span, "only constants and globals can be arrays"),
        }
    }

    /// A global variable, or one for each part of its value.
    pub fn add_globals(
        &mut self,
        name: &str,
        ty: Type,
        len: Option<Size>,
        init: Parts<Vec<i32>>,
    ) -> Parts<GlobalId> {
        let len = len.map(Size::count);
        let named = Parts::named(ty, name).zip(init);
        named.map(|(name, init)| self.global(name, ty.mir(), len, init))
    }

    fn global(&mut self, name: String, ty: Ty, len: Option<u16>, init: Vec<i32>) -> GlobalId {
        self.globals.push(Global {
            name,
            ty,
            len,
            init,
        });
        GlobalId((self.globals.len() - 1) as u16)
    }

    pub fn table(&mut self, name: String, ty: Ty, data: Vec<i32>) -> TableId {
        self.tables.push(Table { name, ty, data });
        TableId((self.tables.len() - 1) as u16)
    }

    /// The value of a constant, evaluating it if this is its first use.
    pub fn constant(&mut self, id: usize) -> Checked<Symbol> {
        let variable = self.constants[id].variable;
        match self.constants[id].state {
            ConstState::Done(symbol) => return Ok(symbol),
            ConstState::Failed => return Err(Reported),
            ConstState::Evaluating => {
                let message = format!("`{}` is defined by itself", variable.name.text);
                return self.error(variable.name.span, message);
            }
            ConstState::Waiting => {}
        }
        if self.evaluating == MAX_CONSTANT_CHAIN {
            let message = "too many constants are defined by one another";
            return self.error(variable.name.span, message);
        }
        self.constants[id].state = ConstState::Evaluating;
        self.evaluating += 1;
        let result = self.unbound(|cx| cx.using(&variable.name, |cx| cx.evaluate(variable)));
        self.evaluating -= 1;
        self.constants[id].state = result.map_or(ConstState::Failed, ConstState::Done);
        result
    }

    fn evaluate(&mut self, variable: &'a Variable) -> Checked<Symbol> {
        if let Some(symbol) = structs::constant(self, variable)? {
            return Ok(symbol);
        }
        let (ty, len, data) = self.initial(variable)?;
        let Some(len) = len else {
            return Ok(Symbol::Value(ty, data.map(|data| data[0])));
        };
        self.room_for(numbers(ty), variable.name.span)?;
        let named = Parts::named(ty, &variable.name.text).zip(data);
        let ids = named.map(|(name, data)| self.table(name, ty.mir(), data));
        for id in ids {
            self.filled(id, variable.name.span);
        }
        Ok(Symbol::Table(ty, ids, len))
    }
}
