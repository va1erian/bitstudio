//! The file format: round trips, corruption and a mutation fuzz.

mod common;
#[path = "differential/generate.rs"]
mod generate;

use common::*;
use rivet_machine::Machine;
use rivet_mir::assets::{Canvas, LETTERS, Lettering, MAX_LINES, PC_TILES, Piece, SpriteImage};
use rivet_mir::instruments::{FmPatch, Operator, Sample, Timbre};
use rivet_mir::{BinOp, Expr, FuncId, GlobalId, HalOp, Program, SourceLine, Stmt, Ty};
use rivet_pc::{Image, PcMachine, build};

/// A program touching every part of the format and most of the hardware.
fn rich() -> Program {
    let g = |i| Expr::Global(GlobalId(i));
    let element = Expr::Elem(GlobalId(1), Box::new(cast(Ty::U16, g(0))));
    let wrapped = bin(BinOp::Rem, Ty::U8, g(0), c(4, Ty::U8));
    let body = vec![
        Stmt::Line(SourceLine { file: 0, line: 3 }),
        Stmt::SetElem(GlobalId(1), cast(Ty::U16, wrapped), g(0)),
        log(cast(Ty::I32, element)),
        Stmt::Call(None, FuncId(1), Vec::new()),
        hal(HalOp::SetCell, &[1, 2, 3, 1]),
        hal(HalOp::Scroll, &[0, -3, 5]),
        hal(HalOp::SetColor, &[1, 31]),
        hal(HalOp::Fade, &[12]),
        hal(HalOp::Sprite, &[0, 0, 10, 10, 3]),
        hal(HalOp::Voice, &[2, 1, 900, 9]),
        hal(HalOp::DrawLetter, &[1, 40, -3]),
        hal(HalOp::ClearCanvas, &[]),
        hal(HalOp::CanvasEdge, &[7, 0, 4, 8]),
        hal(HalOp::CanvasEdge, &[1, 8, 2, 0]),
        hal(HalOp::FillCanvas, &[2]),
        hal(HalOp::ShowCanvas, &[0, 3, 3]),
        hal(HalOp::Lines, &[0, 0, 224, 1, 5]),
        hal(HalOp::Lines, &[2, 0, 200, 0, -5]),
        hal(HalOp::Lines, &[2, 200, 24, 201, 0]),
        end_frame(),
    ];
    let bump = vec![Stmt::SetGlobal(
        GlobalId(0),
        bin(BinOp::Add, Ty::U8, g(0), c(1, Ty::U8)),
    )];
    let mut program = program(vec![
        func("main", 0, &[], None, vec![forever(body)]),
        func("bump", 0, &[], None, bump),
    ]);
    program.globals = vec![scalar("n", Ty::U8, 0), array("seen", Ty::U8, 4, &[1])];
    program.tables = vec![table("t", Ty::I16, &[-1, 2])];
    program.assets.tiles = vec![0x12; 32 * 3];
    program.assets.palette = vec![0, 31, 992];
    program.assets.lettering = Lettering {
        pictures: vec![0x21; 32 * LETTERS],
        palette: 2,
        first: 1,
        tiles: 2,
        layer: None,
        tightest: None,
    };
    program.assets.canvas = Canvas {
        width: 1,
        height: 1,
        first: 1,
        palette: 1,
    };
    program.assets.lines = (0..225).collect();
    let piece = Piece {
        dx: 0,
        dy: 0,
        w: 1,
        h: 2,
        tile: 1,
    };
    program.assets.sprites = vec![SpriteImage {
        width: 8,
        height: 16,
        palette: 1,
        frames: vec![vec![piece]],
    }];
    program.assets.instruments = instruments();
    program
}

fn instruments() -> Vec<Timbre> {
    let operator = Operator {
        attack: 31,
        decay: 12,
        sustain: 3,
        fade: 8,
        release: 7,
        level: 20,
        multiple: 2,
        detune: -3,
        scaling: 1,
    };
    let patch = FmPatch {
        algorithm: 4,
        feedback: 5,
        operators: [operator; 4],
    };
    let sample = Sample {
        samples: (-50..50).collect(),
        rate: 8000,
        root: 960,
        repeat: Some(0),
        release: 3,
    };
    vec![Timbre::Noise, Timbre::Patch(patch), Timbre::Sample(sample)]
}

#[test]
fn recordings_out_of_their_limits_are_rejected() {
    let broken: [fn(&mut Sample); 5] = [
        |sample| sample.samples = [].into(),
        |sample| sample.rate = 0,
        |sample| sample.root = 128 * 16,
        |sample| sample.repeat = Some(100),
        |sample| sample.release = 16,
    ];
    for change in broken {
        let mut program = rich();
        if let Timbre::Sample(sample) = &mut program.assets.instruments[2] {
            change(sample);
        }
        let error = build(&program).expect_err("it is malformed").to_string();
        assert!(error.contains("instrument 2"), "{error}");
    }
}

#[test]
fn instruments_beyond_the_chip_are_rejected() {
    let broken: [fn(&mut FmPatch); 4] = [
        |patch| patch.algorithm = 8,
        |patch| patch.feedback = 8,
        |patch| patch.operators[0].detune = 4,
        |patch| patch.operators[3].attack = 32,
    ];
    for change in broken {
        let mut program = rich();
        if let Timbre::Patch(patch) = &mut program.assets.instruments[1] {
            change(patch);
        }
        let error = build(&program).expect_err("it is malformed").to_string();
        assert!(error.contains("instrument 1"), "{error}");
    }
}

#[test]
fn an_image_round_trips_and_runs_the_same() {
    let image = build(&rich()).expect("builds");
    let bytes = image.to_bytes();
    let loaded = Image::from_bytes(&bytes).expect("loads");
    assert_eq!(loaded, image);
    assert_eq!(loaded.title(), "Test");
    let mut a = PcMachine::new(image);
    let mut b = PcMachine::new(loaded);
    for _ in 0..3 {
        step(&mut a);
        step(&mut b);
    }
    assert_eq!(a.picture(), b.picture());
    assert_eq!(a.take_log(), b.take_log());
}

#[test]
fn letters_need_their_pictures_and_tiles() {
    let broken: [fn(&mut Lettering); 5] = [
        |letters| letters.tiles = PC_TILES as u16,
        |letters| letters.first = u16::MAX,
        |letters| letters.pictures.truncate(32),
        |letters| letters.palette = 7,
        |letters| {
            *letters = Lettering {
                palette: 200,
                ..Lettering::default()
            }
        },
    ];
    for change in broken {
        let mut program = rich();
        change(&mut program.assets.lettering);
        let error = match build(&program) {
            Ok(image) => Image::from_bytes(&image.to_bytes())
                .expect_err("it does not fit")
                .to_string(),
            Err(error) => error.to_string(),
        };
        assert!(error.contains("letters"), "{error}");
    }
}

#[test]
fn a_canvas_needs_its_tiles() {
    let broken: [fn(&mut Canvas); 4] = [
        |canvas| canvas.first = 1023,
        |canvas| canvas.width = 33,
        |canvas| canvas.height = 0,
        |canvas| canvas.palette = 7,
    ];
    for change in broken {
        let mut program = rich();
        change(&mut program.assets.canvas);
        let error = match build(&program) {
            Ok(image) => Image::from_bytes(&image.to_bytes())
                .expect_err("it does not fit")
                .to_string(),
            Err(error) => error.to_string(),
        };
        assert!(error.contains("canvas"), "{error}");
    }
}

#[test]
fn values_for_lines_are_limited() {
    let mut program = rich();
    program.assets.lines = vec![0; MAX_LINES];
    assert!(build(&program).is_ok());
    program.assets.lines.push(0);
    let error = build(&program).expect_err("one too many").to_string();
    assert!(error.contains("lines"), "{error}");
}

#[test]
fn the_listing_names_functions_regions_and_lines() {
    let listing = build(&rich()).expect("builds").listing();
    for expected in ["main:", "bump:", "`seen`", "file.rv:3", "Call"] {
        assert!(listing.contains(expected), "no {expected} in\n{listing}");
    }
}

#[test]
fn damaged_files_are_rejected() {
    let bytes = build(&rich()).expect("builds").to_bytes();
    for len in 0..bytes.len() {
        assert!(Image::from_bytes(&bytes[..len]).is_err(), "cut at {len}");
    }
    let mut longer = bytes.clone();
    longer.push(0);
    assert!(Image::from_bytes(&longer).is_err());
    let mut magic = bytes.clone();
    magic[0] = b'X';
    assert!(Image::from_bytes(&magic).is_err());
    // In 19 and 20 the operations behind `Lines` had other numbers, and in 22 stages had no
    // pictures.
    for format in [19, 20, 22, 99] {
        let mut version = bytes.clone();
        version[4] = format;
        let error = Image::from_bytes(&version).expect_err("unknown version");
        assert!(error.0.contains(&format!("format {format}")), "{error}");
    }
}

/// Loads mutants of real images and runs those that are accepted: nothing may
/// panic.
#[test]
fn mutated_files_never_panic() {
    let mut seeds = vec![build(&rich()).expect("builds").to_bytes()];
    for seed in 0..4 {
        seeds.push(build(&generate::program(seed)).expect("builds").to_bytes());
    }
    let accepted = run_mutants(&seeds, 30_000);
    assert!(accepted > 1000, "only {accepted} mutants were run");
}
