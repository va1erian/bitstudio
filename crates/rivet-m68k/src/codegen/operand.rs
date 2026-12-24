//! Sizes, and operands an instruction can use without computing anything.

use rivet_mir::{Expr, GlobalId, LocalId, Ty, UnOp};

use super::{Gen, HIGH};

/// The size of an operation on values of a type.
pub(super) fn op_size(ty: Ty) -> char {
    match ty {
        Ty::U8 => 'b',
        Ty::U16 | Ty::I16 => 'w',
        Ty::I32 => 'l',
    }
}

/// The size a value is moved in: 8-bit values travel as words.
pub(super) fn move_size(ty: Ty) -> char {
    match ty {
        Ty::I32 => 'l',
        _ => 'w',
    }
}

/// `(xxx).w` or `(xxx).l` for a RAM address.
pub(super) fn absolute(address: u32) -> String {
    let width = if address >= HIGH { 'w' } else { 'l' };
    format!("(${address:08X}).{width}")
}

/// Where a value can be read from.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Source {
    Constant(i32),
    Register(u8),
    /// A complete operand.
    Memory(String),
}

impl Source {
    pub fn text(&self) -> String {
        match self {
            Source::Constant(value) => format!("#{value}"),
            Source::Register(r) => format!("d{r}"),
            Source::Memory(text) => text.clone(),
        }
    }
}

impl Gen<'_> {
    pub(super) fn register_of(&self, local: LocalId) -> Option<u8> {
        self.registers.locals[self.func.index()][local.index()]
    }

    /// The memory of a scalar, seen at operation size `size`.
    pub(super) fn memory(address: u32, size: char) -> String {
        // An 8-bit scalar is the low byte of its word.
        absolute(address + u32::from(size == 'b'))
    }

    pub(super) fn local_source(&self, local: LocalId, size: char) -> Source {
        match self.register_of(local) {
            Some(r) => Source::Register(r),
            None => {
                let address = self.layout.locals[self.func.index()][local.index()];
                Source::Memory(Self::memory(address, size))
            }
        }
    }

    pub(super) fn global_source(&self, global: GlobalId, size: char) -> Source {
        Source::Memory(Self::memory(self.layout.globals[global.index()], size))
    }

    /// The operand for `array[index]` if nothing has to be computed for it: the
    /// index is a constant or a loop has a pointer to the element.
    pub(super) fn element_at(&self, array: GlobalId, index: &Expr) -> Option<String> {
        let Expr::Const(index, _) = *index else {
            return self.walked(array, index);
        };
        let ty = self.program.globals[array.index()].ty;
        let address = self.layout.globals[array.index()] + index as u32 * ty.bytes();
        Some(absolute(address))
    }

    /// `expr` as an operand of an instruction of size `size`, if it is one.
    pub(super) fn direct(&self, expr: &Expr, size: char) -> Option<Source> {
        match expr {
            Expr::Const(value, _) => Some(Source::Constant(*value)),
            Expr::Local(id) => Some(self.local_source(*id, size)),
            Expr::Global(id) => Some(self.global_source(*id, size)),
            Expr::Elem(id, index) => {
                let ty = self.program.globals[id.index()].ty;
                // A byte element is only a byte.
                if ty == Ty::U8 && size != 'b' {
                    return None;
                }
                self.element_at(*id, index).map(Source::Memory)
            }
            Expr::Table(id, index) => {
                let Expr::Const(index, _) = **index else {
                    return None;
                };
                let data = &self.program.tables[id.index()].data;
                data.get(index as usize).map(|&v| Source::Constant(v))
            }
            Expr::Cast(ty, inner) => {
                // Narrowing to 16 bits reads the low word of a 32-bit value,
                // which is not at the same address; only look through casts
                // that change no bits.
                let from = self.type_of(inner);
                let same = *ty == from
                    || (from.bytes() == 2 && ty.bytes() == 2)
                    || (from == Ty::U8 && ty.bytes() == 2 && size == 'w');
                same.then(|| self.direct(inner, size)).flatten()
            }
            Expr::Unary(UnOp::Neg, inner) => match **inner {
                Expr::Const(value, ty) => Some(Source::Constant(ty.wrap(-i64::from(value)))),
                _ => None,
            },
            _ => None,
        }
    }

    /// The value of `expr` when it is a constant.
    pub(super) fn constant(&self, expr: &Expr) -> Option<i32> {
        match self.direct(expr, op_size(self.type_of(expr)))? {
            Source::Constant(value) => Some(value),
            _ => None,
        }
    }
}
