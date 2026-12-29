//! Pictures that lie flat over a scene are the same on both machines, pixel by pixel.

use rivet_machine::{Pad, encode_png};
use rivet_project::{Target, Unsaved};

use crate::common::machine;
use crate::levels;
use crate::nintendo::looks_like;

const NAMES: &str =
    "let TREE = texture(\"gfx/tree.png\"); let WISP = texture(\"gfx/wisp.png\", 16, 16);
    let WHITE = color(255, 255, 255); let CRATE = mesh(\"models/crate.mesh\");";

/// What both show of a program that draws the same in all frames.
fn same(files: &Unsaved, draw: &str) -> Vec<[u8; 4]> {
    let source = format!("{NAMES} system show {{ {draw} }}");
    let [pc, console, nintendo] = Target::SPACE.map(|target| {
        let mut machine = machine(&source, files, target);
        for _ in 0..60 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        machine.picture().as_chunks::<4>().0.to_vec()
    });
    looks_like(&pc, &nintendo, 20, draw);
    let wrong = (0..pc.len()).find(|at| pc[*at] != console[*at]);
    let wrong = wrong.map(|at| (at % 320, at / 320, pc[at], console[at]));
    assert_eq!(wrong, None, "{draw}");
    pc
}

fn lit(picture: &[[u8; 4]]) -> usize {
    picture.iter().filter(|p| p[..3] != [0; 3]).count()
}

#[test]
fn a_picture_is_the_same_at_every_edge_and_in_every_tint() {
    let files = levels::files();
    let whole = lit(&same(&files, "screen.draw(TREE, 0, 100, 100, WHITE);"));
    // The tree is 48 by 64.
    for (x, y) in [
        (-30, 100),
        (300, 100),
        (100, -40),
        (100, 200),
        (-47, -63),
        (319, 239),
    ] {
        let part = lit(&same(
            &files,
            &format!("screen.draw(TREE, 0, {x}, {y}, WHITE);"),
        ));
        assert!(part < whole, "{part} at {x} {y}");
    }
    for (x, y) in [
        (-48, 100),
        (320, 100),
        (100, -64),
        (100, 240),
        (-20000, 0),
        (0, 32767),
    ] {
        let part = lit(&same(
            &files,
            &format!("screen.draw(TREE, 0, {x}, {y}, WHITE);"),
        ));
        assert_eq!(part, 0, "at {x} {y}");
    }
    // One tint for each step of the parts.
    let tints = (0..32).map(|n| {
        let (part, x, y) = (n * 8, n % 8 * 40, n / 8 * 60);
        let color = format!("color({part}, {}, {})", 255 - part, part ^ 85);
        format!("screen.draw(TREE, 0, {x}, {y}, {color});")
    });
    same(&files, &tints.collect::<String>());
}

#[test]
fn what_comes_later_lies_over_what_was_there() {
    let files = levels::files();
    let shown = same(
        &files,
        "screen.draw(TREE, 0, 100, 100, color(128, 128, 128));
         screen.text(100, 130, \"BETWEEN THEM\");
         for n in 0..6 { screen.draw(WISP, n as u8, 104 + n * 12, 126, WHITE); }
         screen.text(104, 140, \"AND OVER\");
         screen.draw(TREE, 0, 110, 110, WHITE);",
    );
    assert!(lit(&shown) > 2500);
}

/// A picture that has another colour in each of its squares.
fn squares(width: usize, height: usize, first: usize) -> Vec<u8> {
    let color = |at: usize| {
        let (x, y) = (at % width + first, at / width);
        let part = |n: usize| (n % 8 * 32 + 16) as u8;
        [part(x / 40), part(y / 30), 200, 255]
    };
    let pixels: Vec<u8> = (0..width * height).flat_map(color).collect();
    encode_png(width as u32, height as u32, &pixels).expect("a picture")
}

#[test]
fn two_pictures_fill_the_screen() {
    let mut files = levels::files();
    files.insert("left.png".into(), squares(256, 240, 0));
    files.insert("right.png".into(), squares(64, 240, 256));
    let source = "let LEFT = texture(\"left.png\"); let RIGHT = texture(\"right.png\");
        system title { screen.draw(LEFT, 0, 0, 0, color(255, 255, 255));
            screen.draw(RIGHT, 0, 256, 0, color(255, 255, 255)); ";
    let shown = same(&files, &format!("}} {source}"));
    for (at, pixel) in shown.iter().enumerate() {
        let part = |n: usize| (n % 8 * 32 + 16) as u8;
        let wanted = [part(at % 320 / 40), part(at / 320 / 30), 200];
        let far = pixel.iter().zip(wanted).map(|(a, b)| a.abs_diff(b)).max();
        assert!(far < Some(8), "{pixel:?} for {wanted:?} at {at}");
    }
}

#[test]
fn a_full_frame_takes_no_more_pictures() {
    let files = levels::files();
    // There are 16,384 words, and a picture has 7.
    let draw = "let mut n: i16 = 0;
        while n < 2600 {
            screen.draw(WISP, 0, (n % 100) * 3, (n / 100) * 8, WHITE);
            n += 1;
        }
        screen.text(0, 230, \"LATE\");";
    let shown = same(&files, draw);
    let row = |y: usize| lit(&shown[y * 320..(y + 8) * 320]);
    assert!(row(180) > 0 && row(230) == 0);
}
