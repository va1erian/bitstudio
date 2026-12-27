//! The reference interpreter: the executable definition of MIR semantics.
//!
//! It is a plain tree walker, written for clarity. Backends test themselves
//! against it; the PC target has its own, fast virtual machine.

use crate::{BinOp, CmpOp, Expr, FuncId, HalOp, LogicOp, Program, Stmt, Ty, UnOp};

/// Computes a one-operand operator on a value of type `ty`.
pub fn unary(op: UnOp, ty: Ty, a: i32) -> i32 {
    match op {
        UnOp::Neg => ty.wrap(-i64::from(a)),
        UnOp::Not => ty.wrap(!i64::from(a)),
        UnOp::IsZero => i32::from(a == 0),
    }
}

/// Computes a two-operand operator on values of type `ty`.
pub fn binary(op: BinOp, ty: Ty, a: i32, b: i32) -> i32 {
    let (a, b) = (i64::from(a), i64::from(b));
    ty.wrap(match op {
        BinOp::Add => a + b,
        BinOp::Sub => a - b,
        BinOp::Mul => a * b,
        BinOp::Div | BinOp::Rem | BinOp::FixDiv if b == 0 => 0,
        BinOp::Div => a / b,
        BinOp::Rem => a % b,
        BinOp::And => a & b,
        BinOp::Or => a | b,
        BinOp::Xor => a ^ b,
        BinOp::Shl => a << b,
        BinOp::Shr => a >> b,
        BinOp::FixMul => (a * b) >> 16,
        BinOp::FixDiv => (a << 16) / b,
    })
}

/// Computes a comparison of two values already in range for their type.
pub fn compare(op: CmpOp, a: i32, b: i32) -> bool {
    match op {
        CmpOp::Eq => a == b,
        CmpOp::Ne => a != b,
        CmpOp::Lt => a < b,
        CmpOp::Le => a <= b,
        CmpOp::Gt => a > b,
        CmpOp::Ge => a >= b,
    }
}

/// Handles the hardware operations of an interpreted program.
pub trait Hal {
    /// Runs `op`; the result is ignored for operations that have none.
    /// Returning `None` stops the program.
    fn call(&mut self, op: HalOp, args: &[i32]) -> Option<i32>;
}

/// A HAL for programs that only compute: every operation returns 0.
pub struct NoHal;

impl Hal for NoHal {
    fn call(&mut self, _op: HalOp, _args: &[i32]) -> Option<i32> {
        Some(0)
    }
}

/// How a statement list finished.
enum Flow {
    Next,
    Break,
    Continue,
    Return(i32),
    Stop,
}

/// A running program.
pub struct Interp<'p, H> {
    program: &'p Program,
    /// The values of every global; scalars have one element.
    pub globals: Vec<Vec<i32>>,
    /// The hardware.
    pub hal: H,
    /// The vertical blanks that `EndFrame` has said there were.
    blanks: i32,
}

impl<'p, H: Hal> Interp<'p, H> {
    /// Sets the globals to their initial values.
    pub fn new(program: &'p Program, hal: H) -> Self {
        let globals = program
            .globals
            .iter()
            .map(|global| {
                let mut values = global.init.clone();
                values.resize(usize::from(global.len.unwrap_or(1)), 0);
                values
            })
            .collect();
        Interp {
            program,
            globals,
            hal,
            blanks: 0,
        }
    }

    /// Calls a function. `None` means the HAL stopped the program.
    ///
    /// # Panics
    ///
    /// On an array index out of range or a [`Stmt::Fail`]: the program is wrong.
    pub fn call(&mut self, id: FuncId, args: &[i32]) -> Option<i32> {
        let func = &self.program.funcs[id.index()];
        let mut locals = vec![0; func.locals.len()];
        locals[..args.len()].copy_from_slice(args);
        match self.block(id, &func.body, &mut locals) {
            Flow::Return(value) => Some(value),
            Flow::Stop => None,
            _ => Some(0),
        }
    }

    fn block(&mut self, func: FuncId, body: &'p [Stmt], locals: &mut [i32]) -> Flow {
        for stmt in body {
            match self.stmt(func, stmt, locals) {
                Flow::Next => {}
                other => return other,
            }
        }
        Flow::Next
    }

    fn stmt(&mut self, func: FuncId, stmt: &'p Stmt, locals: &mut [i32]) -> Flow {
        match stmt {
            Stmt::Line(_) => {}
            Stmt::Fail(message) => panic!("{message}"),
            Stmt::SetLocal(id, value) => locals[id.index()] = self.eval(func, value, locals),
            Stmt::SetGlobal(id, value) => {
                self.globals[id.index()][0] = self.eval(func, value, locals);
            }
            Stmt::SetElem(id, index, value) => {
                let index = self.eval(func, index, locals) as usize;
                self.globals[id.index()][index] = self.eval(func, value, locals);
            }
            Stmt::Call(dst, callee, args) => {
                let args: Vec<i32> = args.iter().map(|a| self.eval(func, a, locals)).collect();
                let Some(result) = self.call(*callee, &args) else {
                    return Flow::Stop;
                };
                if let Some(dst) = dst {
                    locals[dst.index()] = result;
                }
            }
            Stmt::Hal(dst, op, args) => {
                let args: Vec<i32> = args.iter().map(|a| self.eval(func, a, locals)).collect();
                let Some(result) = self.hal.call(*op, &args) else {
                    return Flow::Stop;
                };
                if *op == HalOp::EndFrame && self.blanks(result).is_none() {
                    return Flow::Stop;
                }
                if let Some(dst) = dst {
                    locals[dst.index()] = result;
                }
            }
            Stmt::If(cond, then, other) => {
                let taken = self.eval(func, cond, locals) != 0;
                return self.block(func, if taken { then } else { other }, locals);
            }
            Stmt::Loop { cond, body, step } => {
                return self.repeat(func, cond.as_ref(), body, step, locals);
            }
            Stmt::Break => return Flow::Break,
            Stmt::Continue => return Flow::Continue,
            Stmt::Return(value) => {
                let value = value.as_ref().map_or(0, |v| self.eval(func, v, locals));
                return Flow::Return(value);
            }
        }
        Flow::Next
    }

    /// Some blanks have passed. Here they never come in the middle of a frame.
    fn blanks(&mut self, passed: i32) -> Option<()> {
        self.blanks = Ty::U16.wrap(i64::from(self.blanks) + i64::from(passed));
        if let Some(id) = self.program.at_blank {
            self.call(id, &[self.blanks])?;
        }
        Some(())
    }

    fn repeat(
        &mut self,
        func: FuncId,
        cond: Option<&'p Expr>,
        body: &'p [Stmt],
        step: &'p [Stmt],
        locals: &mut [i32],
    ) -> Flow {
        while cond.is_none_or(|c| self.eval(func, c, locals) != 0) {
            match self.block(func, body, locals) {
                Flow::Next | Flow::Continue => {}
                Flow::Break => break,
                other => return other,
            }
            match self.block(func, step, locals) {
                Flow::Next => {}
                other => return other,
            }
        }
        Flow::Next
    }

    fn eval(&self, func: FuncId, expr: &Expr, locals: &[i32]) -> i32 {
        let eval = |e: &Expr| self.eval(func, e, locals);
        match expr {
            Expr::Const(value, _) => *value,
            Expr::Local(id) => locals[id.index()],
            Expr::Global(id) => self.globals[id.index()][0],
            Expr::Elem(id, index) => self.globals[id.index()][eval(index) as usize],
            Expr::Table(id, index) => self.program.tables[id.index()].data[eval(index) as usize],
            Expr::Unary(op, a) => {
                let ty = self.program.type_of(&self.program.funcs[func.index()], a);
                unary(*op, ty, eval(a))
            }
            Expr::Binary(op, ty, a, b) => binary(*op, *ty, eval(a), eval(b)),
            Expr::Compare(op, _, a, b) => i32::from(compare(*op, eval(a), eval(b))),
            Expr::Logic(LogicOp::And, a, b) => i32::from(eval(a) != 0 && eval(b) != 0),
            Expr::Logic(LogicOp::Or, a, b) => i32::from(eval(a) != 0 || eval(b) != 0),
            Expr::Cast(ty, a) => ty.wrap(i64::from(eval(a))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_point_rounds_down_and_division_truncates() {
        let half = 0x8000;
        assert_eq!(binary(BinOp::FixMul, Ty::I32, -1, half), -1);
        assert_eq!(binary(BinOp::FixDiv, Ty::I32, 0x1_0000, 0x2_0000), half);
        assert_eq!(binary(BinOp::Div, Ty::I16, -7, 2), -3);
        assert_eq!(binary(BinOp::Rem, Ty::I16, -7, 2), -1);
        assert_eq!(binary(BinOp::Div, Ty::I16, 7, 0), 0);
    }

    #[test]
    fn arithmetic_wraps_at_the_type() {
        assert_eq!(binary(BinOp::Add, Ty::U8, 250, 10), 4);
        assert_eq!(binary(BinOp::Sub, Ty::U16, 0, 1), 65535);
        assert_eq!(unary(UnOp::Neg, Ty::I16, -32768), -32768);
        assert_eq!(unary(UnOp::Not, Ty::U8, 1), 254);
    }
}
