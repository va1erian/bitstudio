//! What the compiler knows about a program while lowering it.

use std::collections::{HashMap, HashSet};

use rivet_mir::score::Score;
use rivet_mir::{FuncId, Global, GlobalId, Table, TableId, Target, Ty};
use rivet_syntax::ast::{Expr, ExprKind, Name, TypeRef, Variable};
use rivet_syntax::{Diagnostic, Span};

use crate::figures::Names;
use crate::instruments::Instruments;
use crate::listing::Literal;
use crate::parts::Parts;
use crate::raster::Raster;
use crate::settings::Field;
use crate::structs::StructInfo;
use crate::texts::{FAR_TABLES, Texts};
use crate::types::Type;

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
    Table(Type, Parts<TableId>, u16),
    /// A global variable: its type, and the length of an array.
    Global(Type, Parts<GlobalId>, Option<u16>),
    /// A global whose value is a struct, by its place among them.
    Instance(usize),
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
        Symbol::Table(ty, Parts::One(table), len)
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
pub struct FieldInfo<'a> {
    pub name: &'a str,
    pub ty: Type,
    /// The length of an array; only fields of a global have them.
    pub len: Option<u16>,
    pub default: Parts<i32>,
    pub global: Parts<GlobalId>,
}

pub struct ComponentInfo<'a> {
    pub name: &'a str,
    /// The struct that it is.
    pub strct: usize,
    pub fields: Vec<FieldInfo<'a>>,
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
    /// Where the lines of gradients and waves are; see `raster.rs`.
    pub rasters: TableId,
    /// The texts that do not fit in `text`; see `texts.rs`.
    pub far_texts: [TableId; FAR_TABLES],
}

/// How many constants may wait for each other, so that hostile input cannot
/// exhaust the stack.
const MAX_CONSTANT_CHAIN: u32 = 64;

/// A function that makes things.
pub struct KindInfo<'a> {
    pub name: &'a str,
    /// Which of its values, counted without the place, is a turn like that of a mesh.
    pub yaw: Option<usize>,
}

pub struct Context<'a> {
    /// How many constants are being evaluated.
    pub evaluating: u32,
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
    pub constants: Vec<Constant<'a>>,
    pub enums: Vec<EnumInfo<'a>>,
    pub structs: Vec<StructInfo<'a>>,
    /// The fields of the globals that are structs.
    pub instances: Vec<Vec<FieldInfo<'a>>>,
    pub components: Vec<ComponentInfo<'a>>,
    pub events: Vec<EventInfo>,
    pub functions: Vec<FunctionInfo>,
    /// The functions and events whose names are used as values. A `script` is
    /// its place here plus 1.
    pub scripts: Vec<Symbol>,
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
    /// What the settings came to, by the position of their values.
    pub literals: HashMap<Span, Literal>,
}

impl<'a> Context<'a> {
    pub fn error<T>(&mut self, span: Span, message: impl Into<String>) -> Checked<T> {
        self.problems.push(Diagnostic::new(span, message));
        Err(Reported)
    }

    /// Reports a name that is not declared: with `message`, or that only the other kind
    /// of project has it.
    pub fn unknown<T>(&mut self, name: &str, span: Span, message: String) -> Checked<T> {
        let missing = crate::space::missing(self.target.kind(), "", name);
        self.error(span, missing.unwrap_or(message))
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

    /// The value of type `script` that stands for a function or an event.
    pub fn script(&mut self, symbol: Symbol) -> i32 {
        let same = |other: &Symbol| match (*other, symbol) {
            (Symbol::Function(a), Symbol::Function(b)) | (Symbol::Event(a), Symbol::Event(b)) => {
                a == b
            }
            _ => false,
        };
        let at = self.scripts.iter().position(same).unwrap_or_else(|| {
            self.scripts.push(symbol);
            self.scripts.len() - 1
        });
        at as i32 + 1
    }

    /// What `name` was declared as.
    pub fn symbol(&self, name: &str) -> Option<Symbol> {
        self.symbols.get(name).map(|(symbol, _)| *symbol)
    }

    /// Resolves a scalar type.
    pub fn scalar(&mut self, name: &Name) -> Checked<Type> {
        if let Some(ty) = Type::named(self.target.kind(), &name.text) {
            return Ok(ty);
        }
        match self.symbol(&name.text) {
            Some(Symbol::Enum(id)) => Ok(Type::Enum(id)),
            Some(Symbol::Struct(_)) => self.error_help(
                name.span,
                format!("`{}` can only be a component or a global", name.text),
                "for a component, pass the entity and use `entity[Component].field`",
            ),
            _ => self.error(name.span, format!("there is no type `{}`", name.text)),
        }
    }

    /// Resolves a type and the length of an array.
    pub fn type_ref(&mut self, ty: &'a TypeRef) -> Checked<(Type, Option<u16>)> {
        let scalar = self.scalar(&ty.name)?;
        let Some(len) = &ty.len else {
            return Ok((scalar, None));
        };
        let value = self.eval(len, Type::U16)?;
        if value == 0 || value > 0x4000 {
            return self.error(len.span, "an array has between 1 and 16384 elements");
        }
        Ok((scalar, Some(value as u16)))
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
        len: Option<u16>,
        init: Parts<Vec<i32>>,
    ) -> Parts<GlobalId> {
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
        let result = self.evaluate(variable);
        self.evaluating -= 1;
        self.constants[id].state = result.map_or(ConstState::Failed, ConstState::Done);
        result
    }

    fn evaluate(&mut self, variable: &'a Variable) -> Checked<Symbol> {
        if let ExprKind::Struct(init) = &variable.value.kind {
            let name = &variable.name.text;
            let help = format!("write `let mut {name} = {} {{}};`", init.name.text);
            let message = "a global that is a struct must be `let mut`";
            return self.error_help(variable.name.span, message, help);
        }
        let (ty, len, data) = self.initial(variable)?;
        let Some(len) = len else {
            return Ok(Symbol::Value(ty, data.map(|data| data[0])));
        };
        let named = Parts::named(ty, &variable.name.text).zip(data);
        let ids = named.map(|(name, data)| self.table(name, ty.mir(), data));
        for id in ids {
            self.filled(id, variable.name.span);
        }
        Ok(Symbol::Table(ty, ids, len))
    }

    /// Evaluates the elements of an array of constants.
    pub fn eval_array(&mut self, value: &'a Expr, ty: Type, len: u16) -> Checked<Parts<Vec<i32>>> {
        match &value.kind {
            ExprKind::Array(items) if items.len() == usize::from(len) => {
                let mut found = Parts::of(ty, Vec::new);
                for item in items {
                    let parts = self.eval_parts(item, ty)?;
                    found = found.zip(parts).map(|(mut all, part)| {
                        all.push(part);
                        all
                    });
                }
                Ok(found)
            }
            ExprKind::Array(items) => self.error(
                value.span,
                format!("expected {len} elements, found {}", items.len()),
            ),
            ExprKind::Repeat(item, count) => {
                if self.eval(count, Type::U16)? != i32::from(len) {
                    return self.error(count.span, format!("the array has {len} elements"));
                }
                let item = self.eval_parts(item, ty)?;
                Ok(item.map(|part| vec![part; usize::from(len)]))
            }
            _ => self.error(value.span, "expected the array's elements in `[ ]`"),
        }
    }
}
