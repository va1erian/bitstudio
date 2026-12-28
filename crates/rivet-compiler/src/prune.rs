//! Removes what a program does not use, and finds recursion.

use rivet_mir::{Expr, Func, FuncId, GlobalId, Program, Stmt, TableId};

/// How many calls may be open at once. Consoles have small stacks, and so has
/// the compiler.
const MAX_CALLS: usize = 128;

/// More than [`MAX_CALLS`] functions call each other in a row: those that were
/// followed, the outermost first.
pub struct TooDeep(pub Vec<FuncId>);

/// The first circle of functions calling each other, ending where it begins.
pub fn recursion(funcs: &[Func]) -> Result<Option<Vec<FuncId>>, TooDeep> {
    // For each function that was followed to its ends, how many functions the
    // longest chain of calls from it has, itself among them; 0 for the others.
    let mut heights = vec![0; funcs.len()];
    let mut path = Vec::new();
    for index in 0..funcs.len() {
        let found = search(funcs, FuncId(index as u16), &mut path, &mut heights)?;
        if found.is_some() {
            return Ok(found);
        }
    }
    Ok(None)
}

fn search(
    funcs: &[Func],
    id: FuncId,
    path: &mut Vec<FuncId>,
    heights: &mut [usize],
) -> Result<Option<Vec<FuncId>>, TooDeep> {
    if let Some(start) = path.iter().position(|other| *other == id) {
        return Ok(Some(path[start..].iter().copied().chain([id]).collect()));
    }
    // What was followed before counts as deeply as it went then, so that the
    // order of the declarations does not matter.
    let known = heights[id.index()];
    if path.len() + known.max(1) > MAX_CALLS {
        return Err(TooDeep(path.iter().copied().chain([id]).collect()));
    }
    if known > 0 {
        return Ok(None);
    }
    // The calls are listed first: following one from inside the statements
    // would put their depth on the stack once for every call that is open.
    let mut callees = Vec::new();
    for stmt in &funcs[id.index()].body {
        visit_stmt(stmt, &mut |stmt| {
            if let Stmt::Call(_, callee, _) = stmt {
                callees.push(*callee);
            }
        });
    }
    path.push(id);
    let mut height = 1;
    for callee in callees {
        if let Some(circle) = search(funcs, callee, path, heights)? {
            return Ok(Some(circle));
        }
        height = height.max(1 + heights[callee.index()]);
    }
    path.pop();
    heights[id.index()] = height;
    Ok(None)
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

/// What [`unused`] did to the numbers of functions and variables.
pub struct Renumbering {
    funcs: Kept,
    globals: Kept,
}

impl Renumbering {
    /// The new number of the function that was `old`, if it is left.
    pub fn func(&self, old: usize) -> Option<u16> {
        self.funcs.find(old)
    }

    /// The new number of a variable, if it is left.
    pub fn global(&self, old: GlobalId) -> Option<GlobalId> {
        self.globals.find(old.index()).map(GlobalId)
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

    fn find(&self, old: usize) -> Option<u16> {
        self.0.get(old).copied().flatten()
    }

    fn retain<T>(&self, items: &mut Vec<T>) {
        let mut index = 0;
        items.retain(|_| {
            index += 1;
            self.0[index - 1].is_some()
        });
    }
}

/// Adds `by` to the numbers of the functions that `body` calls.
pub fn shift_calls(body: &mut [Stmt], by: u16) {
    rename(
        body,
        &mut Rename {
            func: &mut |id| id.0 += by,
            global: &mut |_| {},
            table: &mut |_| {},
        },
    );
}

/// Whether each function is `to` or leads to it.
pub fn leading_to(funcs: &[Func], to: FuncId) -> Vec<bool> {
    let mut leads = vec![false; funcs.len()];
    leads[to.index()] = true;
    loop {
        let mut more = false;
        for (index, func) in funcs.iter().enumerate().filter(|(i, _)| *i != to.index()) {
            let mut found = leads[index];
            for stmt in &func.body {
                visit_stmt(stmt, &mut |stmt| {
                    found |= matches!(stmt, Stmt::Call(_, id, _) if leads[id.index()]);
                });
            }
            more |= found != leads[index];
            leads[index] = found;
        }
        if !more {
            return leads;
        }
    }
}

/// Removes functions that cannot run, and the variables and tables that only
/// they used. `roots` run besides those that the program names.
pub fn unused(program: &mut Program, roots: &[FuncId]) -> Renumbering {
    let mut funcs = vec![false; program.funcs.len()];
    let mut waiting = vec![program.entry];
    waiting.extend(program.at_blank);
    waiting.extend(roots);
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
    // Those that the machine reads by itself.
    if !program.draws_maps() {
        program.assets.maps = None;
    }
    if let Some(maps) = &mut program.assets.maps {
        maps.all_mut().for_each(|id| tables[id.index()] = true);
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
    if let Some(maps) = &mut program.assets.maps {
        maps.all_mut().for_each(|id| id.0 = tables.get(id.0));
    }
    for id in [&mut program.entry]
        .into_iter()
        .chain(&mut program.at_blank)
    {
        id.0 = funcs.get(id.0);
    }
    Renumbering { funcs, globals }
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
            Stmt::Line(_) | Stmt::Break | Stmt::Continue | Stmt::Return(None) | Stmt::Fail(_) => {}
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
