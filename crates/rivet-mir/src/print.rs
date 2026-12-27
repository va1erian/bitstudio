//! A readable listing of a program, for `rivet build --emit mir` and tests.

use std::fmt::{self, Display, Formatter};

use crate::{Expr, Program, Stmt};

impl Display for Program {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(f, "program {:?} for {}", self.title, self.target.id())?;
        for global in &self.globals {
            match global.len {
                Some(len) => writeln!(f, "global {}: {:?}[{len}]", global.name, global.ty)?,
                None => writeln!(f, "global {}: {:?}", global.name, global.ty)?,
            }
        }
        for table in &self.tables {
            writeln!(
                f,
                "table {}: {:?}[{}]",
                table.name,
                table.ty,
                table.data.len()
            )?;
        }
        for func in &self.funcs {
            writeln!(f, "fn {}/{} -> {:?} {{", func.name, func.params, func.ret)?;
            Listing { program: self }.block(f, &func.body, 1)?;
            writeln!(f, "}}")?;
        }
        Ok(())
    }
}

struct Listing<'a> {
    program: &'a Program,
}

impl Listing<'_> {
    fn block(&self, f: &mut Formatter<'_>, body: &[Stmt], depth: usize) -> fmt::Result {
        body.iter().try_for_each(|stmt| self.stmt(f, stmt, depth))
    }

    fn stmt(&self, f: &mut Formatter<'_>, stmt: &Stmt, depth: usize) -> fmt::Result {
        let pad = "  ".repeat(depth);
        match stmt {
            Stmt::Line(_) => Ok(()),
            Stmt::SetLocal(id, value) => writeln!(f, "{pad}%{} = {}", id.0, self.expr(value)),
            Stmt::SetGlobal(id, value) => {
                let name = &self.program.globals[id.index()].name;
                writeln!(f, "{pad}{name} = {}", self.expr(value))
            }
            Stmt::SetElem(id, index, value) => {
                let name = &self.program.globals[id.index()].name;
                writeln!(
                    f,
                    "{pad}{name}[{}] = {}",
                    self.expr(index),
                    self.expr(value)
                )
            }
            Stmt::Call(dst, callee, args) => {
                let name = &self.program.funcs[callee.index()].name;
                writeln!(
                    f,
                    "{pad}{}{name}({})",
                    target(dst.map(|d| d.0)),
                    self.list(args)
                )
            }
            Stmt::Hal(dst, op, args) => {
                writeln!(
                    f,
                    "{pad}{}{op:?}!({})",
                    target(dst.map(|d| d.0)),
                    self.list(args)
                )
            }
            Stmt::If(cond, then, other) => {
                writeln!(f, "{pad}if {} {{", self.expr(cond))?;
                self.block(f, then, depth + 1)?;
                if !other.is_empty() {
                    writeln!(f, "{pad}}} else {{")?;
                    self.block(f, other, depth + 1)?;
                }
                writeln!(f, "{pad}}}")
            }
            Stmt::Loop { cond, body, step } => {
                let cond = cond.as_ref().map_or(String::new(), |c| self.expr(c));
                writeln!(f, "{pad}loop {cond} {{")?;
                self.block(f, body, depth + 1)?;
                if !step.is_empty() {
                    writeln!(f, "{pad}}} step {{")?;
                    self.block(f, step, depth + 1)?;
                }
                writeln!(f, "{pad}}}")
            }
            Stmt::Fail(message) => writeln!(f, "{pad}fail {message:?}"),
            Stmt::Break => writeln!(f, "{pad}break"),
            Stmt::Continue => writeln!(f, "{pad}continue"),
            Stmt::Return(None) => writeln!(f, "{pad}return"),
            Stmt::Return(Some(value)) => writeln!(f, "{pad}return {}", self.expr(value)),
        }
    }

    fn list(&self, args: &[Expr]) -> String {
        args.iter()
            .map(|a| self.expr(a))
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn expr(&self, expr: &Expr) -> String {
        let globals = &self.program.globals;
        match expr {
            Expr::Const(value, _) => value.to_string(),
            Expr::Local(id) => format!("%{}", id.0),
            Expr::Global(id) => globals[id.index()].name.clone(),
            Expr::Elem(id, index) => format!("{}[{}]", globals[id.index()].name, self.expr(index)),
            Expr::Table(id, index) => {
                format!(
                    "{}[{}]",
                    self.program.tables[id.index()].name,
                    self.expr(index)
                )
            }
            Expr::Unary(op, a) => format!("{op:?}({})", self.expr(a)),
            Expr::Binary(op, ty, a, b) => {
                format!("{op:?}.{ty:?}({}, {})", self.expr(a), self.expr(b))
            }
            Expr::Compare(op, ty, a, b) => {
                format!("{op:?}.{ty:?}({}, {})", self.expr(a), self.expr(b))
            }
            Expr::Logic(op, a, b) => format!("{op:?}({}, {})", self.expr(a), self.expr(b)),
            Expr::Cast(ty, a) => format!("{ty:?}({})", self.expr(a)),
        }
    }
}

fn target(dst: Option<u16>) -> String {
    dst.map_or(String::new(), |id| format!("%{id} = "))
}
