//! What shows above and below the picture.

mod console;

use console::*;
use rivet_emu::MegaDrive;
use rivet_machine::{Machine, Pad};
use rivet_mir::{BinOp, HalOp, LocalId, Stmt, Ty};

/// The border below the picture is the last this many lines.
const BELOW: usize = 8;

/// Fades up and down for ever, with rows and sprites to upload as well.
fn fading() -> rivet_mir::Program {
    let cell = vec![u8c(FRONT), u16c(0), local(1), local(0)];
    let mut body = count(1, 0, 32, vec![hal(HalOp::SetCell, cell)]).to_vec();
    body.push(sprite(0, 0, 100, 100, 0));
    let level = binary(BinOp::And, Ty::U16, local(0), u16c(15));
    body.push(hal(HalOp::Fade, vec![level]));
    body.push(end_frame());
    let next = binary(BinOp::Add, Ty::U16, local(0), u16c(1));
    body.push(Stmt::SetLocal(LocalId(0), next));
    program(vec![Ty::U16, Ty::U16], Vec::new(), vec![forever(body)])
}

/// The video chip draws a dot for each colour that it is sent while the beam
/// is on, also beside the picture.
#[test]
fn a_fade_leaves_no_dots_in_the_border() {
    let rom = rivet_m68k::build(&fading()).expect("it builds").bytes;
    let mut machine = MegaDrive::with_border(rom).expect("the ROM loads");
    let lit = |line: &[u8]| line.as_chunks::<4>().0.iter().any(|p| p[..3] != [0; 3]);
    let mut pictures = 0;
    for frame in 0..BOOT + 40 {
        machine.step([Pad(0); 2]).expect("it runs");
        let lines: Vec<&[u8]> = machine.picture().chunks(320 * 4).collect();
        let below = lines.len() - BELOW;
        let above = below - 224;
        pictures += u32::from(lines[above..below].iter().any(|line| lit(line)));
        for (index, line) in lines.iter().enumerate() {
            let border = !(above..below).contains(&index);
            assert!(!(border && lit(line)), "frame {frame}, line {index}");
        }
    }
    assert!(pictures > 20, "the picture itself shows: {pictures}");
}
