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
    /// `let NAME: type = value;` or `let mut name: type = value;`
    Let(Variable),
    /// `enum Name { A, B }`
    Enum(Name, Vec<Name>),
    /// `struct Name { field: type = value, .. }` or `struct Name;`
    Struct(Name, Vec<Field>),
    /// `fn name(a: type) -> type { .. }`, or `fn name(a: type);`, or
    /// `@place(always, IMAGE) fn name(x: i16, y: i16, a: type = value) { .. }`
    Function(Function),
    /// `system name if condition { .. }`
    System(Name, Option<Expr>, Block),
    /// `on name(a, b) { .. }`, or `on name { .. }` for one without values
    Handler(Name, Vec<Name>, Block),
    /// `test "what holds" { .. }`, in a file of tests only
    Test(Name, Block),
}

/// The declarations of a sound file.
#[derive(Clone, Debug, Default)]
pub struct SoundFile {
    /// In source order.
    pub items: Vec<SoundItem>,
}

/// A declaration of a sound file.
#[derive(Clone, Debug)]
pub enum SoundItem {
    /// `sound NAME { key: value, .. }`
    Sound(Group),
    /// `music NAME { key: value, track { .. } .. }`
    Music(Group),
    /// `instrument NAME { key: value, fm { .. } wave { .. } }`
    Instrument(Group),
}

/// A constant, or a global variable.
#[derive(Clone, Debug)]
pub struct Variable {
    /// Its name.
    pub name: Name,
    /// Whether it may be assigned; if not, it is a constant.
    pub mutable: bool,
    /// Its type, when written.
    pub ty: Option<TypeRef>,
    /// Its value.
    pub value: Expr,
    /// Whether a saved game keeps it.
    pub saved: Option<Saved>,
}

/// `@saved(low..=high, since 2)` before a variable or a field: a saved game keeps it.
#[derive(Clone, Debug)]
pub struct Saved {
    /// Where the word is.
    pub span: Span,
    /// The least and the most that it can be, when written.
    pub range: Option<Box<(Expr, Expr)>>,
    /// The number of the layout that was the first to have it, when written.
    pub since: Option<Box<Expr>>,
}

/// A field of a struct.
#[derive(Clone, Debug)]
pub struct Field {
    /// Its name.
    pub name: Name,
    /// Its type.
    pub ty: TypeRef,
    /// Its default value.
    pub value: Option<Expr>,
    /// Whether a saved game keeps it, where the struct is a variable.
    pub saved: Option<Saved>,
}

/// A parameter.
#[derive(Clone, Debug)]
pub struct Param {
    /// Its name.
    pub name: Name,
    /// Its type.
    pub ty: TypeRef,
    /// What it is where a level leaves it out; only a function with `@place` has these.
    pub value: Option<Expr>,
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
    /// Its statements. A function without them is an event, whose bodies are
    /// written with `on`.
    pub body: Option<Block>,
    /// How a level uses it, if it has an `@place`.
    pub placed: Option<Placed>,
}

/// `@place(life, IMAGE, frame, x, y)` before a function that a map can name: when
/// what it makes is there, and what an editor shows for it.
#[derive(Clone, Debug)]
pub struct Placed {
    /// `near`, `again` or `always`, when written.
    pub life: Option<Name>,
    /// The picture, its frame, and where it is from the thing's place. At least
    /// the picture is there.
    pub look: Option<Vec<Expr>>,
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
    /// `for name in Enum { .. }`
    Each {
        /// The name of the enum that is visited.
        name: Name,
        /// The enum.
        of: Name,
        /// The body.
        body: Block,
    },
    /// `for (name: Entity, name: mut Component, !Other) { .. }`
    Query(Query, Block),
    /// `break;`
    Break,
    /// `continue;`
    Continue,
    /// `return value;`
    Return(Option<Expr>),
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
    /// `[Name: value, Name | Name: value, _: value]`
    Table(Vec<Entry>),
    /// `[value; count]`
    Repeat(Box<Expr>, Box<Expr>),
    /// `[for name in from..to { element }]`
    Computed(Box<Computed>),
    /// `Name { field: value, .. }`
    Struct(StructInit),
    /// `if condition { .. } else { .. }`
    If(Box<Expr>, Block, Option<Box<Expr>>),
    /// `match value { pattern => result, .. }`
    Match(Box<Expr>, Vec<Arm>),
    /// `{ .. }`
    Block(Block),
    /// What could be read to its end but was refused, which is reported. A tree
    /// with it is not lowered to anything.
    Broken,
}

/// An array whose elements are a formula of their index.
#[derive(Clone, Debug)]
pub struct Computed {
    /// The name that is each number of the range in turn.
    pub name: Name,
    /// The first value.
    pub from: Expr,
    /// The end of the range.
    pub to: Expr,
    /// Whether `to` is included (`..=`).
    pub inclusive: bool,
    /// What gives an element: its last expression, after any `let`s.
    pub body: Block,
}

/// A value of a table that has one for each name of an enum.
#[derive(Clone, Debug)]
pub struct Entry {
    /// The names it is for; empty for `_`.
    pub names: Vec<Name>,
    /// The value.
    pub value: Expr,
    /// Where the names are.
    pub span: Span,
}

/// A struct with the values of some fields.
#[derive(Clone, Debug)]
pub struct StructInit {
    /// The struct.
    pub name: Name,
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
