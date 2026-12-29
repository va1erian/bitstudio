//! The instruction set.
//!
//! Every operand is a slot of one flat `i32` memory: the compiler gives each
//! global, array element, local, parameter and temporary a fixed place in it.
//! Slot 0 receives discarded results and slot 1 holds zero.

use rivet_mir::{CmpOp, HalOp, Ty};

/// The slot that receives discarded results.
pub(crate) const SINK: Slot = Slot(0);
/// The slot that always holds zero.
pub(crate) const ZERO: Slot = Slot(1);

/// A memory slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Slot(pub u32);

impl Slot {
    pub(crate) const fn at(self) -> usize {
        self.0 as usize
    }
}

/// An instruction index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Label(pub u32);

/// An index into the image's array and table descriptors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RegionId(pub u32);

/// An index into the image's messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MessageId(pub u32);

/// The sizes operands are validated against.
#[derive(Clone, Copy)]
pub(crate) struct Limits {
    pub slots: usize,
    pub code: usize,
    pub regions: usize,
    pub messages: usize,
}

/// An operand: how it is stored in a file and what makes it valid.
trait Field: Sized {
    fn pack(self) -> u32;
    fn unpack(raw: u32) -> Option<Self>;
    fn valid(&self, _limits: Limits) -> bool {
        true
    }
}

macro_rules! index_field {
    ($name:ident, $limit:ident) => {
        impl Field for $name {
            fn pack(self) -> u32 {
                self.0
            }
            fn unpack(raw: u32) -> Option<Self> {
                Some($name(raw))
            }
            fn valid(&self, limits: Limits) -> bool {
                (self.0 as usize) < limits.$limit
            }
        }
    };
}

index_field!(Slot, slots);
index_field!(Label, code);
index_field!(RegionId, regions);
index_field!(MessageId, messages);

impl Field for i32 {
    fn pack(self) -> u32 {
        self as u32
    }
    fn unpack(raw: u32) -> Option<Self> {
        Some(raw as i32)
    }
}

macro_rules! enum_field {
    ($name:ident: $($variant:ident)*) => {
        impl Field for $name {
            fn pack(self) -> u32 {
                self as u32
            }
            fn unpack(raw: u32) -> Option<Self> {
                [$($name::$variant),*].get(raw as usize).copied()
            }
        }
    };
}

// The lists follow declaration order, which `op::tests` verifies.
enum_field!(Ty: U8 U16 I16 I32);
enum_field!(CmpOp: Eq Ne Lt Le Gt Ge);
enum_field!(HalOp: EndFrame Sprite SpriteOver SetCell GetCell MapLine Scroll SetColor Fade Stage Pad Voice Log DrawLetter
    Lines Spans Spotlight ClearCanvas CanvasEdge FillCanvas FlipCanvas ShowCanvas CanvasLeft Effect Song Volume
    ReadSave WriteSave Card Letter Transform Mesh Lens Light
    Backdrop Fog Picture Paint Lamp Glow Sides Stick Lack TestTurn TestValue TestFail);

/// The number of operand words an encoded instruction has.
pub(crate) const OPERANDS: usize = 4;

macro_rules! instruction_set {
    ($($code:literal $name:ident { $($field:ident: $kind:ty),* })*) => {
        /// One decoded instruction.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(crate) enum Op {
            $($name { $($field: $kind),* }),*
        }

        impl Op {
            /// The opcode and operand words; unused words are 0.
            pub(crate) fn encode(self) -> (u8, [u32; OPERANDS]) {
                match self {
                    $(Op::$name { $($field),* } => {
                        let mut words = [0; OPERANDS];
                        let used = [$(Field::pack($field)),*];
                        words[..used.len()].copy_from_slice(&used);
                        ($code, words)
                    })*
                }
            }

            /// The inverse of [`Op::encode`].
            pub(crate) fn decode(code: u8, words: [u32; OPERANDS]) -> Option<Op> {
                let mut words = words.into_iter();
                match code {
                    $($code => Some(Op::$name {
                        $($field: <$kind as Field>::unpack(words.next()?)?),*
                    }),)*
                    _ => None,
                }
            }

            /// Whether every operand is within `limits`.
            pub(crate) fn operands_valid(&self, limits: Limits) -> bool {
                match self {
                    $(Op::$name { $($field),* } => true $(&& Field::valid($field, limits))*,)*
                }
            }
        }
    };
}

instruction_set! {
    0 Const { dst: Slot, imm: i32 }
    1 Move { dst: Slot, src: Slot }
    2 Wrap { ty: Ty, dst: Slot, src: Slot }
    3 Neg { ty: Ty, dst: Slot, src: Slot }
    4 Not { ty: Ty, dst: Slot, src: Slot }
    5 IsZero { dst: Slot, src: Slot }
    6 Add { ty: Ty, dst: Slot, a: Slot, b: Slot }
    7 Sub { ty: Ty, dst: Slot, a: Slot, b: Slot }
    8 Mul { ty: Ty, dst: Slot, a: Slot, b: Slot }
    9 Div { ty: Ty, dst: Slot, a: Slot, b: Slot }
    10 Rem { dst: Slot, a: Slot, b: Slot }
    11 And { dst: Slot, a: Slot, b: Slot }
    12 Or { dst: Slot, a: Slot, b: Slot }
    13 Xor { dst: Slot, a: Slot, b: Slot }
    14 Shl { ty: Ty, dst: Slot, a: Slot, b: Slot }
    15 Shr { dst: Slot, a: Slot, b: Slot }
    16 FixMul { dst: Slot, a: Slot, b: Slot }
    17 FixDiv { dst: Slot, a: Slot, b: Slot }
    18 AddImm { ty: Ty, dst: Slot, a: Slot, imm: i32 }
    19 MulImm { ty: Ty, dst: Slot, a: Slot, imm: i32 }
    20 DivImm { ty: Ty, dst: Slot, a: Slot, imm: i32 }
    21 RemImm { dst: Slot, a: Slot, imm: i32 }
    22 AndImm { dst: Slot, a: Slot, imm: i32 }
    23 OrImm { dst: Slot, a: Slot, imm: i32 }
    24 XorImm { dst: Slot, a: Slot, imm: i32 }
    25 ShlImm { ty: Ty, dst: Slot, a: Slot, imm: i32 }
    26 ShrImm { dst: Slot, a: Slot, imm: i32 }
    27 Set { cmp: CmpOp, dst: Slot, a: Slot, b: Slot }
    28 Jump { to: Label }
    29 JEq { a: Slot, b: Slot, to: Label }
    30 JNe { a: Slot, b: Slot, to: Label }
    31 JLt { a: Slot, b: Slot, to: Label }
    32 JLe { a: Slot, b: Slot, to: Label }
    33 JEqImm { a: Slot, imm: i32, to: Label }
    34 JNeImm { a: Slot, imm: i32, to: Label }
    35 JLtImm { a: Slot, imm: i32, to: Label }
    36 JLeImm { a: Slot, imm: i32, to: Label }
    37 JGtImm { a: Slot, imm: i32, to: Label }
    38 JGeImm { a: Slot, imm: i32, to: Label }
    39 Load { dst: Slot, region: RegionId, index: Slot }
    40 Store { region: RegionId, index: Slot, src: Slot }
    41 Call { to: Label, dst: Slot }
    42 Ret { src: Slot }
    43 Hal { op: HalOp, dst: Slot, args: Slot }
    44 Fail { message: MessageId }
}

const _: () = assert!(size_of::<Op>() <= 16);

impl Op {
    /// Where the instruction may jump to, if it can.
    pub(crate) fn label_mut(&mut self) -> Option<&mut Label> {
        match self {
            Op::Jump { to }
            | Op::JEq { to, .. }
            | Op::JNe { to, .. }
            | Op::JLt { to, .. }
            | Op::JLe { to, .. }
            | Op::JEqImm { to, .. }
            | Op::JNeImm { to, .. }
            | Op::JLtImm { to, .. }
            | Op::JLeImm { to, .. }
            | Op::JGtImm { to, .. }
            | Op::JGeImm { to, .. }
            | Op::Call { to, .. } => Some(to),
            _ => None,
        }
    }

    /// Whether execution never continues with the following instruction.
    pub(crate) fn is_terminator(&self) -> bool {
        matches!(self, Op::Jump { .. } | Op::Ret { .. } | Op::Fail { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trips<T: Field + Copy + PartialEq + std::fmt::Debug>(values: &[T]) {
        for (raw, &value) in values.iter().enumerate() {
            assert_eq!(value.pack(), raw as u32);
            assert_eq!(T::unpack(raw as u32), Some(value));
        }
        assert_eq!(T::unpack(values.len() as u32), None);
    }

    #[test]
    fn enum_operands_match_their_declaration_order() {
        use CmpOp::*;
        round_trips(&[Ty::U8, Ty::U16, Ty::I16, Ty::I32]);
        round_trips(&[Eq, Ne, Lt, Le, Gt, Ge]);
        use HalOp as H;
        round_trips(&[
            H::EndFrame,
            H::Sprite,
            H::SpriteOver,
            H::SetCell,
            H::GetCell,
            H::MapLine,
            H::Scroll,
            H::SetColor,
            H::Fade,
            H::Stage,
            H::Pad,
            H::Voice,
            H::Log,
            H::DrawLetter,
            H::Lines,
            H::Spans,
            H::Spotlight,
            H::ClearCanvas,
            H::CanvasEdge,
            H::FillCanvas,
            H::FlipCanvas,
            H::ShowCanvas,
            H::CanvasLeft,
            H::Effect,
            H::Song,
            H::Volume,
            H::ReadSave,
            H::WriteSave,
            H::Card,
            H::Letter,
            H::Transform,
            H::Mesh,
            H::Lens,
            H::Light,
            H::Backdrop,
            H::Fog,
            H::Picture,
            H::Paint,
            H::Lamp,
            H::Glow,
            H::Sides,
            H::Stick,
            H::Lack,
            H::TestTurn,
            H::TestValue,
            H::TestFail,
        ]);
    }
}
