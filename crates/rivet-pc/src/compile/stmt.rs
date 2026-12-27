//! Statements.

use rivet_mir::{Expr, FuncId, HalOp, LocalId, Stmt};

use super::{BuildError, Compiler, LoopJumps};
use crate::op::{Label, Op, SINK, Slot, ZERO};

impl Compiler<'_> {
    /// Compiles statements. A `Line` inside a nested block does not apply to
    /// what follows the block.
    pub(super) fn block(&mut self, body: &[Stmt]) -> Result<(), BuildError> {
        let outer = self.line;
        let (before, start) = (self.pending, self.code.len());
        for stmt in body {
            self.temps_used = 0;
            self.statement(stmt)?;
        }
        self.line = outer;
        // A `Line` with no code after it in its block is no statement. An outer
        // one still waits if the block had no code at all.
        self.pending = before.filter(|_| self.code.len() == start);
        Ok(())
    }

    fn statement(&mut self, stmt: &Stmt) -> Result<(), BuildError> {
        match stmt {
            Stmt::Line(line) => {
                self.line = *line;
                self.pending = (line.line != 0).then_some(*line);
            }
            Stmt::SetLocal(id, value) => {
                let dst = self.local(*id)?;
                self.value_into(value, dst)?;
            }
            Stmt::SetGlobal(id, value) => {
                let dst = self.global(id.index())?;
                self.value_into(value, dst)?;
            }
            Stmt::SetElem(id, index, value) => {
                let region = self.array(id.index())?;
                let index = self.value(index)?;
                let src = self.value(value)?;
                self.emit(Op::Store { region, index, src });
            }
            Stmt::Call(dst, callee, args) => self.call(*dst, *callee, args)?,
            Stmt::Hal(dst, op, args) => self.hal(*dst, *op, args)?,
            Stmt::If(cond, then, other) => self.branches(cond, then, other)?,
            Stmt::Loop { cond, body, step } => self.repeat(cond.as_ref(), body, step)?,
            Stmt::Break => {
                let at = self.emit(Op::Jump { to: Label(0) });
                self.innermost()?.breaks.push(at);
            }
            Stmt::Continue => {
                let at = self.emit(Op::Jump { to: Label(0) });
                self.innermost()?.continues.push(at);
            }
            Stmt::Fail(message) => {
                let message = self.message(message);
                self.emit(Op::Fail { message });
            }
            Stmt::Return(value) => {
                let src = match value {
                    Some(value) => self.value(value)?,
                    None => ZERO,
                };
                self.emit(Op::Ret { src });
            }
        }
        Ok(())
    }

    fn innermost(&mut self) -> Result<&mut LoopJumps, BuildError> {
        self.loops
            .last_mut()
            .ok_or_else(|| BuildError("`break` or `continue` outside a loop".into()))
    }

    fn destination(&self, dst: Option<LocalId>) -> Result<Slot, BuildError> {
        dst.map_or(Ok(SINK), |id| self.local(id))
    }

    fn call(
        &mut self,
        dst: Option<LocalId>,
        callee: FuncId,
        args: &[Expr],
    ) -> Result<(), BuildError> {
        let func = self.program.funcs.get(callee.index());
        let func = func.ok_or_else(|| BuildError("call of an unknown function".into()))?;
        if args.len() != usize::from(func.params) {
            return Err(BuildError(format!(
                "`{}` takes {} arguments, not {}",
                func.name,
                func.params,
                args.len()
            )));
        }
        // Without recursion the callee is not running, so its parameters can
        // be written directly.
        let params = self.funcs[callee.index()].locals;
        for (i, arg) in (0..).zip(args) {
            self.value_into(arg, Slot(params + i))?;
        }
        let dst = self.destination(dst)?;
        let at = self.emit(Op::Call { to: Label(0), dst });
        self.calls.push((at, callee.index()));
        Ok(())
    }

    fn hal(&mut self, dst: Option<LocalId>, op: HalOp, args: &[Expr]) -> Result<(), BuildError> {
        if args.len() != op.params().len() {
            return Err(BuildError(format!(
                "{op:?} takes {} arguments, not {}",
                op.params().len(),
                args.len()
            )));
        }
        let base = self.hal_args;
        for (i, arg) in (0..).zip(args) {
            self.value_into(arg, Slot(base + i))?;
        }
        let dst = self.destination(dst)?;
        self.emit(Op::Hal {
            op,
            dst,
            args: Slot(base),
        });
        Ok(())
    }

    fn branches(&mut self, cond: &Expr, then: &[Stmt], other: &[Stmt]) -> Result<(), BuildError> {
        let to_other = self.branch(cond, false)?;
        self.block(then)?;
        if other.is_empty() {
            let end = self.here();
            self.patch(&to_other, end);
        } else {
            let to_end = self.emit(Op::Jump { to: Label(0) });
            let start = self.here();
            self.patch(&to_other, start);
            self.block(other)?;
            let end = self.here();
            self.patch(&[to_end], end);
        }
        Ok(())
    }

    /// Lays the loop out as `jump test; body; step; test: jump-if body`, which
    /// takes one branch per iteration.
    fn repeat(
        &mut self,
        cond: Option<&Expr>,
        body: &[Stmt],
        step: &[Stmt],
    ) -> Result<(), BuildError> {
        let line = self.line;
        let to_test = cond.map(|_| self.emit(Op::Jump { to: Label(0) }));
        let top = self.here();
        self.loops.push(LoopJumps::default());
        self.block(body)?;
        let jumps = self.loops.pop().unwrap_or_default();
        let next = self.here();
        self.patch(&jumps.continues, next);
        // `break` in the step belongs to the enclosing loop, as in the
        // reference interpreter.
        self.block(step)?;
        let test = self.here();
        self.line = line;
        self.temps_used = 0;
        let back = match cond {
            Some(cond) => self.branch(cond, true)?,
            None => vec![self.emit(Op::Jump { to: Label(0) })],
        };
        self.patch(&back, top);
        if let Some(to_test) = to_test {
            self.patch(&[to_test], test);
        }
        let end = self.here();
        self.patch(&jumps.breaks, end);
        Ok(())
    }
}
