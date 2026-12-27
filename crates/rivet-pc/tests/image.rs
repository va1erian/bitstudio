//! The file format: round trips, corruption and a mutation fuzz.

mod common;
#[path = "differential/generate.rs"]
mod generate;

use common::*;
use rivet_machine::{Machine, Pad};
use rivet_mir::assets::{Canvas, LETTERS, Lettering, MAX_LINES, Piece, SpriteImage};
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
        first: 1,
        tiles: 2,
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
    let broken: [fn(&mut Lettering); 3] = [
        |letters| letters.tiles = 3,
        |letters| letters.first = u16::MAX,
        |letters| letters.pictures.truncate(32),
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
        |canvas| canvas.first = 2,
        |canvas| canvas.width = 33,
        |canvas| canvas.height = 0,
        |canvas| canvas.palette = 4,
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
    let mut version = bytes;
    version[4] = 9;
    let error = Image::from_bytes(&version).expect_err("unknown version");
    assert!(error.0.contains("format 9"), "{error}");
}

fn mutate(rng: &mut Rng, bytes: &mut Vec<u8>) {
    for _ in 0..1 + rng.below(4) {
        if bytes.is_empty() {
            return;
        }
        let at = rng.below(bytes.len());
        match rng.below(6) {
            0 => bytes[at] ^= 1 << rng.below(8),
            1 => bytes[at] = rng.next_u64() as u8,
            // Extreme words, for lengths, slots and targets.
            2 => {
                let word = rng.pick(&[0, 1, u32::MAX, i32::MAX as u32, 1 << 22, 255]);
                for (i, byte) in word.to_le_bytes().into_iter().enumerate() {
                    if let Some(out) = bytes.get_mut(at + i) {
                        *out = byte;
                    }
                }
            }
            // Small changes keep references plausible but wrong.
            3 => bytes[at] = bytes[at].wrapping_add(1),
            4 => {
                let from = rng.below(bytes.len());
                let chunk: Vec<u8> = bytes[from..].iter().copied().take(17).collect();
                for (out, byte) in bytes[at..].iter_mut().zip(chunk) {
                    *out = byte;
                }
            }
            _ => {
                bytes.remove(at);
            }
        }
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
    let mut rng = Rng::new(0x5EED);
    let mut accepted = 0;
    for round in 0..30_000 {
        let mut bytes = seeds[round % seeds.len()].clone();
        mutate(&mut rng, &mut bytes);
        let Ok(image) = Image::from_bytes(&bytes) else {
            continue;
        };
        accepted += 1;
        let _ = image.to_bytes();
        let mut vm = PcMachine::new(image);
        vm.set_budget(2000);
        for _ in 0..3 {
            if vm.step([Pad(u16::MAX); 2]).is_err() {
                break;
            }
        }
    }
    assert!(accepted > 1000, "only {accepted} mutants were run");
}
