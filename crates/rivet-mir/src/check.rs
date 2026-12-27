//! Looks for what the node types cannot rule out: numbers that no value of
//! their type can hold. A front end that makes one has a mistake, which a
//! backend would report without a position, or not at all.

use crate::{Expr, Program, Stmt, Ty};

impl Program {
    /// The first constant, initial value or table entry that is out of range
    /// for its type, described with where it is.
    pub fn out_of_range(&self) -> Option<String> {
        let data = self
            .globals
            .iter()
            .map(|g| (&g.name, g.ty, &g.init))
            .chain(self.tables.iter().map(|t| (&t.name, t.ty, &t.data)));
        for (name, ty, values) in data {
            if let Some(value) = values.iter().find(|&&v| !fits(v, ty)) {
                return Some(format!("{value} in `{name}` is not a {ty:?}"));
            }
        }
        self.funcs.iter().find_map(|func| {
            let (value, ty) = in_statements(&func.body)?;
            Some(format!("{value} in `{}` is not a {ty:?}", func.name))
        })
    }
}

fn fits(value: i32, ty: Ty) -> bool {
    ty.wrap(value.into()) == value
}

fn in_statements(body: &[Stmt]) -> Option<(i32, Ty)> {
    body.iter().find_map(|statement| match statement {
        Stmt::SetLocal(_, value) | Stmt::SetGlobal(_, value) => in_expr(value),
        Stmt::SetElem(_, index, value) => in_expr(index).or_else(|| in_expr(value)),
        Stmt::Call(_, _, args) | Stmt::Hal(_, _, args) => args.iter().find_map(in_expr),
        Stmt::If(test, then, other) => in_expr(test)
            .or_else(|| in_statements(then))
            .or_else(|| in_statements(other)),
        Stmt::Loop { cond, body, step } => cond
            .as_ref()
            .and_then(in_expr)
            .or_else(|| in_statements(body))
            .or_else(|| in_statements(step)),
        Stmt::Return(value) => value.as_ref().and_then(in_expr),
        Stmt::Line(_) | Stmt::Break | Stmt::Continue | Stmt::Fail(_) => None,
    })
}

fn in_expr(expr: &Expr) -> Option<(i32, Ty)> {
    match expr {
        Expr::Const(value, ty) => (!fits(*value, *ty)).then_some((*value, *ty)),
        Expr::Local(_) | Expr::Global(_) => None,
        Expr::Elem(_, inner)
        | Expr::Table(_, inner)
        | Expr::Unary(_, inner)
        | Expr::Cast(_, inner) => in_expr(inner),
        Expr::Binary(_, _, a, b) | Expr::Compare(_, _, a, b) | Expr::Logic(_, a, b) => {
            in_expr(a).or_else(|| in_expr(b))
        }
    }
}
