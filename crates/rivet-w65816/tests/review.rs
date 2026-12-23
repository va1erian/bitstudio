//! Defects found in review, each kept from coming back.

mod common;

#[path = "common/console.rs"]
mod console;

#[path = "common/rivet.rs"]
mod rivet;

#[path = "common/program.rs"]
mod program;

#[path = "common/assets.rs"]
mod assets;

use common::{Bus, init_globals, run};
use rivet_machine::{Machine, Pad};
use rivet_mir::{BinOp, FuncId, Stmt, Target, Ty};

fn run_frames(machine: &mut dyn Machine, frames: u32) {
    for _ in 0..frames {
        machine.step([Pad::default(); 2]).expect("the game runs");
    }
}

/// The lit pixels of the part of the screen both machines can show alike.
fn lit(machine: &dyn Machine) -> Vec<bool> {
    let width = machine.size().0 as usize;
    (0..256 * 224)
        .map(|i| {
            let at = (i / 256 * width + i % 256) * 4;
            machine.picture()[at..at + 3].iter().all(|&c| c > 200)
        })
        .collect()
}

/// Runs `source` on the console and the PC and compares the text on screen
/// after each of `stops` frames.
fn same_as_on_pc(name: &str, source: &str, stops: &[u32]) {
    let mut snes = console::boot(&rivet::program(source));
    let image = rivet_pc::build(&rivet::program_for(source, Target::Pc)).unwrap();
    let mut pc = rivet_pc::PcMachine::new(image);
    let mut at = 0;
    for &stop in stops {
        run_frames(&mut snes.0, stop - at);
        run_frames(&mut pc, stop - at);
        at = stop;
        let (ours, theirs) = (lit(&snes.0), lit(&pc));
        assert!(theirs.contains(&true), "{name}: nothing to compare");
        let wrong: Vec<usize> = (0..224)
            .filter(|y| ours[y * 256..][..256] != theirs[y * 256..][..256])
            .collect();
        if !wrong.is_empty() {
            snes.shot(name);
        }
        assert!(wrong.is_empty(), "{name}, frame {stop}: lines {wrong:?}");
    }
}

#[test]
fn front_rows_that_always_change_do_not_starve_the_others() {
    let source = "
        system a {
            let t = (screen.ticks / 4 % 10) as u16;
            for r in 0..28 {
                front.put(3, r, blank + 1 + (screen.ticks & 1));
                front.number(5, r, t as i32, 1);
            }
            if screen.ticks == 100 { back.number(10, 2, 7777, 4); }
            if screen.ticks == 40 { back.number(10, 4, 5555, 4); }
        }";
    let mut snes = console::boot(&rivet::program(source));
    run_frames(&mut snes.0, 200);
    for row in [2, 4] {
        let shown = lit(&snes.0);
        let any =
            (row * 8..row * 8 + 8).any(|y| shown[y * 256 + 80..y * 256 + 112].contains(&true));
        assert!(any, "back row {row} never arrived");
    }
}

#[test]
fn no_row_is_lost_when_the_upload_runs_past_the_blank() {
    // Ever more rows at once, so that uploads end at every point of the blank.
    let source = "
        resource trial: u16 = 0;
        start { front.scroll(0, 32); back.scroll(0, 32); }
        system go when screen.ticks % 40 == 0 && screen.ticks > 0 {
            let k = (trial % 16) as i16 + 12;
            let b = if trial / 16 % 2 == 0 { 15 } else { 31 };
            if trial / 32 % 2 == 1 { screen.backdrop(rgb(0, 0, 32)); }
            trial += 1;
            for r in 0..=k { front.number(1, r, trial as i32, 3); }
            front.number(1, 31, trial as i32, 3);
            back.number(10, b, trial as i32, 3);
        }";
    let stops: Vec<u32> = (0..64).map(|i| 40 * (i + 1) + 32).collect();
    same_as_on_pc("blank", source, &stops);
}

#[test]
fn a_cell_written_with_its_own_value_is_not_uploaded_again() {
    // The changed-row bits are at $48: four words.
    let dirty = |writes: Vec<Stmt>| {
        let mut built = program::program(vec![], vec![], vec![program::entry(vec![], writes)]);
        built.assets = assets::assets();
        let rom = rivet_w65816::build(&built).unwrap_or_else(|e| panic!("{e}"));
        let mut bus = Bus::new(&rom.bytes);
        init_globals(&built, &rom, &mut bus);
        run(&rom, &built, &mut bus);
        bus.ram[0x48..0x50].to_vec()
    };
    let unchanged = vec![assets::set_cell(0, 3, 5, 0), assets::set_cell(1, 3, 6, 0)];
    assert_eq!(dirty(unchanged), [0; 8]);
    assert_eq!(
        dirty(vec![assets::set_cell(1, 3, 6, 7)]),
        [0, 0, 0, 0, 64, 0, 0, 0]
    );
}

#[test]
fn long_sums_and_deeply_nested_expressions_compile_and_are_right() {
    let mut nested = String::from("a * a");
    for i in 0..20 {
        // Both sides are computed, to the depth of 20.
        nested = format!("(b / {} - a * ({nested}))", i % 7 + 3);
    }
    let elements = (0..18)
        .map(|i| format!("x[i + {i}]"))
        .collect::<Vec<_>>()
        .join(" + ");
    let products = (0..9)
        .map(|i| format!("x[i + {i}] * y[i + {i}]"))
        .collect::<Vec<_>>()
        .join(" + ");
    let words = (0..40)
        .map(|i| format!("w[i + {i}]"))
        .collect::<Vec<_>>()
        .join(" + ");
    let mut right = String::from("w[i]");
    for i in 1..21 {
        right = format!("(w[i + {i}] - w[i] * ({right}))");
    }
    let source = format!(
        "resource a: i32 = 12345; resource b: i32 = -777; resource i: u16 = 2;
        resource x: [fix; 32] = [1.5; 32]; resource y: [fix; 32] = [2.25; 32];
        resource w: [u16; 64] = [3; 64];
        start {{
            front.number(0, 0, {nested}, 11);
            front.number(0, 1, ({elements}) as i32, 9);
            front.number(0, 2, ({products}) as i32, 9);
            front.number(0, 3, ({words}) as i32, 9);
            front.number(0, 4, ({right}) as i32, 9);
            front.number(0, 5, if {elements} > {products} {{ 1 }} else {{ 2 }}, 2);
        }}"
    );
    same_as_on_pc("deep", &source, &[30]);
}

#[test]
fn arrays_that_fill_bank_7e_continue_in_7f() {
    let source = "
        resource i: u16 = 11999;
        resource x: [u8; 12000] = [1; 12000]; resource y: [u8; 12000] = [2; 12000];
        resource f: [fix; 3000] = [1.5; 3000]; resource g: [i16; 100] = [-3; 100];
        start {
            let mut s: i32 = 0;
            for k in 0..12000 as u16 { s += (x[k] + y[k]) as i32; }
            front.number(0, 0, s, 9);
            y[i] += 5; x[7] = 9; y[i - 1] = 0; y[11000] += 1; f[i / 8] = f[2] * f[3] - f[i / 8];
            front.number(0, 1, y[i] as i32 * 1000 + y[i - 1] as i32 * 100 + y[11000] as i32, 9);
            front.number(0, 2, x[7] as i32 + y[7] as i32 * 100, 9);
            front.number(0, 3, (f[i / 8] * 100.0) as i32 + (g[99] as i32), 9);
            let mut low = 0; let mut high = 0;
            for k in 0..12000 as u16 { if y[k] == 2 { low += 1; } if y[k] > x[k] { high += 1; } }
            front.number(0, 4, low as i32, 6); front.number(10, 4, high as i32, 6);
        }";
    let built = rivet::program(source);
    let rom = rivet_w65816::build(&built).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        rom.globals.iter().any(|&at| at >= 0x7F_0000),
        "nothing in $7F"
    );
    same_as_on_pc("far", source, &[200]);
}

#[test]
fn arrays_too_big_for_both_banks_are_refused() {
    let source = "
        resource x: [fix; 9000] = [1.0; 9000]; resource y: [fix; 9000] = [1.0; 9000];
        resource z: [fix; 9000] = [1.0; 9000]; resource w: [fix; 9000] = [1.0; 9000];
        start { x[0] += y[0] + z[0] + w[0]; }";
    let error = rivet_w65816::build(&rivet::program(source)).unwrap_err();
    assert!(
        matches!(error, rivet_w65816::BuildError::TooLarge(_)),
        "{error}"
    );
}

#[test]
fn a_function_over_one_bank_is_named() {
    let product = program::bin(BinOp::Mul, Ty::I32, program::global(0), program::global(0));
    let body = vec![Stmt::SetGlobal(rivet_mir::GlobalId(0), product); 3000];
    let big = program::func("enormous", 0, vec![], None, body);
    let main = program::entry(vec![], vec![Stmt::Call(None, FuncId(0), vec![])]);
    let built = program::program(
        vec![program::scalar("n", Ty::I32, 1)],
        vec![],
        vec![big, main],
    );
    let error = rivet_w65816::build(&built).unwrap_err().to_string();
    assert!(
        error.contains("`enormous`") && error.contains("65536"),
        "{error}"
    );
}

#[test]
fn the_highest_notes_have_their_pitch() {
    for (note, wanted) in [("B7", 3951.0), ("C8", 4186.0), ("A8", 7040.0)] {
        for wave in ["square", "triangle"] {
            let source = format!(
                "music TUNE {{ speed: 60, track {{ wave: {wave}, volume: 12, decay: 0, notes: \"{note} {note}\" }} }}
                 start {{ play_music(TUNE); }}"
            );
            let mut snes = console::boot(&rivet::program(&source));
            run_frames(&mut snes.0, 30);
            let mut audio = Vec::new();
            snes.0.take_audio(&mut audio);
            audio.clear();
            run_frames(&mut snes.0, 30);
            snes.0.take_audio(&mut audio);
            let mean = audio.iter().map(|s| s[0]).sum::<f32>() / audio.len() as f32;
            let rises = audio
                .windows(2)
                .filter(|w| w[0][0] < mean && w[1][0] >= mean)
                .count();
            let pitch = rises as f32 / (audio.len() as f32 / 48_000.0);
            assert!(
                (pitch - wanted).abs() < wanted * 0.02,
                "{note} {wave}: {pitch} Hz"
            );
        }
    }
}

/// The runtime has no `Lines` yet: better no ROM than one that ignores them.
#[test]
fn programs_with_lines_of_their_own_are_refused() {
    let mut program = rivet::program("start { }");
    assert!(rivet_w65816::build(&program).is_ok());
    program.assets.lines = vec![0; 224];
    let error = rivet_w65816::build(&program).expect_err("not supported");
    assert!(error.to_string().contains("single lines"), "{error}");
}
