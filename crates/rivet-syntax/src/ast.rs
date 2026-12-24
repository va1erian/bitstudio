//! The syntax tree.

use crate::Span;

/// A name and where it is written.
#[derive(Clone, Debug, PartialEq)]
pub struct Name {
    /// The text.
    pub text: String,
    /// The position.
    pub span: Span,
}

/// The declarations of a file.
#[derive(Clone, Debug, Default)]
pub struct File {
    /// In source order.
    pub items: Vec<Item>,
}

/// A declaration.
#[derive(Clone, Debug)]
pub enum Item {
    /// `const NAME: type = value;`
    Const(Variable),
    /// `resource name: type = value;`
    Resource(Variable),
    /// `resource name { field: type = value, .. }`
    ResourceGroup(Name, Vec<Field>),
    /// `enum Name { A, B }`
    Enum(Name, Vec<Name>),
    /// `component Name { field: type = value, .. }` or `component Name;`
    Component(Name, Vec<Field>),
    /// `event Name(a: type, ..);`
    Event(Name, Vec<Param>),
    /// `fn name(a: type) -> type { .. }`
    Function(Function),
    /// `system name when condition { .. }`
    System(Name, Option<Expr>, Block),
    /// `script name { .. }`
    Script(Name, Block),
    /// `start { .. }`
    Start(Span, Block),
    /// `on Event(a, b) { .. }`
    Handler(Name, Vec<Name>, Block),
    /// `sprite NAME: (w, h) = "path";`
    Sprite(Name, (u32, u32), Name),
    /// `tiles NAME = "path";`
    Tiles(Name, Name),
    /// `stage NAME { TILES, SPRITE, .. }`
    Stage(Name, Vec<Name>),
    /// `map NAME = "path";`
    Map(Name, Name),
    /// `font = "path";`, `font: tiles = "path";` or `font: tiles;`
    Font(Font),
    /// `canvas: (w, h) = [rgb(..), ..];`
    Canvas(Canvas),
    /// `sound NAME { key: value, .. }`
    Sound(Group),
    /// `music NAME { key: value, track { .. } .. }`
    Music(Group),
    /// `instrument NAME { key: value, fm { .. } wave { .. } }`
    Instrument(Group),
}

/// The program's font.
#[derive(Clone, Debug)]
pub struct Font {
    /// Where it is declared.
    pub span: Span,
    /// How many tiles there are to draw letters of their own width into.
    pub tiles: Option<u32>,
    /// Its picture, unless it is the built-in one.
    pub path: Option<Name>,
}

/// The bitmap a program draws into.
#[derive(Clone, Debug)]
pub struct Canvas {
    /// Where it is declared.
    pub span: Span,
    /// Width and height in pixels.
    pub size: (u32, u32),
    /// Its colours.
    pub inks: Vec<Expr>,
}

/// A constant or a resource.
#[derive(Clone, Debug)]
pub struct Variable {
    /// Its name.
    pub name: Name,
    /// Its type.
    pub ty: TypeRef,
    /// Its value.
    pub value: Expr,
}

/// A field of a component or a resource group.
#[derive(Clone, Debug)]
pub struct Field {
    /// Its name.
    pub name: Name,
    /// Its type.
    pub ty: TypeRef,
    /// Its default value.
    pub value: Option<Expr>,
}

/// A parameter.
#[derive(Clone, Debug)]
pub struct Param {
    /// Its name.
    pub name: Name,
    /// Its type.
    pub ty: TypeRef,
}

/// A function.
#[derive(Clone, Debug)]
pub struct Function {
    /// Its name.
    pub name: Name,
    /// Its parameters.
    pub params: Vec<Param>,
    /// Its result type.
    pub ret: Option<TypeRef>,
    /// Its statements.
    pub body: Block,
}

/// `name { key: value, block { .. } .. }`: a sound, a song, an instrument or a
/// part of one.
#[derive(Clone, Debug)]
pub struct Group {
    /// Its name, or the word that begins it.
    pub name: Name,
    /// From the name to the closing brace.
    pub span: Span,
    /// Its settings.
    pub settings: Vec<Setting>,
    /// The blocks inside it.
    pub groups: Vec<Group>,
}

/// A `key: value` of a sound.
#[derive(Clone, Debug)]
pub struct Setting {
    /// The key.
    pub key: Name,
    /// The value: a number, a name or a string.
    pub value: Expr,
}

/// A type as written.
#[derive(Clone, Debug)]
pub struct TypeRef {
    /// The scalar or element type.
    pub name: Name,
    /// The length of an array.
    pub len: Option<Box<Expr>>,
}

/// `{ statements; result }`
#[derive(Clone, Debug)]
pub struct Block {
    /// The statements.
    pub stmts: Vec<Stmt>,
    /// The expression the block evaluates to.
    pub tail: Option<Box<Expr>>,
    /// From brace to brace.
    pub span: Span,
}

/// A statement.
#[derive(Clone, Debug)]
pub struct Stmt {
    /// What it does.
    pub kind: StmtKind,
    /// Where it is.
    pub span: Span,
}

/// What a statement does.
#[derive(Clone, Debug)]
pub enum StmtKind {
    /// `let mut name: type = value;`
    Let {
        /// The variable.
        name: Name,
        /// Whether it may be assigned.
        mutable: bool,
        /// Its type, when written.
        ty: Option<TypeRef>,
        /// Its value.
        value: Expr,
    },
    /// `place = value;` or `place op= value;`
    Assign(Expr, Option<Binary>, Expr),
    /// An expression for its effect.
    Expr(Expr),
    /// `while condition { .. }`
    While(Expr, Block),
    /// `loop { .. }`
    Loop(Block),
    /// `for name in from..to { .. }`
    For {
        /// The counter.
        name: Name,
        /// The first value.
        from: Expr,
        /// The end of the range.
        to: Expr,
        /// Whether `to` is included (`..=`).
        inclusive: bool,
        /// The body.
        body: Block,
    },
    /// `for entity @ (name: mut Component, ..) without Other { .. }`
    Query(Query, Block),
    /// `break;`
    Break,
    /// `continue;`
    Continue,
    /// `return value;`
    Return(Option<Expr>),
    /// `despawn entity;`
    Despawn(Expr),
    /// `emit Event(a, b);`
    Emit(Name, Vec<Expr>),
}

/// The entities a query visits.
#[derive(Clone, Debug)]
pub struct Query {
    /// The name bound to the entity.
    pub entity: Option<Name>,
    /// The components it must have.
    pub with: Vec<Binding>,
    /// The components it must not have.
    pub without: Vec<Name>,
}

/// A component named in a query.
#[derive(Clone, Debug)]
pub struct Binding {
    /// The name bound to it.
    pub name: Option<Name>,
    /// Whether its fields may be assigned.
    pub mutable: bool,
    /// The component.
    pub component: Name,
}

/// An expression.
#[derive(Clone, Debug)]
pub struct Expr {
    /// What it is.
    pub kind: ExprKind,
    /// Where it is.
    pub span: Span,
}

/// What an expression is.
#[derive(Clone, Debug)]
pub enum ExprKind {
    /// A whole number.
    Int(i64),
    /// A fixed-point number, in 1/65536.
    Fix(i32),
    /// `true` or `false`.
    Bool(bool),
    /// A string.
    Str(String),
    /// `none`
    None,
    /// `name`
    Name(String),
    /// `Enum::Name`, or `hal::operation` in the prelude.
    Path(Name, Name),
    /// `-a` or `!a`
    Unary(Unary, Box<Expr>),
    /// `a op b`
    Binary(Binary, Box<Expr>, Box<Expr>),
    /// `a as type`
    Cast(Box<Expr>, TypeRef),
    /// `name(a, ..)`
    Call(Name, Vec<Expr>),
    /// `hal::operation(a, ..)`, in the prelude only.
    PathCall(Name, Name, Vec<Expr>),
    /// `value.name(a, ..)`
    Method(Box<Expr>, Name, Vec<Expr>),
    /// `value.name`
    Field(Box<Expr>, Name),
    /// `value[index]`
    Index(Box<Expr>, Box<Expr>),
    /// `[a, b, c]`
    Array(Vec<Expr>),
    /// `[value; count]`
    Repeat(Box<Expr>, Box<Expr>),
    /// `Component { field: value, .. }`
    Struct(ComponentInit),
    /// `spawn (Component { .. }, Tag)`
    Spawn(Vec<ComponentInit>),
    /// `if condition { .. } else { .. }`
    If(Box<Expr>, Block, Option<Box<Expr>>),
    /// `match value { pattern => result, .. }`
    Match(Box<Expr>, Vec<Arm>),
    /// `{ .. }`
    Block(Block),
}

/// A component with its values.
#[derive(Clone, Debug)]
pub struct ComponentInit {
    /// The component.
    pub component: Name,
    /// The fields that are given.
    pub fields: Vec<(Name, Expr)>,
}

/// An arm of a `match`.
#[derive(Clone, Debug)]
pub struct Arm {
    /// The alternatives; empty for `_`.
    pub patterns: Vec<Pattern>,
    /// The result.
    pub body: Expr,
}

/// A value or a range to match.
#[derive(Clone, Debug)]
pub struct Pattern {
    /// The value, or the first of the range.
    pub from: Expr,
    /// The last of the range.
    pub to: Option<Expr>,
}

/// One-operand operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unary {
    /// `-`
    Neg,
    /// `!`
    Not,
}

/// Two-operand operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binary {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `%`
    Rem,
    /// `&`
    BitAnd,
    /// `|`
    BitOr,
    /// `^`
    BitXor,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `&&`
    And,
    /// `||`
    Or,
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
}
