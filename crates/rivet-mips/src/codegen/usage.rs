//! How often each local of a function is used, and what the function calls.

use rivet_mir::{Expr, Func, LocalId, Stmt, is_outer_half};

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
                    // The two halves of a query are one loop.
                    let inner = depth + u32::from(!is_outer_half(body));
                    if let Some(cond) = cond {
                        self.expr(cond, inner);
                    }
                    self.block(body, inner);
                    self.block(step, inner);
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

#[cfg(test)]
mod tests {
    use rivet_mir::{BinOp, CmpOp, Expr, Func, LocalId, Stmt, Ty};

    use super::Usage;

    /// `while a < b { body }`.
    fn repeated(a: LocalId, b: Expr, body: Vec<Stmt>) -> Stmt {
        let below = Expr::Compare(CmpOp::Lt, Ty::U16, Expr::Local(a).into(), b.into());
        Stmt::Loop {
            cond: Some(below),
            body,
            step: Vec::new(),
        }
    }

    #[test]
    fn a_loop_in_two_halves_counts_once() {
        let [group, slot, end, seen, turn] = [0, 1, 2, 3, 4].map(LocalId);
        let number = |value| Expr::Const(value, Ty::U16);
        let of = |op, a: Expr, b| Expr::Binary(op, Ty::U16, a.into(), number(b).into());
        let see = || vec![Stmt::SetLocal(seen, number(0))];
        let first = of(BinOp::Shl, Expr::Local(group), 3);
        let slots = vec![
            Stmt::SetLocal(end, of(BinOp::Add, first.clone(), 8)),
            Stmt::SetLocal(slot, first),
            repeated(slot, Expr::Local(end), see()),
        ];
        let wanted = Expr::Const(1, Ty::U8);
        let query = vec![Stmt::If(wanted, slots, Vec::new())];
        let func = Func {
            name: "query".into(),
            params: 0,
            locals: vec![Ty::U16; 5],
            ret: None,
            body: vec![
                repeated(group, number(9), query),
                repeated(turn, number(9), see()),
            ],
        };
        let weights = Usage::of(&func).weights;
        assert_eq!(weights[seen.index()], 2 * weights[turn.index()]);
    }
}
