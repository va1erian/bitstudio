//! Statements.

use rivet_mir::{BinOp, Expr, Stmt, Ty};

use super::{Gen, Operand, Pair};

impl Gen<'_> {
    pub(super) fn block(&mut self, body: &[Stmt]) {
        for stmt in body {
            self.stmt(stmt);
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        let mark = self.mark();
        match stmt {
            Stmt::Line(at) => {
                self.line = Some(*at);
                let file = self.program.files.get(usize::from(at.file));
                let name = file.map_or("?", String::as_str).replace('\n', " ");
                self.out.comment(&format!("{name}:{}", at.line));
            }
            Stmt::SetLocal(id, value) => {
                let at = self.alloc.local(self.id, *id);
                self.set_scalar(at, self.func.locals[id.index()], value);
            }
            Stmt::SetGlobal(id, value) => {
                let at = self.alloc.global(*id);
                self.set_scalar(at, self.program.globals[id.index()].ty, value);
            }
            Stmt::SetElem(id, index, value) => {
                let element = self.element(*id, index);
                if self.program.globals[id.index()].ty == Ty::I32 {
                    self.assign32(&element, value);
                } else {
                    self.assign16(&element[0], value);
                }
            }
            Stmt::Call(result, callee, args) => self.call(*result, *callee, args),
            Stmt::Hal(result, op, args) => self.hal(*result, *op, args),
            Stmt::If(cond, then, other) => self.if_else(cond, then, other),
            Stmt::Loop { cond, body, step } => self.repeat(cond.as_ref(), body, step),
            Stmt::Break => {
                if let Some((end, _)) = self.loops.last().cloned() {
                    self.out.jump("jra", &end);
                }
            }
            Stmt::Continue => {
                if let Some((_, next)) = self.loops.last().cloned() {
                    self.out.jump("jra", &next);
                }
            }
            Stmt::Return(value) => self.give_back(value.as_ref()),
        }
        self.release(mark);
    }

    pub(super) fn set_scalar(&mut self, at: u16, ty: Ty, value: &Expr) {
        if ty == Ty::I32 {
            let pair = [Operand::Mem(at), Operand::Mem(at.wrapping_add(2))];
            self.assign32(&pair, value);
        } else {
            self.assign16(&Operand::Mem(at), value);
        }
    }

    pub(super) fn assign16(&mut self, to: &Operand, value: &Expr) {
        if matches!(value, Expr::Const(0, _)) {
            self.reach(to);
            self.out.with("stz", to);
            return;
        }
        // INC and DEC in place; a U8 would need masking afterwards.
        if let Expr::Binary(op @ (BinOp::Add | BinOp::Sub), ty, a, b) = value
            && *ty != Ty::U8
            && matches!(**b, Expr::Const(1, _))
            && self.is_plain(a)
            // INC and DEC have no long address.
            && !matches!(to, Operand::Far(_) | Operand::FarIndexed { .. })
            && self.leaf(a)[0] == *to
        {
            let mnemonic = if *op == BinOp::Add { "inc" } else { "dec" };
            self.out.with(mnemonic, to);
            return;
        }
        // Loading X now saves keeping A later, if the value leaves X alone.
        if Self::needs_no_x(value) {
            self.reach(to);
        }
        self.value16_into_a(value);
        self.reach_keeping_a(to);
        self.out.with("sta", to);
    }

    /// Whether computing `value` most likely leaves X alone. Only the speed
    /// depends on it.
    fn needs_no_x(value: &Expr) -> bool {
        match value {
            Expr::Const(..) | Expr::Local(_) | Expr::Global(_) => true,
            Expr::Elem(_, index) | Expr::Table(_, index) => matches!(**index, Expr::Const(..)),
            Expr::Unary(_, a) | Expr::Cast(_, a) => Self::needs_no_x(a),
            Expr::Binary(BinOp::Div | BinOp::Rem | BinOp::FixMul | BinOp::FixDiv, ..) => false,
            Expr::Binary(BinOp::Shl | BinOp::Shr, _, a, count) => {
                matches!(**count, Expr::Const(..)) && Self::needs_no_x(a)
            }
            Expr::Binary(_, _, a, b) => Self::needs_no_x(a) && Self::needs_no_x(b),
            Expr::Compare(..) | Expr::Logic(..) => false,
        }
    }

    fn assign32(&mut self, to: &Pair, value: &Expr) {
        if self.safe_in_place(value) {
            self.value32_into(value, to);
        } else {
            let from = self.value32(value);
            self.copy_pair(&from, to);
        }
    }

    fn if_else(&mut self, cond: &Expr, then: &[Stmt], other: &[Stmt]) {
        let no = self.out.label();
        self.branch(cond, false, &no);
        self.block(then);
        if other.is_empty() {
            self.out.place(&no);
        } else {
            let done = self.out.label();
            self.out.jump("jra", &done);
            self.out.place(&no);
            self.block(other);
            self.out.place(&done);
        }
    }

    /// The condition sits at the bottom, so an iteration takes one branch.
    fn repeat(&mut self, cond: Option<&Expr>, body: &[Stmt], step: &[Stmt]) {
        let top = self.out.label();
        let next = self.out.label();
        let test = self.out.label();
        let end = self.out.label();
        if cond.is_some() {
            self.out.jump("jra", &test);
        }
        self.out.place(&top);
        self.loops.push((end.clone(), next.clone()));
        self.block(body);
        self.out.place(&next);
        self.block(step);
        self.loops.pop();
        match cond {
            Some(cond) => {
                self.out.place(&test);
                self.branch(cond, true, &top);
            }
            None => self.out.jump("jra", &top),
        }
        self.out.place(&end);
    }

    /// `return`: a word in A, an `I32` in A (low) and X (high).
    fn give_back(&mut self, value: Option<&Expr>) {
        match value {
            Some(value) if self.func.ret == Some(Ty::I32) => {
                let mut pair = self.value32(value);
                if !matches!(pair[1], Operand::Mem(_) | Operand::Imm(_)) {
                    let copy = self.temp_pair();
                    self.copy_pair(&pair, &copy);
                    pair = copy;
                }
                self.out.with("ldx", &pair[1]);
                self.out.with("lda", &pair[0]);
            }
            Some(value) => self.value16_into_a(value),
            None => {}
        }
        self.out.op("rtl");
    }
}
