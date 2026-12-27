//! Statements and calls.

use rivet_mir::{Expr, LocalId, Stmt, Ty};

use super::expr::Index;
use super::frame::{Home, on_stack};
use super::{Gen, Need, function_label, routine};
use crate::{Inst, Memory, Reg};

/// How a value of this type is stored.
const fn store(ty: Ty) -> Memory {
    match ty {
        Ty::U8 => Memory::Sb,
        Ty::U16 | Ty::I16 => Memory::Sh,
        Ty::I32 => Memory::Sw,
    }
}

impl Gen<'_> {
    /// Compiles the body.
    pub(super) fn function(&mut self) {
        self.frame.exit = self.label();
        match self.func.body.as_slice() {
            // What follows is the end anyway.
            [body @ .., Stmt::Return(value)] => {
                self.block(body);
                self.result(value.as_ref());
            }
            body => self.block(body),
        }
    }

    fn result(&mut self, value: Option<&Expr>) {
        if let Some(value) = value {
            self.value_into(value, Need::Exact, Reg::V0);
        }
    }

    fn block(&mut self, body: &[Stmt]) {
        body.iter().for_each(|stmt| self.statement(stmt));
    }

    fn statement(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Line(_) => {}
            // Only the PC's lowering makes it: a console checks nothing.
            Stmt::Fail(_) => {}
            Stmt::SetLocal(id, value) => match self.frame.home(*id) {
                Home::Register(to) => self.value_into(value, Need::Exact, to),
                Home::Stack(at) => {
                    let value = self.value(value, Need::Exact);
                    self.release(value);
                    self.emit(on_stack(Memory::Sw, value, at));
                }
            },
            Stmt::SetGlobal(id, value) => {
                let value = self.value(value, Need::Low);
                self.release(value);
                let ty = self.program.globals[id.index()].ty;
                let (base, offset) = self.element(*id, Index::Number(0));
                self.emit(Inst::Memory(store(ty), value, offset, base));
            }
            Stmt::SetElem(id, index, value) => {
                let ty = self.program.globals[id.index()].ty;
                let (index, value) = if let Expr::Const(at, _) = index {
                    (Index::Number(*at), self.value(value, Need::Low))
                } else {
                    let (at, value) = self.pair((index, Need::Exact), (value, Need::Low));
                    self.release(at);
                    (Index::Register(at), value)
                };
                self.release(value);
                let (base, offset) = self.element(*id, index);
                self.emit(Inst::Memory(store(ty), value, offset, base));
            }
            Stmt::Call(result, callee, args) => {
                self.call(*result, function_label(*callee), args);
            }
            Stmt::Hal(result, op, args) => self.call(*result, routine(*op).into(), args),
            Stmt::If(cond, then, other) => self.choice(cond, then, other),
            Stmt::Loop { cond, body, step } => self.repeat(cond.as_ref(), body, step),
            Stmt::Break => {
                if let Some((_, end)) = self.loops.last() {
                    self.emit(Inst::Jump(end.clone()));
                }
            }
            Stmt::Continue => {
                if let Some((next, _)) = self.loops.last() {
                    self.emit(Inst::Jump(next.clone()));
                }
            }
            Stmt::Return(value) => {
                self.result(value.as_ref());
                self.emit(Inst::Jump(self.frame.exit.clone()));
            }
        }
    }

    fn choice(&mut self, cond: &Expr, then: &[Stmt], other: &[Stmt]) {
        let no = self.label();
        self.branch(cond, &no, false);
        self.block(then);
        if other.is_empty() {
            return self.place(no);
        }
        let end = self.label();
        self.emit(Inst::Jump(end.clone()));
        self.place(no);
        self.block(other);
        self.place(end);
    }

    /// The condition is behind the step, so that each round has one branch.
    fn repeat(&mut self, cond: Option<&Expr>, body: &[Stmt], step: &[Stmt]) {
        let [top, next, test, end] = std::array::from_fn(|_| self.label());
        if cond.is_some() {
            self.emit(Inst::Jump(test.clone()));
        }
        self.place(top.clone());
        self.loops.push((next.clone(), end.clone()));
        self.block(body);
        self.place(next);
        self.block(step);
        self.loops.pop();
        self.place(test);
        match cond {
            Some(cond) => self.branch(cond, &top, true),
            None => self.emit(Inst::Jump(top)),
        }
        self.place(end);
    }

    /// No local of a function with calls is in the registers of arguments, so each can
    /// be computed right where it goes.
    fn call(&mut self, result: Option<LocalId>, label: String, args: &[Expr]) {
        for (at, arg) in args.iter().enumerate() {
            if let Some(to) = Reg::PARAMS.get(at) {
                self.value_into(arg, Need::Exact, *to);
            } else {
                let value = self.value(arg, Need::Exact);
                self.release(value);
                let at = 4 * (at - Reg::PARAMS.len()) as u32;
                self.emit(on_stack(Memory::Sw, value, at));
            }
        }
        self.call_label(label);
        match result.map(|id| self.frame.home(id)) {
            Some(Home::Register(to)) => self.emit(Inst::copy(to, Reg::V0)),
            Some(Home::Stack(at)) => self.emit(on_stack(Memory::Sw, Reg::V0, at)),
            None => {}
        }
    }
}
