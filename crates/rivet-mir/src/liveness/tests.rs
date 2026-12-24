use super::*;
use crate::{BinOp, CmpOp, FuncId, Ty};

fn local(id: u16) -> Expr {
    Expr::Local(LocalId(id))
}

fn set(id: u16, value: Expr) -> Stmt {
    Stmt::SetLocal(LocalId(id), value)
}

fn call(arg: u16) -> Stmt {
    Stmt::Call(None, FuncId(0), vec![local(arg)])
}

fn number(value: i32) -> Expr {
    Expr::Const(value, Ty::U8)
}

fn plus(a: Expr, b: Expr) -> Expr {
    Expr::Binary(BinOp::Add, Ty::U8, Box::new(a), Box::new(b))
}

fn below(a: Expr, b: Expr) -> Expr {
    Expr::Compare(CmpOp::Lt, Ty::U8, Box::new(a), Box::new(b))
}

fn look(params: u16, locals: usize, body: Vec<Stmt>) -> Liveness {
    Liveness::of(&Func {
        name: "test".into(),
        params,
        locals: vec![Ty::U8; locals],
        ret: None,
        body,
    })
}

fn members(set: &LocalSet) -> Vec<u16> {
    set.iter().map(|id| id.0).collect()
}

#[test]
fn values_needed_one_after_the_other_do_not_conflict() {
    let found = look(
        0,
        2,
        vec![set(0, number(1)), call(0), set(1, number(2)), call(1)],
    );
    assert_eq!(members(&found.conflicts[0]), []);
    assert_eq!(members(&found.across_calls[0]), []);
}

#[test]
fn a_copy_conflicts_only_if_one_of_them_changes() {
    let copy = vec![set(0, number(1)), set(1, local(0)), call(0), call(1)];
    let found = look(0, 2, copy.clone());
    assert_eq!(members(&found.conflicts[0]), []);
    assert_eq!(members(&found.across_calls[0]), [1]);
    let mut changed = copy;
    changed.insert(2, set(1, number(3)));
    assert_eq!(members(&look(0, 2, changed).conflicts[0]), [1]);
}

#[test]
fn parameters_conflict_even_if_unused() {
    let found = look(2, 3, vec![call(1), set(2, number(1)), call(2)]);
    assert_eq!(members(&found.conflicts[0]), [1]);
    assert_eq!(members(&found.conflicts[2]), []);
}

/// What a later round reads is needed until the end of this one.
#[test]
fn a_loop_keeps_what_the_next_round_needs() {
    let body = vec![
        call(2),
        set(3, plus(local(1), number(1))),
        call(3),
        set(3, number(0)),
    ];
    let found = look(
        3,
        4,
        vec![
            Stmt::Loop {
                cond: Some(below(local(0), number(9))),
                body,
                step: vec![set(0, plus(local(0), number(1)))],
            },
            call(3),
        ],
    );
    assert_eq!(members(&found.across_calls[0]), [0, 1, 2]);
    assert_eq!(members(&found.across_calls[1]), [0, 1, 2]);
    assert_eq!(members(&found.across_calls[2]), []);
}

/// A value read only after a loop without a condition is needed in every
/// round, since any may be the last.
#[test]
fn a_break_leads_behind_the_loop_and_a_continue_to_the_step() {
    let body = vec![
        call(1),
        Stmt::If(local(1), vec![Stmt::Break], vec![]),
        call(1),
        Stmt::If(local(1), vec![Stmt::Continue], vec![Stmt::Return(None)]),
        call(3),
    ];
    let step = vec![set(1, local(2))];
    let ends = Stmt::Loop {
        cond: None,
        body,
        step,
    };
    let found = look(4, 4, vec![ends, call(0)]);
    assert_eq!(members(&found.across_calls[0]), [0, 1, 2]);
    assert_eq!(members(&found.across_calls[1]), [0, 1, 2]);
    // Nothing gets here, but it is read as if something might.
    assert_eq!(members(&found.across_calls[2]), [0, 2]);
}

/// Loops in loops take no more than one more look at each level.
#[test]
fn deeply_nested_loops_are_no_trouble() {
    let mut body = vec![call(0)];
    for _ in 0..60 {
        body = vec![Stmt::Loop {
            cond: Some(local(1)),
            body,
            step: vec![],
        }];
    }
    let found = look(2, 2, body);
    assert_eq!(members(&found.across_calls[0]), [0, 1]);
}
