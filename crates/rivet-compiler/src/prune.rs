//! Removes what a program does not use, and finds recursion.

use rivet_mir::{Expr, Func, FuncId, GlobalId, Program, Stmt, TableId};

/// The first circle of functions calling each other, ending where it begins.
pub fn recursion(funcs: &[Func]) -> Option<Vec<FuncId>> {
    let mut done = vec![false; funcs.len()];
    let mut path = Vec::new();
    (0..funcs.len()).find_map(|index| search(funcs, FuncId(index as u16), &mut path, &mut done))
}

fn search(
    funcs: &[Func],
    id: FuncId,
    path: &mut Vec<FuncId>,
    done: &mut [bool],
) -> Option<Vec<FuncId>> {
    if let Some(start) = path.iter().position(|other| *other == id) {
        return Some(path[start..].iter().copied().chain([id]).collect());
    }
    if std::mem::replace(&mut done[id.index()], true) {
        return None;
    }
    path.push(id);
    let mut found = None;
    for stmt in &funcs[id.index()].body {
        visit_stmt(stmt, &mut |stmt| {
            if let Stmt::Call(_, callee, _) = stmt
                && found.is_none()
            {
                found = search(funcs, *callee, path, done);
            }
        });
    }
    path.pop();
    found
}

/// Calls `see` for a statement and those inside it.
fn visit_stmt(stmt: &Stmt, see: &mut impl FnMut(&Stmt)) {
    see(stmt);
    match stmt {
        Stmt::If(_, then, other) => then.iter().chain(other).for_each(|s| visit_stmt(s, see)),
        Stmt::Loop { body, step, .. } => {
            body.iter().chain(step).for_each(|s| visit_stmt(s, see));
        }
        _ => {}
    }
}

/// New numbers for what is kept.
struct Kept(Vec<Option<u16>>);

impl Kept {
    fn new(used: &[bool]) -> Kept {
        let mut next = 0;
        let number = |used: &bool| {
            used.then(|| {
                next += 1;
                next - 1
            })
        };
        Kept(used.iter().map(number).collect())
    }

    fn get(&self, old: u16) -> u16 {
        self.0[usize::from(old)].expect("only used things are referred to")
    }

    fn retain<T>(&self, items: &mut Vec<T>) {
        let mut index = 0;
        items.retain(|_| {
            index += 1;
            self.0[index - 1].is_some()
        });
    }
}

/// Removes functions that cannot run, and the variables and tables that only
/// they used.
pub fn unused(program: &mut Program) {
    let mut funcs = vec![false; program.funcs.len()];
    let mut waiting = vec![program.entry];
    while let Some(id) = waiting.pop() {
        if std::mem::replace(&mut funcs[id.index()], true) {
            continue;
        }
        for stmt in &program.funcs[id.index()].body {
            visit_stmt(stmt, &mut |stmt| {
                if let Stmt::Call(_, callee, _) = stmt {
                    waiting.push(*callee);
                }
            });
        }
    }
    let funcs = Kept::new(&funcs);
    funcs.retain(&mut program.funcs);

    let mut globals = vec![false; program.globals.len()];
    let mut tables = vec![false; program.tables.len()];
    for func in &mut program.funcs {
        rename(
            &mut func.body,
            &mut Rename {
                func: &mut |_| {},
                global: &mut |id| globals[id.index()] = true,
                table: &mut |id| tables[id.index()] = true,
            },
        );
    }
    let globals = Kept::new(&globals);
    let tables = Kept::new(&tables);
    globals.retain(&mut program.globals);
    tables.retain(&mut program.tables);
    for func in &mut program.funcs {
        rename(
            &mut func.body,
            &mut Rename {
                func: &mut |id| id.0 = funcs.get(id.0),
                global: &mut |id| id.0 = globals.get(id.0),
                table: &mut |id| id.0 = tables.get(id.0),
            },
        );
    }
    program.entry.0 = funcs.get(program.entry.0);
}

/// Visits, and may change, every reference in a function.
struct Rename<'f> {
    func: &'f mut dyn FnMut(&mut FuncId),
    global: &'f mut dyn FnMut(&mut GlobalId),
    table: &'f mut dyn FnMut(&mut TableId),
}

fn rename(body: &mut [Stmt], to: &mut Rename<'_>) {
    for stmt in body {
        match stmt {
            Stmt::Line(_) | Stmt::Break | Stmt::Continue | Stmt::Return(None) => {}
            Stmt::SetLocal(_, value) | Stmt::Return(Some(value)) => rename_expr(value, to),
            Stmt::SetGlobal(id, value) => {
                (to.global)(id);
                rename_expr(value, to);
            }
            Stmt::SetElem(id, index, value) => {
                (to.global)(id);
                rename_expr(index, to);
                rename_expr(value, to);
            }
            Stmt::Call(_, id, args) => {
                (to.func)(id);
                args.iter_mut().for_each(|a| rename_expr(a, to));
            }
            Stmt::Hal(_, _, args) => args.iter_mut().for_each(|a| rename_expr(a, to)),
            Stmt::If(condition, then, other) => {
                rename_expr(condition, to);
                rename(then, to);
                rename(other, to);
            }
            Stmt::Loop { cond, body, step } => {
                cond.iter_mut().for_each(|c| rename_expr(c, to));
                rename(body, to);
                rename(step, to);
            }
        }
    }
}

fn rename_expr(expr: &mut Expr, to: &mut Rename<'_>) {
    match expr {
        Expr::Const(..) | Expr::Local(_) => {}
        Expr::Global(id) => (to.global)(id),
        Expr::Elem(id, index) => {
            (to.global)(id);
            rename_expr(index, to);
        }
        Expr::Table(id, index) => {
            (to.table)(id);
            rename_expr(index, to);
        }
        Expr::Unary(_, a) | Expr::Cast(_, a) => rename_expr(a, to),
        Expr::Binary(_, _, a, b) | Expr::Compare(_, _, a, b) | Expr::Logic(_, a, b) => {
            rename_expr(a, to);
            rename_expr(b, to);
        }
    }
}
