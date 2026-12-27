//! How often each local of a function is used, and what the function calls.

use rivet_mir::{Expr, Func, LocalId, Stmt};

/// How much more often than the code around it a loop is taken to run.
const PER_LOOP: u32 = 8;
/// Deeper loops count like this many.
const DEEPEST: u32 = 6;

/// What a look at the text of a function tells.
#[derive(Debug, Default)]
pub struct Usage {
    /// For each local, its uses, those in loops counting more.
    pub weights: Vec<u32>,
    /// Whether anything is called.
    pub calls: bool,
    /// The most arguments of a call.
    pub arguments: usize,
}

impl Usage {
    /// Looks at one function.
    pub fn of(func: &Func) -> Usage {
        let mut usage = Usage {
            weights: vec![0; func.locals.len()],
            ..Usage::default()
        };
        usage.block(&func.body, 0);
        usage
    }

    fn local(&mut self, id: LocalId, depth: u32) {
        let weight = &mut self.weights[id.index()];
        *weight = weight.saturating_add(PER_LOOP.pow(depth.min(DEEPEST)));
    }

    fn block(&mut self, body: &[Stmt], depth: u32) {
        for stmt in body {
            match stmt {
                Stmt::Line(_)
                | Stmt::Break
                | Stmt::Continue
                | Stmt::Return(None)
                | Stmt::Fail(_) => {}
                Stmt::SetLocal(id, value) => {
                    self.local(*id, depth);
                    self.expr(value, depth);
                }
                Stmt::SetGlobal(_, value) | Stmt::Return(Some(value)) => self.expr(value, depth),
                Stmt::SetElem(_, index, value) => {
                    self.expr(index, depth);
                    self.expr(value, depth);
                }
                Stmt::Call(result, _, args) | Stmt::Hal(result, _, args) => {
                    self.calls = true;
                    self.arguments = self.arguments.max(args.len());
                    if let Some(id) = result {
                        self.local(*id, depth);
                    }
                    args.iter().for_each(|arg| self.expr(arg, depth));
                }
                Stmt::If(cond, then, other) => {
                    self.expr(cond, depth);
                    self.block(then, depth);
                    self.block(other, depth);
                }
                Stmt::Loop { cond, body, step } => {
                    if let Some(cond) = cond {
                        self.expr(cond, depth + 1);
                    }
                    self.block(body, depth + 1);
                    self.block(step, depth + 1);
                }
            }
        }
    }

    fn expr(&mut self, expr: &Expr, depth: u32) {
        match expr {
            Expr::Const(..) | Expr::Global(_) => {}
            Expr::Local(id) => self.local(*id, depth),
            Expr::Elem(_, a) | Expr::Table(_, a) | Expr::Unary(_, a) | Expr::Cast(_, a) => {
                self.expr(a, depth);
            }
            Expr::Binary(_, _, a, b) | Expr::Compare(_, _, a, b) | Expr::Logic(_, a, b) => {
                self.expr(a, depth);
                self.expr(b, depth);
            }
        }
    }
}
