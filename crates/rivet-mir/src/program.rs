//! The node types of the MIR.

use crate::assets::Assets;
use crate::{Kind, Target};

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
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SourceLine {
    /// Index into [`Program::files`].
    pub file: u16,
    /// 1-based line number.
    pub line: u32,
}

/// The hardware operations a backend implements. `docs/architecture.md`
/// ("The HAL") is the specification; argument types are given here in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HalOp {
    /// `() -> U16`: ends the frame. Presents everything written since the last
    /// call at the next vertical blank, samples the pads, empties the sprite
    /// list, and returns how many blanks passed since the previous call (>= 1).
    EndFrame,
    /// `(image U8, frame U8, x I16, y I16, flags U8)`: adds a sprite to the
    /// frame. Earlier sprites are drawn on top. Flags: 1 flips x, 2 flips y.
    Sprite,
    /// `(layer U8, x U16, y U16, cell U16)`: writes a playfield cell; `x`
    /// wraps at 64 and `y` at 32. Layer 0 is the back, 1 the front.
    SetCell,
    /// `(layer U8, x U16, y U16) -> U16`: reads a cell back.
    GetCell,
    /// `(layer U8, x I16, y I16)`: the map pixel shown at the screen's corner.
    Scroll,
    /// `(index U8, color U16)`: sets palette entry 0..=63, native encoding.
    /// Entry 0 is the backdrop.
    SetColor,
    /// `(level U8)`: picture brightness, 0 (black) to 15 (full).
    Fade,
    /// `(stage U8)`: puts the tiles and colours of a stage in video memory, with
    /// the picture off while they are copied. Takes some frames.
    Stage,
    /// `(player U8) -> U16`: buttons held, sampled once a frame and handed over by
    /// `EndFrame`: up 1, down 2, left 4, right 8, A 16, B 32, C 64, Start 128. On
    /// the consoles a button also counts as held for one turn if it was down only
    /// between two `EndFrame`s, and one that was let go and pressed again between
    /// them counts as up for a turn first.
    Pad,
    /// `(voice U8, instrument U8, pitch U16, volume U8)`: plays a voice (0..=5).
    /// The first volume above 0 strikes a note with an instrument of
    /// [`Assets`]; later ones change its pitch and volume, and not the
    /// instrument. Volume 0 lets the note go, and the other arguments then mean
    /// nothing. Pitch: MIDI note times 16. Volume: up to 15. Not on machines
    /// where [`Target::plays_scores`].
    Voice,
    /// `(value I32)`: prints to the developer console on PC and PlayStation; nothing
    /// elsewhere.
    Log,
    /// `(tile U16, letter U8, x I16)`: draws a letter into a tile of
    /// [`Lettering`](crate::assets::Lettering), `x` pixels (-7..=7) from its
    /// left edge. Pixels left of the letter stay; those right of it become
    /// the font's paper.
    DrawLetter,
    /// `(channel U8, y U16, count U16, from U16, add I16)`: gives `count` lines
    /// of the picture, from line `y` on, values of their own: those of
    /// [`Assets::lines`](crate::assets::Assets::lines) from `from` on, plus
    /// `add`. Channel 0 is the backdrop's colour, 1 the x of the back layer's
    /// scroll and 2 that of the front one's. A frame that writes to a channel
    /// writes all its lines; later ones win.
    Lines,
    /// `()`: empties the [`Canvas`](crate::assets::Canvas): colour 0 everywhere.
    ClearCanvas,
    /// `(x0 I16, y0 I16, x1 I16, y1 I16)`: a side of the shape to fill next. One
    /// that goes down bounds it on the right, one that goes up on the left. Both
    /// `y` are from 0 to the height of the canvas; `x` may lie beside it.
    CanvasEdge,
    /// `(color U8)`: fills the shape whose sides were given since the last one
    /// with an entry (0..=15) of the canvas's palette.
    FillCanvas,
    /// `(bits U8)`: in the shape whose sides were given, exclusive-ors the palette
    /// entry of each pixel with these bits (0..=15).
    FlipCanvas,
    /// `(layer U8, x U16, y U16)`: sends the canvas to video memory, and once it
    /// is there shows it, with its corner in a cell of a playfield.
    ShowCanvas,
    /// `() -> U16`: 0 once the picture of the last `ShowCanvas` is on its way
    /// to the screen: it shows from the next `EndFrame` on.
    CanvasLeft,
    /// `(sound U16)`: plays one of the effects of
    /// [`Score`](crate::score::Score), counted from 1, beside the song; 0 is
    /// silence. Only where [`Target::plays_scores`].
    Effect,
    /// `(music U16)`: ends the song, if there is one, and starts another of
    /// [`Score`](crate::score::Score), counted from 1; 0 starts none. Only where
    /// [`Target::plays_scores`].
    Song,
    /// `(at U16) -> U16`: a byte of the memory that outlasts the program, of
    /// [`SAVE_BYTES`](crate::SAVE_BYTES) bytes. `at` wraps at its end.
    ReadSave,
    /// `(at U16, value U8)`: writes a byte of that memory.
    WriteSave,
    /// `(code U8, x I16, y I16)`: adds a letter of
    /// [`Space::glyphs`](crate::space::Space::glyphs) to the frame, 8x8 pixels with its corner at `x`, `y`, over everything and over the letters added
    /// before it. This and all below is only in 3D projects.
    Letter,
    /// `(nine I16, x I32, y I32, z I32)`: the turn and place of the meshes that follow, as
    /// the camera sees them: `x` to the right, `y` down and `z` away. The turn is what a
    /// mesh's own `x`, `y` and `z` add to each of those, row by row, with 4096 for 1;
    /// the place is in 16.16 fixed point.
    Transform,
    /// `(mesh U16, tint U16)`: adds a mesh of
    /// [`Space::meshes`](crate::space::Space::meshes) to the frame, its colours times
    /// the tint. Faces that look away are left out, and so are those with a corner that
    /// is not between `Lens` / 512 and 256 units away. The others are drawn from the farthest to the nearest, by the mean depth of their
    /// corners in steps of a quarter of a unit; of those in one step, the last is
    /// drawn first.
    Mesh,
    /// `(distance U16)`: how far away the picture is for the camera, in pixels: the
    /// larger, the narrower is what it sees. 1..=1024, and 256 at first.
    Lens,
    /// `(x I16, y I16, z I16, light U16, shade U16)`: where light comes from, as the
    /// camera sees it and with 4096 for a length of 1, its colour, and that of what is
    /// in the shade. A face gets the shade and as much of the light as it looks there.
    /// All white shade and no light at first.
    Light,
}

/// The arguments of [`HalOp::Transform`].
const TRANSFORM: [Ty; HalOp::MOST_PARAMS] = {
    let mut types = [Ty::I16; HalOp::MOST_PARAMS];
    let mut place = 9;
    while place < types.len() {
        types[place] = Ty::I32;
        place += 1;
    }
    types
};

impl HalOp {
    /// The most arguments that an operation has.
    pub const MOST_PARAMS: usize = 12;

    /// The type of the result, if there is one.
    pub const fn result(self) -> Option<Ty> {
        match self {
            HalOp::EndFrame | HalOp::GetCell | HalOp::Pad | HalOp::CanvasLeft | HalOp::ReadSave => {
                Some(Ty::U16)
            }
            _ => None,
        }
    }

    /// The argument types.
    pub const fn params(self) -> &'static [Ty] {
        match self {
            HalOp::EndFrame | HalOp::ClearCanvas | HalOp::CanvasLeft => &[],
            HalOp::Sprite => &[Ty::U8, Ty::U8, Ty::I16, Ty::I16, Ty::U8],
            HalOp::SetCell => &[Ty::U8, Ty::U16, Ty::U16, Ty::U16],
            HalOp::GetCell => &[Ty::U8, Ty::U16, Ty::U16],
            HalOp::Scroll => &[Ty::U8, Ty::I16, Ty::I16],
            HalOp::SetColor => &[Ty::U8, Ty::U16],
            HalOp::Fade | HalOp::Stage | HalOp::Pad => &[Ty::U8],
            HalOp::FillCanvas | HalOp::FlipCanvas => &[Ty::U8],
            HalOp::Voice => &[Ty::U8, Ty::U8, Ty::U16, Ty::U8],
            HalOp::Effect | HalOp::Song | HalOp::ReadSave => &[Ty::U16],
            HalOp::WriteSave => &[Ty::U16, Ty::U8],
            HalOp::Log => &[Ty::I32],
            HalOp::Letter => &[Ty::U8, Ty::I16, Ty::I16],
            HalOp::DrawLetter => &[Ty::U16, Ty::U8, Ty::I16],
            HalOp::Lines => &[Ty::U8, Ty::U16, Ty::U16, Ty::U16, Ty::I16],
            HalOp::CanvasEdge => &[Ty::I16, Ty::I16, Ty::I16, Ty::I16],
            HalOp::ShowCanvas => &[Ty::U8, Ty::U16, Ty::U16],
            HalOp::Transform => &TRANSFORM,
            HalOp::Mesh => &[Ty::U16, Ty::U16],
            HalOp::Lens => &[Ty::U16],
            HalOp::Light => &[Ty::I16, Ty::I16, Ty::I16, Ty::U16, Ty::U16],
        }
    }

    /// Whether the machine has this operation.
    pub const fn is_on(self, target: Target) -> bool {
        let flat = matches!(target.kind(), Kind::Flat);
        match self {
            HalOp::EndFrame | HalOp::Pad | HalOp::Log => true,
            HalOp::Letter | HalOp::Transform | HalOp::Mesh | HalOp::Lens | HalOp::Light => !flat,
            HalOp::Voice => flat && !target.plays_scores(),
            HalOp::Effect | HalOp::Song => flat && target.plays_scores(),
            _ => flat,
        }
    }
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
    /// The elements; never empty, and at most 32 KiB in total.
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
