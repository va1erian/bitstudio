//! Assignments, including in-place updates.

use rivet_mir::{BinOp, Expr, GlobalId, LocalId, Ty};

use super::Gen;
use super::binary::mnemonic;
use super::operand::{Source, absolute, move_size, op_size};
use super::usage::Array;

/// The right side of `x = x op rhs`, if `value` has that shape and `is_target`
/// recognises `x`.
fn update(value: &Expr, is_target: impl Fn(&Expr) -> bool) -> Option<(BinOp, &Expr)> {
    let Expr::Binary(op, _, a, b) = value else {
        return None;
    };
    match op {
        BinOp::Add | BinOp::And | BinOp::Or | BinOp::Xor => {
            if is_target(a) {
                Some((*op, &**b))
            } else {
                is_target(b).then_some((*op, &**a))
            }
        }
        BinOp::Sub => is_target(a).then_some((*op, &**b)),
        _ => None,
    }
}

/// What to compute for storing `value` as a `ty`: the store of a byte drops the
/// upper half itself, so masking before it is wasted.
fn low_byte(value: &Expr, ty: Ty) -> &Expr {
    match value {
        Expr::Cast(Ty::U8, inner) if op_size(ty) == 'b' => inner,
        _ => value,
    }
}

impl Gen<'_> {
    /// Whether `expr` is a local in register `r`.
    fn is_in(&self, expr: &Expr, r: u8) -> bool {
        matches!(expr, Expr::Local(id) if self.register_of(*id) == Some(r))
    }

    /// Whether `expr` reads a local in register `r`.
    fn reads(&self, expr: &Expr, r: u8) -> bool {
        match expr {
            Expr::Const(..) | Expr::Local(_) | Expr::Global(_) => self.is_in(expr, r),
            Expr::Elem(_, a) | Expr::Table(_, a) | Expr::Unary(_, a) | Expr::Cast(_, a) => {
                self.reads(a, r)
            }
            Expr::Binary(_, _, a, b) | Expr::Compare(_, _, a, b) | Expr::Logic(_, a, b) => {
                self.reads(a, r) || self.reads(b, r)
            }
        }
    }

    pub(super) fn set_local(&mut self, local: LocalId, value: &Expr) {
        let ty = self.function().locals[local.index()];
        match self.register_of(local) {
            Some(r) => {
                // Another local may leave its value there for this one.
                let same = |e: &Expr| self.is_in(e, r);
                // The right side is computed before the register changes.
                if let Some((op, rhs)) = update(value, same) {
                    self.update_register(op, ty, rhs, r);
                } else if !self.reads(value, r) {
                    self.eval(value, r);
                } else {
                    let d = self.computed(value);
                    self.asm(format_args!("move.{} d{d},d{r}", move_size(ty)));
                    self.release(d);
                }
            }
            None => {
                let address = self.layout.locals[self.func.index()][local.index()];
                self.set_memory(address, ty, value, |e| *e == Expr::Local(local));
            }
        }
    }

    pub(super) fn set_global(&mut self, global: GlobalId, value: &Expr) {
        let ty = self.program.globals[global.index()].ty;
        let address = self.layout.globals[global.index()];
        self.set_memory(address, ty, value, |e| *e == Expr::Global(global));
    }

    /// Evaluates into a fresh temporary, which the caller releases. Only
    /// statements call this, so one is always free.
    fn computed(&mut self, value: &Expr) -> u8 {
        let d = self.take().unwrap_or(0);
        self.eval(value, d);
        d
    }

    fn update_register(&mut self, op: BinOp, ty: Ty, rhs: &Expr, r: u8) {
        let size = op_size(ty);
        if let Some(value) = self.constant(rhs) {
            return self.with_constant(op, size, value, &format!("d{r}"));
        }
        let name = mnemonic(op);
        match self.direct(rhs, size) {
            Some(source) if op != BinOp::Xor || !matches!(source, Source::Memory(_)) => {
                self.asm(format_args!("{name}.{size} {},d{r}", source.text()));
            }
            _ => {
                let d = self.computed(rhs);
                self.asm(format_args!("{name}.{size} d{d},d{r}"));
                self.release(d);
            }
        }
    }

    /// Stores into a scalar in memory.
    pub(super) fn set_memory(
        &mut self,
        address: u32,
        ty: Ty,
        value: &Expr,
        is_target: impl Fn(&Expr) -> bool,
    ) {
        let size = op_size(ty);
        let narrow = Self::memory(address, size);
        if let Some((op, rhs)) = update(value, is_target) {
            return self.update_memory(op, size, rhs, &narrow);
        }
        let size = move_size(ty);
        let target = absolute(address);
        match self.direct(value, size) {
            Some(Source::Constant(0)) => self.asm(format_args!("clr.{size} {target}")),
            Some(source) => self.asm(format_args!("move.{size} {},{target}", source.text())),
            None => {
                let d = self.computed(value);
                self.asm(format_args!("move.{size} d{d},{target}"));
                self.release(d);
            }
        }
    }

    /// `target op= rhs` with a memory target.
    fn update_memory(&mut self, op: BinOp, size: char, rhs: &Expr, target: &str) {
        if let Some(value) = self.constant(rhs) {
            return self.with_constant(op, size, value, target);
        }
        let name = mnemonic(op);
        if let Some(Source::Register(r)) = self.direct(rhs, size) {
            self.asm(format_args!("{name}.{size} d{r},{target}"));
        } else {
            let d = self.computed(rhs);
            self.asm(format_args!("{name}.{size} d{d},{target}"));
            self.release(d);
        }
    }

    pub(super) fn set_element(&mut self, id: GlobalId, index: &Expr, value: &Expr) {
        let element = |e: &Expr| matches!(e, Expr::Elem(a, i) if *a == id && **i == *index);
        match update(value, element) {
            Some((op, rhs)) => self.update_element(id, index, op, rhs),
            None => self.write_element(id, index, value),
        }
    }

    fn write_element(&mut self, id: GlobalId, index: &Expr, value: &Expr) {
        let (address, ty, bytes) = self.array(id);
        // Bytes are written as bytes, not as the words scalars travel in.
        let size = op_size(ty);
        let (source, held) = match self.direct(value, size) {
            Some(source) => (source, None),
            None => {
                let d = self.computed(low_byte(value, ty));
                (Source::Register(d), Some(d))
            }
        };
        if let Expr::Const(index, _) = *index {
            let target = absolute(address + index as u32 * ty.bytes());
            self.asm(format_args!("move.{size} {},{target}", source.text()));
        } else {
            let d = self.take().unwrap_or(1);
            let index = self.offset(index, ty.bytes(), bytes, d);
            let a = self.base(Array::Global(id), 0);
            self.asm(format_args!("move.{size} {},(a{a},{index})", source.text()));
            self.release(d);
        }
        if let Some(d) = held {
            self.release(d);
        }
    }

    /// `array[index] op= rhs`, computing the offset once. When `rhs` is the
    /// same element of another array of equally sized items, the offset is
    /// shared, as in `x[i] += vx[i]`.
    fn update_element(&mut self, id: GlobalId, index: &Expr, op: BinOp, rhs: &Expr) {
        let (address, ty, bytes) = self.array(id);
        let size = op_size(ty);
        let name = mnemonic(op);
        if let Expr::Const(index, _) = *index {
            let target = absolute(address + index as u32 * ty.bytes());
            return self.update_memory(op, size, rhs, &target);
        }
        let parallel = match rhs {
            Expr::Elem(id, i) if **i == *index => {
                let (_, other_ty, other_bytes) = self.array(*id);
                (other_ty.bytes() == ty.bytes() && other_bytes == bytes).then_some(*id)
            }
            _ => None,
        };
        let constant = self.constant(rhs);
        let mut value = None;
        let mut source = None;
        if parallel.is_none() && constant.is_none() {
            match self.direct(rhs, size) {
                Some(Source::Register(r)) => source = Some(format!("d{r}")),
                _ => {
                    let d = self.computed(rhs);
                    source = Some(format!("d{d}"));
                    value = Some(d);
                }
            }
        }
        let d = self.take().unwrap_or(1);
        let index = self.offset(index, ty.bytes(), bytes, d);
        if let Some(other) = parallel {
            let v = self.take().unwrap_or(0);
            let a = self.base(Array::Global(other), 1);
            self.asm(format_args!("move.{size} (a{a},{index}),d{v}"));
            source = Some(format!("d{v}"));
            value = Some(v);
        }
        let a = self.base(Array::Global(id), 0);
        let target = format!("(a{a},{index})");
        match (constant, source) {
            (Some(c), _) => self.with_constant(op, size, c, &target),
            (None, Some(source)) => self.asm(format_args!("{name}.{size} {source},{target}")),
            (None, None) => {}
        }
        self.release(d);
        if let Some(v) = value {
            self.release(v);
        }
    }
}
