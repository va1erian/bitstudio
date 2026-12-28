//! What the compiler adds to a program: a frame of it, and the loop that runs them.

use rivet_mir::{CmpOp, Expr, Func, FuncId, GlobalId, HalOp, LocalId, Stmt, Ty};
use rivet_syntax::ast::{File, Item};

use crate::collect;
use crate::context::{Context, START, Symbol};
use crate::parts::Parts;

/// The numbers of the functions `wanted` chooses, in source order.
fn chosen(trees: &[File], wanted: fn(&Item) -> bool) -> Vec<Stmt> {
    let items = trees
        .iter()
        .flat_map(|f| &f.items)
        .filter(|item| collect::is_function(item));
    items
        .enumerate()
        .filter(|(_, item)| wanted(item))
        .map(|(index, _)| Stmt::Call(None, FuncId(index as u16), Vec::new()))
        .collect()
}

/// A new frame, the systems, and the drawing.
pub fn frame(cx: &Context<'_>, trees: &[File]) -> Func {
    let call = |name| Stmt::Call(None, prelude(cx, name), Vec::new());
    let mut body = Vec::new();
    if cx.testing.is_some() {
        // The test goes on here, between two frames.
        let nothing = || Expr::Const(0, Ty::U16);
        let args = vec![nothing(), nothing()];
        body.push(Stmt::Hal(None, HalOp::TestTurn, args));
    }
    body.push(call("__frame"));
    body.extend(chosen(trees, |item| matches!(item, Item::System(..))));
    body.push(call("__draw"));
    plain(collect::STEP, Vec::new(), body)
}

/// The bodies of `on start`, then forever: a frame, and the scripts that wait. A test
/// begins instead of `on start`.
pub fn main_loop(cx: &Context<'_>, step: FuncId) -> Func {
    let mut body = match cx.symbol(START) {
        Some(Symbol::Event(_)) if cx.testing.is_some() => Vec::new(),
        Some(start @ Symbol::Event(_)) => calls(cx, start, &[]),
        _ => unreachable!("the prelude declares {START}"),
    };
    let scripts: Vec<Vec<Stmt>> = {
        let scripts = cx.scripts.iter();
        scripts.map(|s| calls(cx, s.runs, &s.with)).collect()
    };
    let mut frame = vec![Stmt::Call(None, step, Vec::new())];
    let mut locals = Vec::new();
    // A test calls functions as a script does, also where the game has none.
    if !scripts.is_empty() || cx.testing.is_some() {
        locals.push(Ty::U16);
        frame.extend(run_scripts(cx, scripts, LocalId(0)));
    }
    body.push(Stmt::Loop {
        cond: None,
        body: frame,
        step: Vec::new(),
    });
    plain("main", locals, body)
}

/// Runs the scripts that wait, one after the other.
fn run_scripts(cx: &Context<'_>, scripts: Vec<Vec<Stmt>>, chosen: LocalId) -> [Stmt; 2] {
    let is = |op, what: Expr, value: usize| {
        let value = Expr::Const(value as i32, Ty::U16);
        Expr::Compare(op, Ty::U16, what.into(), value.into())
    };
    let next = prelude(cx, "__next_script");
    let mut body = vec![Stmt::Call(Some(chosen), next, Vec::new())];
    body.extend(scripts.into_iter().enumerate().map(|(index, call)| {
        let this = is(CmpOp::Eq, Expr::Local(chosen), index + 1);
        Stmt::If(this, call, Vec::new())
    }));
    let all = Stmt::Loop {
        cond: Some(is(CmpOp::Ne, Expr::Global(global(cx, "__waiting")), 0)),
        body,
        step: Vec::new(),
    };
    let done = Stmt::SetGlobal(global(cx, "__scripted"), Expr::Const(0, Ty::U8));
    [all, done]
}

/// The calls that running a function or an event comes to.
fn calls(cx: &Context<'_>, symbol: Symbol, with: &[(i32, Ty)]) -> Vec<Stmt> {
    let args = || with.iter().map(|&(part, ty)| Expr::Const(part, ty));
    let call = |id: FuncId| Stmt::Call(None, id, args().collect());
    match symbol {
        Symbol::Function(id) => vec![call(cx.functions[id].id)],
        Symbol::Event(id) => cx.events[id].handlers.iter().copied().map(call).collect(),
        _ => unreachable!("a script is a function or an event"),
    }
}

/// The number of a variable of the prelude.
pub fn global(cx: &Context<'_>, name: &str) -> GlobalId {
    match cx.symbol(name) {
        Some(Symbol::Global(_, Parts::One(id), None)) => id,
        _ => unreachable!("the prelude declares {name}"),
    }
}

/// The number of a function of the prelude.
pub fn prelude(cx: &Context<'_>, name: &str) -> FuncId {
    match cx.symbol(name) {
        Some(Symbol::Function(id)) => cx.functions[id].id,
        _ => unreachable!("the prelude declares {name}"),
    }
}

fn plain(name: &str, locals: Vec<Ty>, body: Vec<Stmt>) -> Func {
    Func {
        name: name.into(),
        params: 0,
        locals,
        ret: None,
        body,
    }
}
