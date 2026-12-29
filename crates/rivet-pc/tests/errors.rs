//! Programs that fail, and programs that cannot be built.

mod common;

use common::*;
use rivet_machine::{Machine, Pad};
use rivet_mir::assets::Canvas;
use rivet_mir::{Expr, GlobalId, HalOp, SourceLine, Stmt, TableId, Target, Ty};
use rivet_pc::build;

fn line(line: u32) -> Stmt {
    Stmt::Line(SourceLine { file: 0, line })
}

fn grid(body: Vec<Stmt>) -> rivet_mir::Program {
    let mut program = once(&[Ty::U16], body);
    program.globals = vec![array("grid", Ty::U8, 8, &[])];
    program.tables = vec![table("waves", Ty::U8, &[1, 2])];
    program
}

#[test]
fn an_index_out_of_range_names_the_line_and_array() {
    let store = |i| Stmt::SetElem(GlobalId(0), c(i, Ty::U16), c(1, Ty::U8));
    let program = grid(vec![line(10), store(7), line(12), store(9)]);
    assert_eq!(
        failure(&program),
        "file.rv:12: index 9 is out of range for `grid` (8 elements)"
    );
    let load = Expr::Table(TableId(0), Box::new(c(2, Ty::U16)));
    let program = grid(vec![line(3), log(cast(Ty::I32, load))]);
    assert_eq!(
        failure(&program),
        "file.rv:3: index 2 is out of range for `waves` (2 elements)"
    );
}

#[test]
fn a_line_inside_a_block_does_not_apply_after_it() {
    let elem = Expr::Elem(GlobalId(0), Box::new(c(8, Ty::U16)));
    let program = grid(vec![
        line(1),
        Stmt::If(c(0, Ty::U8), vec![line(2), log(int(1))], Vec::new()),
        log(cast(Ty::I32, elem)),
    ]);
    assert!(failure(&program).starts_with("file.rv:1: "));
}

/// The library cuts shapes to the canvas, but a file may ask for anything.
#[test]
fn canvas_calls_out_of_range_are_errors_or_ignored() {
    use HalOp::{CanvasEdge, ClearCanvas, FillCanvas, FlipCanvas, ShowCanvas};
    let with = |canvas, calls: &[(HalOp, &[i32])]| {
        let calls = calls.iter().map(|(op, args)| hal(*op, args));
        let mut program = once(&[], calls.collect());
        program.assets.tiles = vec![0; 32 * 3];
        program.assets.canvas = canvas;
        program
    };
    let small = Canvas {
        width: 1,
        height: 1,
        first: 1,
        palette: 0,
    };
    for canvas in [small, Canvas::default()] {
        for sides in [[0, -1, 0, 5], [0, 0, 0, 9], [0, 300, 0, -300]] {
            let error = failure(&with(canvas, &[(CanvasEdge, &sides)]));
            assert!(error.contains("over the edge"), "{error}");
        }
        for ink in [FillCanvas, FlipCanvas] {
            assert!(failure(&with(canvas, &[(ink, &[16])])).contains("colour"));
        }
        assert!(failure(&with(canvas, &[(ShowCanvas, &[2, 0, 0])])).contains("layer"));
        let harmless = with(
            canvas,
            &[
                (ClearCanvas, &[]),
                (CanvasEdge, &[7, 0, 7, 0]),
                (FillCanvas, &[15]),
                (CanvasEdge, &[7, 0, 7, 0]),
                (FlipCanvas, &[15]),
                (ShowCanvas, &[1, 65535, 65535]),
            ],
        );
        let mut machine = machine(&harmless);
        step(&mut machine);
        step(&mut machine);
    }
    let extreme: &[(HalOp, &[i32])] = &[
        (CanvasEdge, &[-32768, 0, 32767, 8]),
        (CanvasEdge, &[32767, 8, -32768, 0]),
        (FillCanvas, &[1]),
        (CanvasEdge, &[-32768, 0, 32767, 8]),
        (CanvasEdge, &[32767, 8, -32768, 0]),
        (FlipCanvas, &[1]),
    ];
    step(&mut machine(&with(small, extreme)));
}

#[test]
fn an_endless_loop_is_stopped() {
    let program = once(&[], vec![line(4), forever(Vec::new())]);
    let mut vm = machine(&program);
    vm.set_budget(10_000);
    let error = vm.step([Pad::default(); 2]).expect_err("stuck");
    assert_eq!(
        error.0,
        "file.rv:4: the frame ran 10000 instructions without ending (an endless loop?)"
    );
    assert_eq!(vm.instructions(), 10_000);
}

#[test]
fn an_error_stays_until_reset() {
    let program = grid(vec![
        end_frame(),
        line(5),
        Stmt::SetElem(GlobalId(0), c(8, Ty::U16), c(1, Ty::U8)),
    ]);
    let mut vm = machine(&program);
    step(&mut vm);
    let mut audio = Vec::new();
    vm.take_audio(&mut audio);
    let first = vm.step([Pad::default(); 2]).expect_err("fails");
    assert_eq!(vm.step([Pad::default(); 2]), Err(first));
    audio.clear();
    vm.take_audio(&mut audio);
    assert!(audio.is_empty(), "a failed step makes no sound");
    vm.reset();
    step(&mut vm);
}

#[test]
fn returning_from_the_entry_function_is_an_error() {
    let program = program(vec![func("main", 0, &[], None, Vec::new())]);
    assert_eq!(
        failure(&program),
        "the program returned from its entry function"
    );
}

#[test]
fn hardware_arguments_out_of_range_are_errors() {
    let cases = [
        (hal(HalOp::SetCell, &[2, 0, 0, 0]), "there is no layer 2"),
        (hal(HalOp::Scroll, &[9, 0, 0]), "there is no layer 9"),
        (hal(HalOp::SetColor, &[176, 0]), "there is no colour 176"),
        (hal(HalOp::Pad, &[2]), "there is no player 2"),
        (hal(HalOp::Voice, &[6, 0, 0, 0]), "there is no voice 6"),
        (hal(HalOp::Voice, &[0, 5, 0, 1]), "there is no instrument 5"),
        (
            hal(HalOp::Sprite, &[0, 0, 0, 0, 0]),
            "sprite 0 has no frame 0",
        ),
    ];
    for (statement, message) in cases {
        let program = once(&[], vec![line(2), statement]);
        assert_eq!(failure(&program), format!("file.rv:2: {message}"));
    }
}

#[test]
fn inconsistent_programs_do_not_build() {
    let mut wrong_target = once(&[], Vec::new());
    wrong_target.target = Target::MegaDrive;
    let unknown_local = once(&[], vec![log(local(3))]);
    let unknown_global = once(&[], vec![log(global(0))]);
    let stray_break = once(&[], vec![Stmt::Break]);
    let mut bad_tiles = once(&[], Vec::new());
    bad_tiles.assets.tiles = vec![0; 33];
    for program in [
        wrong_target,
        unknown_local,
        unknown_global,
        stray_break,
        bad_tiles,
    ] {
        assert!(build(&program).is_err());
    }
}
