//! Lines of the picture with a colour or a scroll of their own.

mod common;

use common::*;
use rivet_machine::Machine;
use rivet_mir::{HalOp, Program, Stmt, Target, Ty};

const BACKDROP: i32 = 0;
const BACK: i32 = 1;
const FRONT: i32 = 2;
const HEIGHT: usize = 224;

/// Where the pool of [`program`] counts 0, 1, 2 and so on.
const COUNT: i32 = 224;

/// 224 zeros, then 0..=255. Tile 1 is solid white.
fn program(body: Vec<Stmt>) -> Program {
    let mut program = once(&[Ty::U16], body);
    program.assets.lines = std::iter::repeat_n(0, HEIGHT).chain(0..256).collect();
    program.assets.palette = vec![0, 0x7FFF];
    program.assets.tiles = vec![0; 32];
    program.assets.tiles.extend([0x11; 32]);
    program
}

fn lines(channel: i32, y: i32, count: i32, from: i32, add: i32) -> Stmt {
    hal(HalOp::Lines, &[channel, y, count, from, add])
}

fn fill(channel: i32, value: i32) -> Stmt {
    lines(channel, 0, HEIGHT as i32, 0, value)
}

fn show(body: Vec<Stmt>) -> Vec<u8> {
    let mut vm = machine(&program(body));
    step(&mut vm);
    vm.picture().to_vec()
}

/// Line `y`, as whether each pixel is white.
fn white(picture: &[u8], y: usize) -> Vec<bool> {
    let row = &picture[y * 320 * 4..][..320 * 4];
    row.as_chunks::<4>()
        .0
        .iter()
        .map(|p| *p == [255; 4])
        .collect()
}

/// The first white pixel of line `y`.
fn first_white(picture: &[u8], y: usize) -> Option<usize> {
    white(picture, y).iter().position(|white| *white)
}

/// The colour of line `y`, which must have only one.
fn plain(picture: &[u8], y: usize) -> [u8; 4] {
    let row = picture[y * 320 * 4..][..320 * 4].as_chunks::<4>().0;
    assert!(row.iter().all(|p| *p == row[0]), "line {y} is one colour");
    row[0]
}

/// A red as the machine shows it.
fn red(level: u8) -> [u8; 4] {
    [level << 3 | level >> 2, 0, 0, 255]
}

/// A white cell of `layer`.
fn cell(layer: i32, x: i32, y: i32) -> Stmt {
    let value = i32::from(Target::Pc.cell(1, 0));
    hal(HalOp::SetCell, &[layer, x, y, value])
}

#[test]
fn every_line_has_its_own_backdrop() {
    // 31 steps of red, then full red.
    let picture = show(vec![fill(BACKDROP, 31), lines(BACKDROP, 0, 31, COUNT, 0)]);
    for y in 0..HEIGHT {
        assert_eq!(plain(&picture, y), red(y.min(31) as u8), "line {y}");
    }
}

#[test]
fn a_backdrop_line_shows_only_where_nothing_covers_it() {
    let picture = show(vec![cell(0, 2, 1), fill(BACKDROP, 31)]);
    let covered: Vec<usize> = (0..320).filter(|&x| white(&picture, 8)[x]).collect();
    assert_eq!(covered, (16..24).collect::<Vec<_>>());
    assert_eq!(plain(&picture, 7), red(31));
}

#[test]
fn lines_dim_with_the_picture() {
    let picture = show(vec![fill(BACKDROP, 31), hal(HalOp::Fade, &[5])]);
    assert_eq!(plain(&picture, 100), [85, 0, 0, 255]);
}

#[test]
fn every_line_scrolls_on_its_own_and_the_other_layer_does_not() {
    let column = |layer| (0..32).map(move |y| cell(layer, 10, y));
    let mut body: Vec<Stmt> = column(1).collect();
    body.extend([fill(FRONT, -3), lines(FRONT, 100, 60, COUNT, 0)]);
    let picture = show(body.clone());
    // As with `Scroll`, a larger x moves the picture left.
    for y in 0..HEIGHT {
        let moved = if (100..160).contains(&y) {
            80 - (y - 100)
        } else {
            83
        };
        assert_eq!(first_white(&picture, y), Some(moved), "line {y}");
    }
    body = column(0).collect();
    body.push(fill(FRONT, -3));
    assert_eq!(first_white(&show(body), 0), Some(80));
}

#[test]
fn a_layer_with_lines_keeps_its_vertical_scroll_only() {
    let picture = show(vec![
        cell(0, 10, 2),
        fill(BACK, 8),
        hal(HalOp::Scroll, &[0, 40, 6]),
    ]);
    assert_eq!(first_white(&picture, 9), None);
    assert_eq!(first_white(&picture, 10), Some(72));
    assert_eq!(first_white(&picture, 17), Some(72));
    assert_eq!(first_white(&picture, 18), None);
}

#[test]
fn lines_stay_until_they_are_written_again() {
    let program = program(vec![
        fill(BACKDROP, 31),
        end_frame(),
        // Entry 0 of the palette no longer shows.
        hal(HalOp::SetColor, &[0, 1]),
        end_frame(),
        fill(BACKDROP, 7),
    ]);
    let mut vm = machine(&program);
    for level in [31, 31, 7, 7] {
        step(&mut vm);
        assert_eq!(plain(vm.picture(), 223), red(level));
    }
    vm.reset();
    step(&mut vm);
    assert_eq!(plain(vm.picture(), 0), red(31));
}

#[test]
fn a_run_of_no_lines_is_nothing() {
    let picture = show(vec![lines(BACKDROP, 224, 0, 480, 9)]);
    assert_eq!(plain(&picture, 0), red(0));
}

#[test]
fn what_does_not_fit_is_an_error() {
    let cases = [
        (lines(3, 0, 224, 0, 0), "there is no channel for lines 3"),
        (lines(0, 1, 224, 0, 0), "224 lines from 1 leave the picture"),
        (
            lines(0, 65535, 1, 0, 0),
            "1 lines from 65535 leave the picture",
        ),
        (
            lines(0, 0, 2, 479, 0),
            "there are no 2 values for lines from 479",
        ),
        (
            lines(0, 0, 65535, 65535, 0),
            "there are no 65535 values for lines from 65535",
        ),
        (
            lines(1, 0, 223, 0, 0),
            "the frame left out line 223 of channel 1",
        ),
        (
            lines(2, 5, 219, 0, 0),
            "the frame left out line 0 of channel 2",
        ),
    ];
    for (statement, message) in cases {
        assert_eq!(failure(&program(vec![statement])), message);
    }
}
