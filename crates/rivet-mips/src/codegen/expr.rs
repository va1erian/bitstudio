//! Expressions.

use rivet_mir::{Expr, GlobalId, Ty, UnOp};

use super::frame::{Home, on_stack};
use super::{Gen, Need};
use crate::inst::Part;
use crate::{Immediate, Inst, Memory, Reg, Shift, ThreeReg, Value};

/// How a value of this type is loaded.
const fn load(ty: Ty) -> Memory {
    match ty {
        Ty::U8 => Memory::Lbu,
        Ty::U16 => Memory::Lhu,
        Ty::I16 => Memory::Lh,
        Ty::I32 => Memory::Lw,
    }
}

/// Whether every value of `from` is one of `to`.
const fn holds(to: Ty, from: Ty) -> bool {
    matches!(
        (from, to),
        (Ty::U8, _) | (_, Ty::I32) | (Ty::U16, Ty::U16) | (Ty::I16, Ty::I16)
    )
}

/// Which element of an array.
#[derive(Clone, Copy, Debug)]
pub enum Index {
    /// This one; a single variable is its own first.
    Number(i32),
    /// The one with the number in this register.
    Register(Reg),
}

/// Whether an expression takes no more than the register it ends in.
fn is_leaf(expr: &Expr) -> bool {
    matches!(expr, Expr::Const(..) | Expr::Local(_) | Expr::Global(_))
}

impl Gen<'_> {
    /// The register that has the value of `expr`: that of a local, or one to
    /// [`Gen::release`]. Needs two that are free, or one for a leaf.
    pub(super) fn value(&mut self, expr: &Expr, need: Need) -> Reg {
        self.compute(expr, need, None)
    }

    /// Computes `expr` into `to`, which the expression may read: it is written last.
    pub(super) fn value_into(&mut self, expr: &Expr, need: Need, to: Reg) {
        self.compute(expr, need, Some(to));
    }

    /// Computes two values. If there might not be enough registers for the second one
    /// beside the first, that waits on the stack.
    pub(super) fn pair(&mut self, a: (&Expr, Need), b: (&Expr, Need)) -> (Reg, Reg) {
        if is_leaf(a.0) && !is_leaf(b.0) {
            let (second, first) = self.pair(b, a);
            return (first, second);
        }
        let first = self.value(a.0, a.1);
        let is_temporary = Reg::TEMPS.contains(&first);
        if !is_temporary || is_leaf(b.0) || self.free.count_ones() >= 2 {
            return (first, self.value(b.0, b.1));
        }
        let at = self.frame.spill();
        self.emit(on_stack(Memory::Sw, first, at));
        self.release(first);
        let second = self.value(b.0, b.1);
        let first = self.take();
        self.emit(on_stack(Memory::Lw, first, at));
        self.frame.unspill();
        (first, second)
    }

    /// The register for a result, once those of its operands are released.
    pub(super) fn target(&mut self, to: Option<Reg>) -> Reg {
        to.unwrap_or_else(|| self.take())
    }

    /// `from` as a result.
    pub(super) fn copied(&mut self, from: Reg, to: Option<Reg>) -> Reg {
        match to {
            Some(to) if to != from => self.emit(Inst::copy(to, from)),
            _ => return from,
        }
        to.unwrap_or(from)
    }

    pub(super) fn compute(&mut self, expr: &Expr, need: Need, to: Option<Reg>) -> Reg {
        match expr {
            Expr::Const(value, _) => self.constant(*value, to),
            Expr::Local(id) => match self.frame.home(*id) {
                Home::Register(reg) => self.copied(reg, to),
                Home::Stack(at) => {
                    let to = self.target(to);
                    self.emit(on_stack(Memory::Lw, to, at));
                    to
                }
            },
            Expr::Global(id) => {
                let to = self.target(to);
                let ty = self.program.globals[id.index()].ty;
                let (base, offset) = self.element(*id, Index::Number(0));
                self.emit(Inst::Memory(load(ty), to, offset, base));
                to
            }
            Expr::Elem(id, index) => {
                let ty = self.program.globals[id.index()].ty;
                let index = self.index(index);
                let (base, offset) = self.element(*id, index);
                let to = self.target(to);
                self.emit(Inst::Memory(load(ty), to, offset, base));
                to
            }
            Expr::Table(id, index) => {
                let ty = self.program.tables[id.index()].ty;
                let name = format!("t{}", id.0);
                let index = self.index(index);
                let (base, offset) = self.far(name, ty, index);
                let to = self.target(to);
                self.emit(Inst::Memory(load(ty), to, offset, base));
                to
            }
            Expr::Unary(op, a) => self.unary(*op, a, need, to),
            Expr::Binary(op, ty, a, b) => self.binary(*op, *ty, [a, b], need, to),
            Expr::Compare(op, _, a, b) => self.comparison(*op, a, b, to),
            Expr::Logic(..) => self.truth(expr, to),
            Expr::Cast(ty, a) => self.cast(*ty, a, need, to),
        }
    }

    pub(super) fn constant(&mut self, value: i32, to: Option<Reg>) -> Reg {
        if value == 0 && to.is_none() {
            return Reg::ZERO;
        }
        let to = self.target(to);
        for inst in Inst::load(to, value) {
            self.emit(inst);
        }
        to
    }

    fn unary(&mut self, op: UnOp, a: &Expr, need: Need, to: Option<Reg>) -> Reg {
        let ty = self.type_of(a);
        let need_of_a = if op == UnOp::Neg { Need::Low } else { need };
        let need_of_a = if op == UnOp::IsZero {
            Need::Exact
        } else {
            need_of_a
        };
        let from = self.value(a, need_of_a);
        self.release(from);
        let to = self.target(to);
        match op {
            UnOp::Neg => {
                self.emit(Inst::ThreeReg(ThreeReg::Subu, to, Reg::ZERO, from));
                self.wrapped(ty, to, need);
            }
            // The complement of a signed value has the same range.
            UnOp::Not if ty.signed() => {
                self.emit(Inst::ThreeReg(ThreeReg::Nor, to, from, Reg::ZERO));
            }
            UnOp::Not => {
                let all = ty.wrap(-1);
                self.emit(Inst::Immediate(Immediate::Xori, to, from, all.into()));
            }
            UnOp::IsZero => {
                self.emit(Inst::Immediate(Immediate::Sltiu, to, from, 1.into()));
            }
        }
        to
    }

    fn cast(&mut self, ty: Ty, a: &Expr, need: Need, to: Option<Reg>) -> Reg {
        let from = self.type_of(a);
        if holds(ty, from) {
            return self.compute(a, Need::Exact, to);
        }
        // All the others are as wide or narrower.
        if need == Need::Low {
            return self.compute(a, Need::Low, to);
        }
        let value = self.value(a, Need::Low);
        self.release(value);
        let to = self.target(to);
        self.wrap(ty, to, value);
        to
    }

    /// Wraps the result in `reg` if somebody looks at all of it.
    pub(super) fn wrapped(&mut self, ty: Ty, reg: Reg, need: Need) {
        if need == Need::Exact && ty != Ty::I32 {
            self.wrap(ty, reg, reg);
        }
    }

    fn wrap(&mut self, ty: Ty, to: Reg, from: Reg) {
        match ty {
            Ty::U8 | Ty::U16 => {
                let mask = ty.wrap(-1);
                self.emit(Inst::Immediate(Immediate::Andi, to, from, mask.into()));
            }
            Ty::I16 => {
                self.emit(Inst::Shift(Shift::Sll, to, from, 16));
                self.emit(Inst::Shift(Shift::Sra, to, to, 16));
            }
            Ty::I32 => {}
        }
    }

    /// The index of an element. Its register is released already.
    fn index(&mut self, index: &Expr) -> Index {
        match index {
            Expr::Const(value, _) => Index::Number(*value),
            _ => {
                let elements = self.value(index, Need::Exact);
                self.release(elements);
                Index::Register(elements)
            }
        }
    }

    /// The register and offset of an element of a global. Changes `at` and `v1`.
    pub(super) fn element(&mut self, id: GlobalId, index: Index) -> (Reg, Value) {
        let (name, ty) = (format!("g{}", id.0), self.program.globals[id.index()].ty);
        if !self.near[id.index()] {
            return self.far(name, ty, index);
        }
        match index {
            Index::Number(at) => (Reg::GP, part_of(&name, ty, at, Part::Near)),
            Index::Register(elements) => {
                let bytes = self.scaled(ty, elements);
                self.emit(Inst::ThreeReg(ThreeReg::Addu, Reg::AT, bytes, Reg::GP));
                (Reg::AT, part_of(&name, ty, 0, Part::Near))
            }
        }
    }

    /// The same for what the global pointer does not reach.
    fn far(&mut self, name: String, ty: Ty, index: Index) -> (Reg, Value) {
        let (at, bytes) = match index {
            Index::Number(at) => (at, None),
            Index::Register(elements) => (0, Some(self.scaled(ty, elements))),
        };
        self.emit(Inst::Lui(Reg::V1, part_of(&name, ty, at, Part::High)));
        if let Some(bytes) = bytes {
            self.emit(Inst::ThreeReg(ThreeReg::Addu, Reg::V1, Reg::V1, bytes));
        }
        (Reg::V1, part_of(&name, ty, at, Part::Low))
    }

    /// A number of elements as bytes, which may be in `at`.
    fn scaled(&mut self, ty: Ty, elements: Reg) -> Reg {
        if ty.bytes() == 1 {
            return elements;
        }
        let by = ty.bytes().trailing_zeros() as u8;
        self.emit(Inst::Shift(Shift::Sll, Reg::AT, elements, by));
        Reg::AT
    }
}

/// Part of the address of an element of an array.
fn part_of(name: &str, ty: Ty, at: i32, part: Part) -> Value {
    Value::Symbol(name.into(), at.wrapping_mul(ty.bytes() as i32), part)
}
