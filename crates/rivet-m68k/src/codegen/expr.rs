//! Expressions: each is computed into a chosen data register.

use rivet_mir::{Expr, GlobalId, TableId, Ty, UnOp};

use super::Gen;
use super::operand::{Source, absolute, move_size, op_size};

impl Gen<'_> {
    /// Loads a constant of type `ty`.
    pub(super) fn load_constant(&mut self, value: i32, ty: Ty, d: u8) {
        if (-128..128).contains(&value) {
            self.asm(format_args!("moveq #{value},d{d}"));
        } else {
            self.asm(format_args!("move.{} #{value},d{d}", move_size(ty)));
        }
    }

    /// Computes `expr` into `d`. `d` must not hold a local the expression reads
    /// after it is first written.
    pub(super) fn eval(&mut self, expr: &Expr, d: u8) {
        let ty = self.type_of(expr);
        if let Some(source) = self.tested(expr) {
            return self.asm(format_args!("move.{} {source},d{d}", move_size(ty)));
        }
        match self.direct(expr, move_size(ty)) {
            Some(Source::Constant(value)) => return self.load_constant(value, ty, d),
            Some(source) => {
                if source != Source::Register(d) {
                    let size = move_size(ty);
                    self.asm(format_args!("move.{size} {},d{d}", source.text()));
                }
                return;
            }
            None => {}
        }
        match expr {
            Expr::Const(..) | Expr::Local(_) | Expr::Global(_) => {}
            Expr::Elem(id, index) => self.element(*id, index, d),
            Expr::Table(id, index) => self.table(*id, index, d),
            Expr::Unary(op, a) => self.unary(*op, a, d),
            Expr::Binary(op, ty, a, b) => self.binary(*op, *ty, a, b, d),
            Expr::Compare(..) => {
                let Expr::Compare(op, ty, a, b) = expr else {
                    return;
                };
                let condition = self.compare(*op, *ty, a, b);
                self.asm(format_args!("s{condition} d{d}"));
                self.asm(format_args!("andi.w #1,d{d}"));
            }
            Expr::Logic(..) => {
                let done = self.label();
                self.asm(format_args!("moveq #0,d{d}"));
                self.branch(expr, &done, false);
                self.asm(format_args!("moveq #1,d{d}"));
                self.place(&done);
            }
            Expr::Cast(to, inner) => {
                let from = self.type_of(inner);
                if *to == Ty::I32 && !from.signed() {
                    self.eval_extended(inner, d);
                } else {
                    self.eval(inner, d);
                    self.convert(from, *to, d);
                }
            }
        }
    }

    fn convert(&mut self, from: Ty, to: Ty, d: u8) {
        match (from, to) {
            (Ty::U8, Ty::U16 | Ty::I16 | Ty::U8) => {}
            (_, Ty::U8) => self.asm(format_args!("andi.w #$ff,d{d}")),
            (Ty::I16, Ty::I32) => self.asm(format_args!("ext.l d{d}")),
            _ => {}
        }
    }

    /// Computes an unsigned 8- or 16-bit value into all 32 bits of `d`.
    pub(super) fn eval_extended(&mut self, expr: &Expr, d: u8) {
        match self.direct(expr, 'w') {
            Some(source) if source != Source::Register(d) => {
                self.asm(format_args!("moveq #0,d{d}"));
                self.asm(format_args!("move.w {},d{d}", source.text()));
            }
            _ => {
                self.eval(expr, d);
                if self.type_of(expr) == Ty::U8 {
                    self.asm(format_args!("andi.l #$ff,d{d}"));
                } else {
                    self.zero_extend(d);
                }
            }
        }
    }

    /// Clears the upper word of `d`.
    fn zero_extend(&mut self, d: u8) {
        self.asm(format_args!("swap d{d}"));
        self.asm(format_args!("clr.w d{d}"));
        self.asm(format_args!("swap d{d}"));
    }

    fn unary(&mut self, op: UnOp, a: &Expr, d: u8) {
        let size = op_size(self.type_of(a));
        self.eval(a, d);
        match op {
            UnOp::Neg => self.asm(format_args!("neg.{size} d{d}")),
            UnOp::Not => self.asm(format_args!("not.{size} d{d}")),
            UnOp::IsZero => {
                self.asm(format_args!("tst.{size} d{d}"));
                self.asm(format_args!("seq d{d}"));
                self.asm(format_args!("andi.w #1,d{d}"));
            }
        }
    }

    /// Computes the byte offset of element `index` and returns the operand's
    /// index register, which is `d` or the index's own register. `bytes` is
    /// the size of the whole array.
    pub(super) fn offset(&mut self, index: &Expr, element: u32, bytes: u32, d: u8) -> String {
        // A word index is sign-extended, so big arrays need a long one.
        let long = bytes > 0x7FFF;
        if element == 1
            && !long
            && let Some(Source::Register(r)) = self.direct(index, 'w')
        {
            return format!("d{r}.w");
        }
        if long {
            self.eval_extended(index, d);
        } else {
            self.eval(index, d);
        }
        let size = if long { 'l' } else { 'w' };
        let mut scale = element;
        while scale > 1 {
            self.asm(format_args!("add.{size} d{d},d{d}"));
            scale /= 2;
        }
        format!("d{d}.{size}")
    }

    /// The array's address, element size and total size.
    pub(super) fn array(&self, id: GlobalId) -> (u32, Ty, u32) {
        let global = &self.program.globals[id.index()];
        let bytes = global.ty.bytes() * u32::from(global.len.unwrap_or(1));
        (self.layout.globals[id.index()], global.ty, bytes)
    }

    /// Reads the element at `(a0,index)` into `d`.
    fn read_indexed(&mut self, ty: Ty, index: &str, d: u8) {
        if ty == Ty::U8 && !index.starts_with(&format!("d{d}")) {
            // Clearing first is shorter, when that does not lose the index.
            self.asm(format_args!("moveq #0,d{d}"));
            self.asm(format_args!("move.b (a0,{index}),d{d}"));
        } else if ty == Ty::U8 {
            self.asm(format_args!("move.b (a0,{index}),d{d}"));
            self.asm(format_args!("andi.w #$ff,d{d}"));
        } else {
            let size = move_size(ty);
            self.asm(format_args!("move.{size} (a0,{index}),d{d}"));
        }
    }

    fn element(&mut self, id: GlobalId, index: &Expr, d: u8) {
        let (address, ty, bytes) = self.array(id);
        if let Some(at) = self.element_at(id, index) {
            // Only byte elements get here: wider ones are direct operands.
            self.asm(format_args!("moveq #0,d{d}"));
            self.asm(format_args!("move.b {at},d{d}"));
            return;
        }
        let index = self.offset(index, ty.bytes(), bytes, d);
        self.asm(format_args!("lea {},a0", absolute(address)));
        self.read_indexed(ty, &index, d);
    }

    fn table(&mut self, id: TableId, index: &Expr, d: u8) {
        let table = &self.program.tables[id.index()];
        let (ty, bytes) = (table.ty, table.ty.bytes() * table.data.len() as u32);
        let index = self.offset(index, ty.bytes(), bytes, d);
        self.asm(format_args!("lea tbl{},a0", id.0));
        self.read_indexed(ty, &index, d);
    }
}
