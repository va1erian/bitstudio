//! The node types of the MIR.

use crate::assets::Assets;
use crate::{HalOp, Target};
use serde::{Deserialize, Serialize};

/// The type of a scalar. A value is always within its type's range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ty {
    /// 0..=255; also booleans (0 or 1), enums and entity numbers.
    U8,
    /// 0..=65535.
    U16,
    /// -32768..=32767.
    I16,
    /// 32-bit two's complement; also 16.16 fixed point.
    I32,
}

impl Ty {
    /// Whether the type has a sign.
    pub const fn signed(self) -> bool {
        matches!(self, Ty::I16 | Ty::I32)
    }

    /// The size in bytes.
    pub const fn bytes(self) -> u32 {
        match self {
            Ty::U8 => 1,
            Ty::U16 | Ty::I16 => 2,
            Ty::I32 => 4,
        }
    }

    /// Wraps `value` into the type's range (two's complement).
    pub const fn wrap(self, value: i64) -> i32 {
        match self {
            Ty::U8 => value as u8 as i32,
            Ty::U16 => value as u16 as i32,
            Ty::I16 => value as i16 as i32,
            Ty::I32 => value as i32,
        }
    }
}

macro_rules! id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub struct $name(pub u16);

        impl $name {
            /// The position in the owning vector.
            pub const fn index(self) -> usize {
                self.0 as usize
            }
        }
    };
}

id!(
    /// A [`Func::locals`] entry.
    LocalId
);
id!(
    /// A [`Program::globals`] entry.
    GlobalId
);
id!(
    /// A [`Program::tables`] entry.
    TableId
);
id!(
    /// A [`Program::funcs`] entry.
    FuncId
);

/// One-operand operators. The result has the operand's type, except that
/// [`UnOp::IsZero`] yields a `U8`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    /// Two's complement negation, wrapping.
    Neg,
    /// Bitwise complement.
    Not,
    /// 1 when the operand is 0, else 0: logical not.
    IsZero,
}

/// Two-operand arithmetic. Results wrap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    /// Addition.
    Add,
    /// Subtraction.
    Sub,
    /// The low bits of the product.
    Mul,
    /// Division truncating towards zero; 0 when the divisor is 0.
    Div,
    /// The remainder, with the dividend's sign; 0 when the divisor is 0.
    Rem,
    /// Bitwise and.
    And,
    /// Bitwise or.
    Or,
    /// Bitwise exclusive or.
    Xor,
    /// Left shift. The count is a `U16` below the type's width.
    Shl,
    /// Right shift, arithmetic for signed types. Count as for `Shl`.
    Shr,
    /// `(a * b) >> 16` over the exact 64-bit product, rounding down. `I32` only.
    FixMul,
    /// `(a << 16) / b` over 64 bits, truncating towards zero, then wrapped;
    /// 0 when `b` is 0. `I32` only.
    FixDiv,
}

/// Comparisons; the result is a `U8` holding 0 or 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CmpOp {
    /// Equal.
    Eq,
    /// Not equal.
    Ne,
    /// Less than.
    Lt,
    /// Less than or equal.
    Le,
    /// Greater than.
    Gt,
    /// Greater than or equal.
    Ge,
}

/// Short-circuit logic over `U8` truth values (0 or 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogicOp {
    /// Both.
    And,
    /// Either.
    Or,
}

/// An expression. Expressions are pure: they contain no calls and no
/// hardware access, so a backend may evaluate operands in any order.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    /// A constant already in range for its type.
    Const(i32, Ty),
    /// A local variable or parameter.
    Local(LocalId),
    /// A scalar global.
    Global(GlobalId),
    /// An element of a global array. The index is a `U16`, in range in a
    /// correct program (the PC target checks it).
    Elem(GlobalId, Box<Expr>),
    /// An element of a constant table in ROM; index as for `Elem`.
    Table(TableId, Box<Expr>),
    /// A one-operand operator.
    Unary(UnOp, Box<Expr>),
    /// Arithmetic on two operands of the given type (shift counts are `U16`).
    Binary(BinOp, Ty, Box<Expr>, Box<Expr>),
    /// A comparison of two operands of the given type.
    Compare(CmpOp, Ty, Box<Expr>, Box<Expr>),
    /// Short-circuit logic.
    Logic(LogicOp, Box<Expr>, Box<Expr>),
    /// Converts to another integer type by wrapping.
    Cast(Ty, Box<Expr>),
}

/// A statement.
#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    /// Source position of the statements that follow, for diagnostics.
    Line(SourceLine),
    /// Writes a local. The value has the local's type.
    SetLocal(LocalId, Expr),
    /// Writes a scalar global.
    SetGlobal(GlobalId, Expr),
    /// Writes an array element: array, index (`U16`), value.
    SetElem(GlobalId, Expr, Expr),
    /// Calls a function; the result may be stored in a local.
    Call(Option<LocalId>, FuncId, Vec<Expr>),
    /// Runs a hardware operation; the result may be stored in a local.
    Hal(Option<LocalId>, HalOp, Vec<Expr>),
    /// Two-way branch on a `U8` truth value.
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    /// `for (; cond; step) body`: `Continue` runs `step` then tests `cond`.
    /// No condition means forever.
    Loop {
        /// Tested before each iteration.
        cond: Option<Expr>,
        /// The loop body.
        body: Vec<Stmt>,
        /// Runs after the body and after `Continue`.
        step: Vec<Stmt>,
    },
    /// Leaves the innermost loop.
    Break,
    /// Starts the innermost loop's next iteration.
    Continue,
    /// Returns from the function.
    Return(Option<Expr>),
    /// Stops the program with this message, for a mistake that only the PC
    /// looks for: nothing else is lowered with it.
    Fail(String),
}

/// A position in the program's source files.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceLine {
    /// Index into [`Program::files`].
    pub file: u16,
    /// 1-based line number.
    pub line: u32,
}

/// A static variable in work RAM.
#[derive(Clone, Debug, PartialEq)]
pub struct Global {
    /// A unique name, for listings.
    pub name: String,
    /// The scalar or element type.
    pub ty: Ty,
    /// The number of elements; `None` for a scalar.
    pub len: Option<u16>,
    /// Initial values; missing ones are 0.
    pub init: Vec<i32>,
}

/// A constant array in ROM.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// A unique name, for listings.
    pub name: String,
    /// The element type.
    pub ty: Ty,
    /// The elements; never empty, and at most 32 KiB in total, or 65,535 in a 3D project.
    pub data: Vec<i32>,
}

/// A function. Functions never recurse, directly or indirectly, so a backend
/// may give parameters and locals fixed addresses.
#[derive(Clone, Debug, PartialEq)]
pub struct Func {
    /// A unique name, for listings.
    pub name: String,
    /// The first `params` locals are the parameters.
    pub params: u16,
    /// The type of every local. A local is written before it is read.
    pub locals: Vec<Ty>,
    /// The result type.
    pub ret: Option<Ty>,
    /// The statements; a function with a result returns on every path.
    pub body: Vec<Stmt>,
}

/// A whole program for one target.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    /// The machine it was lowered for.
    pub target: Target,
    /// The game's title (ROM headers, window titles).
    pub title: String,
    /// Source file names, for [`SourceLine`].
    pub files: Vec<String>,
    /// Work RAM variables.
    pub globals: Vec<Global>,
    /// ROM tables.
    pub tables: Vec<Table>,
    /// Functions; callees may come after callers.
    pub funcs: Vec<Func>,
    /// Called once the machine is set up. Takes nothing, never returns.
    pub entry: FuncId,
    /// Called with the number of vertical blanks so far, once in or soon after each,
    /// wherever the rest of the program is; only where [`Target::calls_at_blanks`].
    /// It takes one `U16` and returns nothing. What it shares with the rest of the
    /// program, functions too, the rest may only use while this would do nothing.
    pub at_blank: Option<FuncId>,
    /// Graphics and instruments in the target's native formats.
    pub assets: Assets,
}

impl Program {
    /// An operation of the program that its machine does not have, if any. The
    /// front end never makes such a program.
    pub fn foreign_operation(&self) -> Option<HalOp> {
        self.find_operation(|op| !op.is_on(self.target))
    }

    /// Whether the program uses the memory that outlasts it. Others need none.
    pub fn saves(&self) -> bool {
        let found = self.find_operation(|op| matches!(op, HalOp::ReadSave | HalOp::WriteSave));
        found.is_some()
    }

    /// Whether the program shows lines of maps.
    pub fn draws_maps(&self) -> bool {
        self.find_operation(|op| op == HalOp::MapLine).is_some()
    }

    /// Whether the program has sprites in front of the cells that are over the others.
    pub fn draws_over(&self) -> bool {
        self.find_operation(|op| op == HalOp::SpriteOver).is_some()
    }

    /// Whether the program gives lines a colour or a scroll of their own.
    pub fn sets_lines(&self) -> bool {
        self.find_operation(|op| op == HalOp::Lines).is_some()
    }

    /// Whether the program shows a part of the picture and hides the rest.
    pub fn has_spotlight(&self) -> bool {
        self.find_operation(|op| matches!(op, HalOp::Spans | HalOp::Spotlight))
            .is_some()
    }

    /// The first operation that is `wanted`.
    fn find_operation(&self, wanted: impl Fn(HalOp) -> bool) -> Option<HalOp> {
        fn find(body: &[Stmt], wanted: &impl Fn(HalOp) -> bool) -> Option<HalOp> {
            body.iter().find_map(|stmt| match stmt {
                Stmt::Hal(_, op, _) => wanted(*op).then_some(*op),
                Stmt::If(_, then, other) => find(then, wanted).or_else(|| find(other, wanted)),
                Stmt::Loop { body, step, .. } => find(body, wanted).or_else(|| find(step, wanted)),
                _ => None,
            })
        }
        let mut bodies = self.funcs.iter().map(|func| &func.body);
        bodies.find_map(|body| find(body, &wanted))
    }

    /// The type an expression in `func` evaluates to.
    pub fn type_of(&self, func: &Func, expr: &Expr) -> Ty {
        match expr {
            Expr::Const(_, ty) | Expr::Binary(_, ty, _, _) | Expr::Cast(ty, _) => *ty,
            Expr::Local(id) => func.locals[id.index()],
            Expr::Global(id) | Expr::Elem(id, _) => self.globals[id.index()].ty,
            Expr::Table(id, _) => self.tables[id.index()].ty,
            Expr::Unary(UnOp::IsZero, _) | Expr::Compare(..) | Expr::Logic(..) => Ty::U8,
            Expr::Unary(_, operand) => self.type_of(func, operand),
        }
    }
}
