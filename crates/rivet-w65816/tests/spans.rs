//! The windows of a spotlight beside what else a console does. `rivet-project` compares what they
//! show with a PC.

#[path = "common/console.rs"]
mod console;

#[path = "common/program.rs"]
mod program;

use console::Console;
use program::{c, entry, program, scalar};
use rivet_emu::Snes;
use rivet_mir::{GlobalId, HalOp, Stmt, Ty};

/// All of the picture in the first window and nothing in the second, so half as bright.
fn rim_everywhere() -> Vec<Stmt> {
    let spans = |window: i32, right: i32| {
        let args = [window, 0, 224, 0, 0, 0, right];
        let args = args.into_iter().zip(HalOp::Spans.params());
        let args = args.map(|(value, &ty)| c(value, ty)).collect();
        Stmt::Hal(None, HalOp::Spans, args)
    };
    let on = Stmt::Hal(None, HalOp::Spotlight, vec![c(1, Ty::U8)]);
    vec![spans(0, 256), spans(1, 0), on]
}

/// `lda #$BEEF`, which no other part of a program has.
const MARK: [u8; 3] = [0xA9, 0xEF, 0xBE];

/// Whoever goes astray sees a red screen, all of it as bright as it can be.
#[test]
fn a_crash_is_not_dimmed() {
    let end_frame = || Stmt::Hal(None, HalOp::EndFrame, vec![]);
    let mut body = rim_everywhere();
    body.extend([end_frame(), end_frame(), end_frame()]);
    body.push(Stmt::SetGlobal(GlobalId(0), c(0xBEEF, Ty::U16)));
    let globals = vec![scalar("mark", Ty::U16, 0)];
    let program = program(globals, vec![], vec![entry(vec![], body)]);
    let mut rom = rivet_w65816::build(&program).expect("it builds").bytes;
    let at = rom.windows(3).position(|bytes| bytes == MARK);
    // BRK.
    rom[at.expect("the mark is there")] = 0;
    let mut console = Console(Snes::new(rom).expect("a console"));
    console.run(30);
    for (x, y) in [(0, 0), (128, 112), (255, 223)] {
        assert_eq!(console.pixel(x, y), [255, 0, 0], "{x}, {y}");
    }
}

/// Both have the same DMA channel. The compiler says so with a position; this is the last guard.
#[test]
fn a_spotlight_beside_a_canvas_is_refused() {
    let mut program = program(vec![], vec![], vec![entry(vec![], rim_everywhere())]);
    program.assets.canvas.width = 1;
    program.assets.canvas.height = 1;
    let refused = rivet_w65816::build(&program).expect_err("one channel for two");
    assert!(refused.to_string().contains("beside a canvas"), "{refused}");
}
