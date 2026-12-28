//! Letters that a Super Nintendo shows in a layer of their own look as if they were in the
//! front one, whatever comes to them.

use rivet_machine::{Machine, Pad, encode_png};
use rivet_project::{MANIFEST, Target, Unsaved};

use super::common::machine;
use super::{HEIGHT, WIDTH};

/// A picture from the colour of each pixel, or none where it is clear.
pub fn png(
    width: usize,
    height: usize,
    pixel: impl Fn(usize, usize) -> Option<[u8; 3]>,
) -> Vec<u8> {
    let pixels = (0..width * height).flat_map(|i| match pixel(i % width, i / width) {
        Some([r, g, b]) => [r, g, b, 255],
        None => [0; 4],
    });
    encode_png(width as u32, height as u32, &pixels.collect::<Vec<u8>>()).expect("a picture")
}

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const YELLOW: [u8; 3] = [255, 255, 0];
const MAGENTA: [u8; 3] = [255, 0, 255];
const CYAN: [u8; 3] = [0, 255, 255];
const WHITE: [u8; 3] = [255; 3];

/// Bars in two colours, on clear paper or on blue.
fn font(paper: Option<[u8; 3]>) -> Vec<u8> {
    png(128, 48, |x, y| {
        let letter = y / 8 * 16 + x / 8;
        let ink = letter > 0 && (1..2 + letter % 7).contains(&(x % 8)) && y % 8 < 7;
        let ink = ink.then_some(if y % 2 == 0 { WHITE } else { CYAN });
        ink.or(paper)
    })
}

/// Four tiles in more than one palette's worth of places: checks of red, green and
/// yellow, the last one with holes.
pub fn ground() -> Vec<u8> {
    png(32, 8, |x, y| {
        let light = (x / 2 + y / 2) % 2 == 0;
        match x / 8 {
            0 => Some(if light { RED } else { YELLOW }),
            1 => Some(if light { GREEN } else { YELLOW }),
            2 => Some(MAGENTA),
            _ => light.then_some(GREEN),
        }
    })
}

fn files(paper: Option<[u8; 3]>, more: &str) -> Unsaved {
    let manifest = format!("title = \"T\"\n[font]\nletters = 200\nfile = \"bars.png\"\n{more}");
    let star = png(8, 8, |x, y| (x + y > 3).then_some(MAGENTA));
    Unsaved::from([
        (MANIFEST.into(), manifest.into_bytes()),
        ("bars.png".into(), font(paper)),
        ("ground.png".into(), ground()),
        ("dot.png".into(), star),
    ])
}

/// `turns` counts how often the systems ran: a slow console leaves out some of the ticks.
const PICTURES: &str = "let mut turns: u16 = 0; system count { turns += 1; } let GROUND = tiles(\"ground.png\"); let DOT = image(\"dot.png\", 8, 8);";

/// Which of red, green and blue are on in each pixel of the left 256 columns.
pub fn colours(machine: &dyn Machine) -> Vec<[bool; 3]> {
    let width = machine.size().0 as usize;
    let rows = machine.picture().chunks(width * 4).take(HEIGHT);
    let pixels = rows.flat_map(|row| row[..WIDTH * 4].chunks(4));
    pixels.map(|p| [0, 1, 2].map(|i| p[i] > 128)).collect()
}

fn same(files: &Unsaved, source: &str, frames: u32) {
    let source = format!("{PICTURES}{source}");
    let pictures = Target::FLAT.map(|target| {
        let mut machine = machine(&source, files, target);
        for _ in 0..frames {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        colours(machine.as_ref())
    });
    let ink = pictures[0].iter().filter(|p| **p == [true; 3]).count();
    assert!(ink > 100, "only {ink} pixels of letters");
    for (target, picture) in Target::FLAT.iter().zip(&pictures).skip(1) {
        let wrong = (0..picture.len()).find(|&i| picture[i] != pictures[0][i]);
        let place = wrong.map(|i| (i % WIDTH, i / WIDTH));
        assert_eq!(place, None, "a pixel differs on {}", target.title());
    }
}

/// The ground, with tiles over sprites among it, and sprites all over.
const SCENE: &str = "
    on start {
        for y in 0..32 { for x in 0..64 {
            let ground = GROUND + (x + y & 1) as u16;
            back.put(x, y, if x & 7 == 5 { ground.over() } else { ground });
            if x & 3 == 1 { front.put(x, y, GROUND + 3); }
            if x & 15 == 2 { front.put(x, y, (GROUND + 3).over()); }
        } }
        words();
    }
    system stars { for y in 0..10 { for x in 0..7 { screen.draw(DOT, 0, x * 37 + y, y * 21 + 3, 0); } } }
    fn words() { for y in 0..13 { front.write(y * 5 % 23, y * 2 + 1, \"What is there 0123456789\"); } }";

#[test]
fn letters_cover_and_show_what_they_would_in_the_front_layer() {
    for paper in [None, Some(BLUE)] {
        same(&files(paper, ""), SCENE, 90);
    }
}

#[test]
fn letters_scroll_with_the_front_layer() {
    let moves = "on start { front.scroll(300, 13); back.scroll(5, 9); }";
    same(&files(None, ""), &format!("{SCENE}{moves}"), 120);
    let waves = "let WAVE: wave = wave(9, 32);
        system sway {
            front.scroll(505, 251);
            front.wave(40, 90, WAVE, 3);
            front.scroll_lines(150, 40, 77);
        }";
    same(&files(Some(BLUE), ""), &format!("{SCENE}{waves}"), 120);
}

/// Cells of the front layer change under and beside letters in every way there is.
#[test]
fn what_is_put_over_letters_replaces_them() {
    let changes = "
        system change if turns == 30 {
            front.fill(3, 2, 9, 3, blank);
            front.fill(3, 6, 9, 3, GROUND + 2);
            front.put(16, 5, (GROUND + 2).over());
            front.put(14, 5, blank.over());
        }
        system again if turns == 40 { front.write(30, 3, \"Again\"); front.write(30, 7, \"and again\"); }";
    same(&files(Some(BLUE), ""), &format!("{SCENE}{changes}"), 120);
}

/// What is in cells is copied, letters too: to the front layer, and to the back one, where
/// a layer for letters could not show them.
#[test]
fn letters_can_be_copied_to_other_cells() {
    let words = "on start { front.write(9, 3, \"What is there 0123456789\"); }";
    for copy in [
        "front.put(x + 3, 9, front.get(x, 3));",
        "back.put(x + 3, 9, front.get(x, 3));",
    ] {
        let source =
            format!("{words} system copy if turns == 30 {{ for x in 0..12 {{ {copy} }} }}");
        same(&files(Some(BLUE), ""), &source, 90);
    }
}

#[test]
fn a_canvas_and_letters_take_each_others_place() {
    let canvas = "[canvas]\nwidth = 64\nheight = 64\ninks = [\"#00ff00\"]";
    let changes = "
        on start { canvas.clear(); canvas.rect(8, 8, 40, 48, 1); front.canvas(60, 28); back.canvas(20, 10); }
        system show if turns == 30 { front.canvas(4, 4); }
        system write if turns == 60 { front.write(50, 7, \"In it\"); }";
    same(&files(None, canvas), &format!("{SCENE}{changes}"), 150);
}

/// A map drawn a row and a column at a time goes over letters, around both edges.
#[test]
fn lines_of_a_map_take_letters_away() {
    let mut files = files(Some(BLUE), "");
    let rows = (0..40).map(|y| {
        (0..80)
            .map(|x| ["0", "1", "2", "."][(x * 3 + y * 5) % 4])
            .collect::<Vec<_>>()
            .join(" ")
    });
    let map = rows.collect::<Vec<_>>().join("\n");
    files.insert(
        "land.map".into(),
        format!("map 80 40\n{map}\n").into_bytes(),
    );
    let source = "let LAND = map(\"land.map\");
        system lines if turns == 30 {
            front.part(3, 5, 70, 1, LAND, GROUND);
            front.part(61, 9, 9, 2, LAND, GROUND);
            front.part_over(12, 20, 1, 20, LAND, GROUND);
            front.part(66, 28, 2, 9, LAND, GROUND);
        }";
    same(&files, &format!("{SCENE}{source}"), 120);
}

/// Loading a stage leaves the letters there, and more can follow.
#[test]
fn letters_outlast_a_stage() {
    let source = "
        let FIRST = stage(GROUND, DOT); let SECOND = stage(GROUND);
        on start { words(); }
        fn words() { for y in 0..20 { front.write(y * 5 % 23, y + 1, \"What is there 0123456789\"); } }
        system change if turns == 30 {
            screen.stage(SECOND);
            back.fill(0, 0, 40, 30, GROUND);
            front.write(9, 24, \"After it\");
        }";
    same(&files(Some(BLUE), ""), source, 120);
}
