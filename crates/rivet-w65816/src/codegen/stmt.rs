//! Statements.

use rivet_mir::{BinOp, Expr, Stmt, Ty};

use super::{Gen, Operand, Pair};

/// A load that a piece of text begins with.
struct FirstLoad {
    from: Operand,
    /// Whether the text may use the flags the load sets.
    flags: bool,
}

/// Splits the load of a variable off the beginning of `text`.
fn split_load(text: &str) -> (Option<FirstLoad>, &str) {
    let found = text.split_once('\n').and_then(|(line, rest)| {
        let address = line
            .strip_prefix("    lda.b $")
            .or_else(|| line.strip_prefix("    lda.w $"))?;
        let at = u16::from_str_radix(address, 16).ok()?;
        let sets_them = ["cmp", "bit", "and", "eor", "asl"];
        let flags = !sets_them.iter().any(|m| rest.trim_start().starts_with(m));
        let from = Operand::Mem(at);
        Some((Some(FirstLoad { from, flags }), rest))
    });
    found.unwrap_or((None, text))
}

impl Gen<'_> {
    pub(super) fn block(&mut self, body: &[Stmt]) {
        for stmt in body {
            self.stmt(stmt);
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        let mark = self.mark();
        match stmt {
            // Only the PC's lowering makes it: a console checks nothing.
            Stmt::Fail(_) => {}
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

    /// The condition sits at the bottom, so an iteration takes one branch. It
    /// is compiled first, because the body starts with what it leaves in A
    /// and X. A load it begins with goes in front of both ways to it: behind
    /// the step, A mostly holds the counter already.
    fn repeat(&mut self, cond: Option<&Expr>, body: &[Stmt], step: &[Stmt]) {
        let [top, next, test, end] = std::array::from_fn(|_| self.out.label());
        let condition = cond.map(|cond| {
            let around = self.out.detach();
            self.branch(cond, true, &top);
            self.out.arrive(&end);
            let condition = self.out.attach(around);
            let (first, condition) = split_load(&condition);
            self.load_first(first.as_ref());
            self.out.jump("jra", &test);
            (first, format!("{test}:\n{condition}"))
        });
        if condition.is_some() {
            self.out.place(&top);
        } else {
            self.out.place_top(&top);
        }
        self.loops.push((end.clone(), next.clone()));
        self.block(body);
        self.out.place(&next);
        self.block(step);
        self.loops.pop();
        match condition {
            Some((first, condition)) => {
                self.load_first(first.as_ref());
                self.out.text.push_str(&condition);
            }
            None => self.out.jump("jra", &top),
        }
        self.out.unreachable();
        self.out.place(&end);
    }

    fn load_first(&mut self, first: Option<&FirstLoad>) {
        let Some(FirstLoad { from, flags }) = first else {
            return;
        };
        if *flags && !self.out.flags_from_a() {
            self.out.forget_a();
        }
        self.out.with("lda", from);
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
