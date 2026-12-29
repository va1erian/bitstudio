//! The windows of a spotlight, as a program that writes them itself could.
//! `rivet-project` compares what they show with a Super Nintendo.

mod common;

use common::*;
use rivet_machine::Machine;
use rivet_mir::{HalOp, Program, Stmt, Ty};

const ZEROS: usize = 224;

/// After 224 zeros, the widths 1 to 300. The backdrop is white.
fn program(body: Vec<Stmt>) -> Program {
    let mut program = once(&[Ty::U16], body);
    program.assets.lines = std::iter::repeat_n(0, ZEROS).chain(1..=300).collect();
    program.assets.palette = vec![0x7FFF];
    program
}

fn spans(window: i32, y: i32, count: i32, from: i32, [x, left, right]: [i32; 3]) -> Stmt {
    hal(HalOp::Spans, &[window, y, count, from, x, left, right])
}

fn whole(window: i32) -> Stmt {
    spans(window, 0, 224, 0, [0, 0, 320])
}

fn on(on: i32) -> Stmt {
    hal(HalOp::Spotlight, &[on])
}

/// The first of red, green and blue in a line of the picture.
fn row(machine: &dyn Machine, y: usize) -> Vec<u8> {
    let row = &machine.picture()[y * 320 * 4..][..320 * 4];
    row.iter().step_by(4).copied().collect()
}

/// How many pixels are half as bright, and where the first is.
fn dim(row: &[u8]) -> (usize, Option<usize>) {
    let dim = |&(_, level): &(usize, &u8)| *level == 123;
    let mut found = row.iter().enumerate().filter(dim).map(|(x, _)| x);
    let first = found.next();
    (first.map_or(0, |_| 1 + found.count()), first)
}

#[test]
fn what_is_in_one_of_the_windows_is_half_as_bright() {
    let mut machine = machine(&program(vec![
        whole(0),
        spans(1, 0, 224, 224, [100, 90, 320]),
        on(1),
        end_frame(),
        on(0),
        end_frame(),
        // Those of the first frame still hold.
        on(1),
    ]));
    step(&mut machine);
    // Line 20 is bright from 90 to 121, line 5 from 94 to 106.
    assert_eq!(dim(&row(&machine, 20)), (320 - 31, Some(0)));
    assert_eq!(dim(&row(&machine, 5)), (320 - 12, Some(0)));
    assert!(row(&machine, 5)[94..106].iter().all(|&level| level == 255));
    step(&mut machine);
    assert_eq!(dim(&row(&machine, 20)).0, 0);
    step(&mut machine);
    assert_eq!(dim(&row(&machine, 20)).0, 320 - 31);
    machine.reset();
    step(&mut machine);
    assert_eq!(dim(&row(&machine, 5)).0, 320 - 12);
}

#[test]
fn what_does_not_fit_is_an_error() {
    let cases = [
        (spans(3, 0, 224, 0, [0; 3]), "there is no window 3"),
        (
            spans(0, 1, 224, 0, [0; 3]),
            "224 lines from 1 leave the picture",
        ),
        (
            spans(0, 0, 224, 0, [0, 0, 321]),
            "the pixels 0 to 321 leave the picture",
        ),
        (
            spans(0, 0, 224, 400, [0; 3]),
            "there are no 224 widths from 400",
        ),
        (
            spans(0, 0, 9, 1, [0; 3]),
            "a window cannot be 0 pixels to each side",
        ),
        (
            spans(0, 0, 1, 224 + 255, [0; 3]),
            "a window cannot be 256 pixels to each side",
        ),
        (
            spans(1, 0, 223, 0, [0; 3]),
            "the frame left out line 223 of window 1",
        ),
        // The third is the first on other lines.
        (
            spans(2, 5, 219, 0, [0; 3]),
            "the frame left out line 0 of window 0",
        ),
    ];
    for (stmt, message) in cases {
        let mut machine = machine(&program(vec![stmt]));
        let error = machine.step(Default::default()).expect_err(message);
        assert!(error.0.contains(message), "{error}, not {message}");
    }
}
