//! Control flow, calls, arrays, tables and the pads.

mod common;

use common::*;
use rivet_machine::{Machine, Pad};
use rivet_mir::{
    BinOp, CmpOp, Expr, FuncId, GlobalId, HalOp, LocalId, LogicOp, Stmt, TableId, Ty, UnOp,
};

#[test]
fn loops_break_continue_and_step() {
    // Sums the odd numbers below 20, stopping at 15.
    let odd = bin(BinOp::Rem, Ty::U16, local(0), c(2, Ty::U16));
    let body = vec![
        Stmt::If(
            cmp(CmpOp::Eq, Ty::U16, odd, c(0, Ty::U16)),
            vec![Stmt::Continue],
            Vec::new(),
        ),
        Stmt::If(
            cmp(CmpOp::Gt, Ty::U16, local(0), c(15, Ty::U16)),
            vec![Stmt::Break],
            Vec::new(),
        ),
        set(1, bin(BinOp::Add, Ty::U16, local(1), local(0))),
    ];
    let mut main = vec![set(1, c(0, Ty::U16))];
    main.extend(count(0, 20, body));
    main.push(log(cast(Ty::I32, local(1))));
    main.push(log(cast(Ty::I32, local(0))));
    assert_eq!(logged(&once(&[Ty::U16, Ty::U16], main)), [64, 17]);
}

#[test]
fn logic_stops_at_the_first_decisive_operand() {
    // The table access would fail if it were evaluated.
    let element = Expr::Table(TableId(0), Box::new(local(0)));
    let guard = |op, cmp_op| {
        Expr::Logic(
            op,
            Box::new(cmp(cmp_op, Ty::U16, local(0), c(1, Ty::U16))),
            Box::new(cmp(CmpOp::Eq, Ty::U8, element.clone(), c(3, Ty::U8))),
        )
    };
    let mut program = once(
        &[Ty::U16, Ty::U8],
        vec![
            set(0, c(9, Ty::U16)),
            set(1, guard(LogicOp::And, CmpOp::Lt)),
            log(cast(Ty::I32, local(1))),
            set(1, guard(LogicOp::Or, CmpOp::Ge)),
            log(cast(Ty::I32, local(1))),
            Stmt::If(
                Expr::Unary(UnOp::IsZero, Box::new(guard(LogicOp::And, CmpOp::Lt))),
                vec![log(int(7))],
                vec![log(int(8))],
            ),
        ],
    );
    program.tables = vec![table("t", Ty::U8, &[3])];
    assert_eq!(logged(&program), [0, 1, 7]);
}

#[test]
fn calls_pass_arguments_and_return_values() {
    let add = func(
        "add",
        2,
        &[Ty::I16, Ty::I16],
        Some(Ty::I16),
        vec![Stmt::Return(Some(bin(
            BinOp::Add,
            Ty::I16,
            local(0),
            local(1),
        )))],
    );
    let bump = func(
        "bump",
        0,
        &[],
        None,
        vec![Stmt::SetGlobal(
            GlobalId(0),
            bin(BinOp::Add, Ty::I16, global(0), c(1, Ty::I16)),
        )],
    );
    let main = vec![
        set(0, c(5, Ty::I16)),
        Stmt::Call(Some(LocalId(0)), FuncId(1), vec![local(0), c(-20, Ty::I16)]),
        Stmt::Call(None, FuncId(2), Vec::new()),
        Stmt::Call(None, FuncId(2), Vec::new()),
        log(cast(Ty::I32, local(0))),
        log(cast(Ty::I32, global(0))),
        forever(vec![end_frame()]),
    ];
    let mut program = program(vec![func("main", 0, &[Ty::I16], None, main), add, bump]);
    program.globals = vec![scalar("count", Ty::I16, 40)];
    assert_eq!(logged(&program), [-15, 42]);
}

#[test]
fn arrays_keep_initial_values_and_stores() {
    let elem = |i: i32| Expr::Elem(GlobalId(0), Box::new(c(i, Ty::U16)));
    let mut program = once(
        &[],
        vec![
            Stmt::SetElem(GlobalId(0), c(3, Ty::U16), c(-7, Ty::I32)),
            log(elem(0)),
            log(elem(1)),
            log(elem(2)),
            log(elem(3)),
        ],
    );
    program.globals = vec![array("grid", Ty::I32, 4, &[10, 11])];
    assert_eq!(logged(&program), [10, 11, 0, -7]);
}

#[test]
fn state_persists_across_frames_and_reset_restarts() {
    let increment = bin(BinOp::Add, Ty::I32, global(0), int(1));
    let body = vec![
        Stmt::SetGlobal(GlobalId(0), increment),
        log(global(0)),
        end_frame(),
    ];
    let mut program = program(vec![func("main", 0, &[], None, vec![forever(body)])]);
    program.globals = vec![scalar("n", Ty::I32, 0)];
    let mut vm = machine(&program);
    for _ in 0..3 {
        step(&mut vm);
    }
    assert_eq!(vm.take_log(), ["1", "2", "3"]);
    vm.reset();
    step(&mut vm);
    assert_eq!(vm.take_log(), ["1"]);
}

#[test]
fn pads_and_end_frame_results_reach_the_program() {
    let pad =
        |local_, player| Stmt::Hal(Some(LocalId(local_)), HalOp::Pad, vec![c(player, Ty::U8)]);
    let body = vec![
        pad(0, 0),
        pad(1, 1),
        log(cast(Ty::I32, local(0))),
        log(cast(Ty::I32, local(1))),
        Stmt::Hal(Some(LocalId(2)), HalOp::EndFrame, Vec::new()),
        log(cast(Ty::I32, local(2))),
    ];
    let locals = [Ty::U16, Ty::U16, Ty::U16];
    let program = program(vec![func("main", 0, &locals, None, vec![forever(body)])]);
    let mut vm = machine(&program);
    vm.step([Pad(5), Pad(128)]).expect("runs");
    assert_eq!(vm.take_log(), ["5", "128"]);
    vm.step([Pad(64), Pad(0)]).expect("runs");
    // The first frame's EndFrame returns, then the new pads are read.
    assert_eq!(vm.take_log(), ["1", "64", "0"]);
}

#[test]
fn the_log_is_bounded() {
    let body = vec![log(int(1)), log(int(2))];
    let mut main = count(0, 2000, body).to_vec();
    main.push(forever(vec![end_frame()]));
    let program = program(vec![func("main", 0, &[Ty::U16], None, main)]);
    let mut vm = machine(&program);
    step(&mut vm);
    assert_eq!(vm.take_log().len(), 1000);
}
