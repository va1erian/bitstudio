//! Short names for building MIR by hand.

// Each test binary uses its own part of this module.
#![allow(dead_code)]

use rivet_mir::assets::Assets;
use rivet_mir::{
    BinOp, CmpOp, Expr, Func, FuncId, Global, GlobalId, LocalId, Program, Stmt, Table, Target, Ty,
};

pub fn program(globals: Vec<Global>, tables: Vec<Table>, funcs: Vec<Func>) -> Program {
    Program {
        target: Target::Snes,
        title: "TEST".into(),
        files: vec![],
        globals,
        tables,
        entry: FuncId(funcs.len() as u16 - 1),
        at_blank: None,
        funcs,
        assets: Assets::default(),
    }
}

pub fn scalar(name: &str, ty: Ty, init: i32) -> Global {
    Global {
        name: name.into(),
        ty,
        len: None,
        init: vec![init],
    }
}

pub fn array(name: &str, ty: Ty, len: u16, init: Vec<i32>) -> Global {
    Global {
        name: name.into(),
        ty,
        len: Some(len),
        init,
    }
}

pub fn func(name: &str, params: u16, locals: Vec<Ty>, ret: Option<Ty>, body: Vec<Stmt>) -> Func {
    Func {
        name: name.into(),
        params,
        locals,
        ret,
        body,
    }
}

/// An entry that runs `body` and then stays where it is.
pub fn entry(locals: Vec<Ty>, mut body: Vec<Stmt>) -> Func {
    body.push(Stmt::Loop {
        cond: None,
        body: vec![],
        step: vec![],
    });
    func("main", 0, locals, None, body)
}

pub fn c(value: i32, ty: Ty) -> Expr {
    Expr::Const(value, ty)
}

pub fn local(i: u16) -> Expr {
    Expr::Local(LocalId(i))
}

pub fn global(i: u16) -> Expr {
    Expr::Global(GlobalId(i))
}

pub fn elem(i: u16, index: Expr) -> Expr {
    Expr::Elem(GlobalId(i), Box::new(index))
}

pub fn bin(op: BinOp, ty: Ty, a: Expr, b: Expr) -> Expr {
    Expr::Binary(op, ty, Box::new(a), Box::new(b))
}

pub fn cmp(op: CmpOp, ty: Ty, a: Expr, b: Expr) -> Expr {
    Expr::Compare(op, ty, Box::new(a), Box::new(b))
}

pub fn cast(ty: Ty, a: Expr) -> Expr {
    Expr::Cast(ty, Box::new(a))
}

/// `for (i = 0; i < count; i += 1) body` with local `i` of type `ty`.
pub fn count_up(i: u16, ty: Ty, count: i32, body: Vec<Stmt>) -> [Stmt; 2] {
    [
        Stmt::SetLocal(LocalId(i), c(0, ty)),
        Stmt::Loop {
            cond: Some(cmp(CmpOp::Lt, ty, local(i), c(count, ty))),
            body,
            step: vec![Stmt::SetLocal(
                LocalId(i),
                bin(BinOp::Add, ty, local(i), c(1, ty)),
            )],
        },
    ]
}
