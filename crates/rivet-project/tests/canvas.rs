//! What is drawn into the canvas is the same on every machine.

mod common;

use common::machine;
use rivet_machine::{Machine, Pad};
use rivet_project::{MANIFEST, Target, Unsaved};

/// Every machine shows at least this much.
const WIDTH: usize = 256;

/// The seven colours that every machine shows alike, and one more.
const CANVAS: &str = r##"title = "Test"

[canvas]
width = 184
height = 120
inks = ["#ff0000", "#00ff00", "#ffff00", "#0000ff", "#ff00ff", "#00ffff", "#ffffff", "#ff0000"]
"##;

fn settings() -> Unsaved {
    Unsaved::from([(MANIFEST.into(), CANVAS.into())])
}

/// Everything that lines can have of their own, made again in every frame. The
/// colours are too dark to count, and the playfields stay where they were.
const LINES: &str = "
    let DUSK: gradient = gradient(0, color(0, 0, 36), 223, color(72, 0, 72));
    let BAR: gradient = gradient(0, color(36, 0, 0), 15, color(0, 72, 0));
    let STILL: wave = wave(0, 32);
    system lines {
        screen.gradient(DUSK, (screen.ticks % 32) as i16);
        screen.bar(BAR, (screen.ticks % 200) as i16);
        back.wave(0, 224, STILL, screen.ticks);
        front.wave(0, 224, STILL, screen.ticks);
    }";

/// Frames that take a console several blanks.
const SLOW: &str = "
    let mut waste: u16 = 1;
    system waste_time { for i in 0..4000 { waste = waste * 5 + 1; } }";

/// Which of red, green and blue are on in each pixel of the left 256 columns.
fn colours(machine: &dyn Machine) -> Vec<[bool; 3]> {
    let width = machine.size().0 as usize;
    let rows = machine.picture().chunks(width * 4).take(224);
    let pixels = rows.flat_map(|row| row[..WIDTH * 4].chunks(4));
    pixels.map(|p| [0, 1, 2].map(|i| p[i] > 128)).collect()
}

/// Runs a program that uses the canvas and returns what the machine shows.
fn shown(source: &str, frames: u32, target: Target) -> Vec<[bool; 3]> {
    let mut machine = machine(source, &settings(), target);
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    if let Ok(folder) = std::env::var("RIVET_SHOTS") {
        let (width, height) = machine.size();
        let png = rivet_machine::encode_png(width, height, machine.picture()).expect("a picture");
        std::fs::write(format!("{folder}/{}.png", target.id()), png).expect("it is written");
    }
    colours(machine.as_ref())
}

fn same_everywhere(source: &str, frames: u32) -> Vec<[bool; 3]> {
    let pictures = Target::FLAT.map(|target| shown(source, frames, target));
    for (target, picture) in Target::FLAT.iter().zip(&pictures).skip(1) {
        let wrong = (0..picture.len()).filter(|&i| picture[i] != pictures[0][i]);
        let places: Vec<_> = wrong.map(|i| (i % WIDTH, i / WIDTH)).collect();
        let first = places.first();
        assert!(
            first.is_none(),
            "{} pixels differ on {}, the first at {first:?}",
            places.len(),
            target.title()
        );
    }
    let [picture, ..] = pictures;
    picture
}

#[test]
fn shapes_of_every_kind_are_the_same() {
    let picture = same_everywhere(
        "on start {
            canvas.clear();
            // Every beginning and end within a tile, in all colours.
            for i in 0..64 { canvas.rect(i % 8 + 3, i, i / 8 + 1, 1, (i % 7 + 1) as u8); }
            for i in 0..20 { canvas.rect(20 + i, 60 - i * 3, 9 + i * 3, 3, (i % 8 + 1) as u8); }
            canvas.triangle(100, 5, 170, 40, 90, 70, 2);
            canvas.triangle(100, 5, 90, 70, 30, 30, 5);
            canvas.quad(120, 60, 180, 70, 170, 118, 60, 100, 6);
            // Over every edge, and wholly outside.
            canvas.quad(-30, 80, 40, 90, 20, 160, -50, 130, 3);
            canvas.triangle(150, -40, 260, 30, 170, 50, 4);
            canvas.triangle(300, 10, 400, 40, 290, 60, 1);
            canvas.rect(10, -50, 20, 40, 1); canvas.rect(10, 130, 20, 40, 1);
            // Seen from behind, a shape is not there.
            canvas.triangle(100, 5, 90, 70, 170, 40, 7);
            canvas.rect(100, 80, 30, 12, 0);
            for i in 0..9 {
                canvas.line(60, 90, 60 + i * 6 - 24, 70, 7);
                canvas.line(20, 100, 60, 84 + i * 4, 7);
            }
            back.canvas(3, 5);
        }",
        90,
    );
    let shades: std::collections::BTreeSet<_> = picture.iter().collect();
    assert_eq!(shades.len(), 8, "all colours and nothing");
}

#[test]
fn two_inks_change_places() {
    // A checked board of strips each way, over all edges too, on two pairs of
    // inks: 1 and 2 are the same in half of the planes, 3 and 4 in others.
    let picture = same_everywhere(
        "on start {
            canvas.clear();
            canvas.rect(8, 8, 80, 80, 1);
            canvas.rect(90, 0, 94, 120, 4);
            for i in 0..5 {
                canvas.edge(8 + i * 16 + 9, 8, 8 + i * 16 + 9, 88);
                canvas.edge(8 + i * 16, 88, 8 + i * 16, 8);
                canvas.swap(1, 2);
                canvas.edge(88, 8 + i * 16, 88, 16 + i * 16);
                canvas.edge(8, 16 + i * 16, 8, 8 + i * 16);
                canvas.swap(2, 1);
            }
            canvas.camera(0, 0, 4.0);
            canvas.row(0, 2, 0.2, -0.9, 0.0, 2.0, 0.3, 0.0);
            canvas.row(2, 2, 0.1, 0.7, 0.0, 2.0, 0.3, 0.0);
            canvas.swap_face(2, 3, 1, 0, 3, 4);
            // Alike, or from behind: nothing changes.
            canvas.swap_face(2, 3, 1, 0, 4, 4);
            canvas.swap_face(0, 1, 3, 2, 3, 4);
            back.canvas(3, 5);
        }",
        90,
    );
    let at = |x: usize, y: usize| picture[(y + 40) * WIDTH + x + 24];
    for y in 0..80 {
        for x in 0..80 {
            let swapped = (x % 16 < 9) != (y % 16 < 8);
            assert_eq!(at(x + 8, y + 8), [!swapped, swapped, false], "{x}, {y}");
        }
    }
    let seen = |colour| picture.iter().filter(|&&p| p == colour).count();
    let (yellow, blue) = (seen([true, true, false]), seen([false, false, true]));
    assert!(yellow > 5000 && blue > 1000, "{yellow} and {blue}");
    assert_eq!(yellow + blue, 94 * 120);
}

#[test]
fn neighbours_share_every_edge() {
    // A fan of triangles around a point has no gaps and no overlaps, wherever
    // the point is: two colours take turns, and white must be gone.
    let picture = same_everywhere(
        "let X: [i16; 9] = [50, 91, 130, 128, 131, 90, 50, 52, 50];
        let Y: [i16; 9] = [20, 17, 20, 60, 100, 103, 100, 61, 20];
        on start {
            canvas.clear();
            canvas.quad(50, 20, 130, 20, 131, 100, 50, 100, 7);
            for i in 0..8 {
                canvas.triangle(83, 47, X[i], Y[i], X[i + 1], Y[i + 1], if i & 1 == 0 { 1 } else { 4 });
            }
            front.canvas(1, 1);
        }",
        90,
    );
    // Its own border is not straight, so look inside.
    for y in 24..100 {
        for x in 56..124 {
            let pixel = picture[(y + 8) * WIDTH + x + 8];
            assert!(
                pixel == [true, false, false] || pixel == [false, false, true],
                "{x}, {y}"
            );
        }
    }
}

#[test]
fn a_cube_turns_the_same_everywhere() {
    let source = "
        // Corners are numbered by their sides: 1 is right, 2 is up, 4 is away.
        let SIDES: [u8; 24] = [2, 3, 1, 0, 7, 6, 4, 5, 6, 2, 0, 4, 3, 7, 5, 1, 6, 7, 3, 2, 0, 1, 5, 4];
        let mut shown: u8 = 0;
        system draw if shown < 5 {
            if !canvas.ready() { return; }
            canvas.clear();
            canvas.camera(shown * 6 + 14, 24, 7.0);
            for i in 0..4 as u8 {
                let y = if i & 1 == 0 { -1.0 } else { 1.0 };
                let z = if i & 2 == 0 { -1.0 } else { 1.0 };
                canvas.row(i * 2, 2, -1.0, y, z, 2.0, 0.0, 0.0);
            }
            for i in 0..6 {
                let s = i * 4;
                canvas.face(SIDES[s], SIDES[s + 1], SIDES[s + 2], SIDES[s + 3], i as u8 + 1);
            }
            canvas.wire(6, 7, 7);
            back.canvas(2, 2);
            shown += 1;
        }";
    let picture = same_everywhere(source, 150);
    let seen = |colour| picture.iter().filter(|&&p| p == colour).count();
    // From above, the top is there and the bottom is not. Of the four walls,
    // the camera sees two.
    assert!(seen([true, false, true]) > 500, "the top");
    assert_eq!(seen([false, true, true]), 0, "the bottom");
    let walls = [
        [true, false, false],
        [false, true, false],
        [true, true, false],
        [false, false, true],
    ];
    assert_eq!(walls.iter().filter(|&&w| seen(w) > 0).count(), 2);
}

#[test]
fn a_picture_arrives_whole_while_all_else_changes_too() {
    // What a Super Nintendo sends after the blank is lost, and would be missing
    // here. A Mega Drive sends no canvas in a blank with colours.
    let source = "
        let mut drawn: i16 = 0;
        system draw if drawn < 4 {
            if !canvas.ready() { return; }
            canvas.clear();
            for y in 0..15 { for x in 0..23 {
                canvas.rect(x * 8 + 1, y * 8, 5, 7, ((x + y + drawn) % 7 + 1) as u8);
            } }
            back.canvas(2, 2);
            drawn += 1;
        }
        system change {
            for y in 0..28 {
                front.put(40, y, blank + screen.ticks % 3);
                back.put(41, y, blank + screen.ticks % 5);
            }
            if target.snes { screen.backdrop(color(0, 0, 0)); }
        }";
    for lines in ["", LINES] {
        let picture = same_everywhere(&format!("{source}{lines}"), 200);
        assert!(picture.iter().filter(|p| **p != [false; 3]).count() == 15 * 23 * 35);
    }
}

#[test]
fn no_frame_shows_parts_of_two_pictures() {
    // A picture is one colour, and the next is shown as soon as it may be.
    let source = "
        let mut shade: u8 = 1;
        system draw if canvas.ready() {
            canvas.rect(0, 0, canvas.width, canvas.height, shade);
            back.canvas(2, 2);
            shade = if shade == 1 { 4 } else { 1 };
        }";
    let both = format!("{LINES}{SLOW}");
    let cases = Target::FLAT.map(|target| ["", LINES, SLOW, &both].map(|more| (target, more)));
    for (target, more) in cases.into_iter().flatten() {
        let source = format!("{source}{more}");
        let mut machine = machine(&source, &settings(), target);
        let mut changes = 0;
        let mut before = [false; 3];
        for frame in 0..200 {
            machine.step([Pad(0); 2]).expect("it runs");
            let picture = colours(machine.as_ref());
            let first = picture[16 * WIDTH + 16];
            // On a Mega Drive a division holds up the colour of a line, which
            // then leaves a dot (docs/architecture.md, "Lines"). A frame has several
            // divisions, so there may be more dots, but each on a line of its own.
            let dots = usize::from(target == Target::MegaDrive && more.contains(LINES));
            for y in 16..136 {
                let shown = &picture[y * WIDTH + 16..][..184];
                let others: Vec<_> = shown.iter().filter(|p| **p != first).collect();
                let whole = others.len() <= dots && others.iter().all(|p| **p == [false; 3]);
                let place = format!("frame {frame}, line {y} on {}", target.title());
                assert!(whole, "{place}: {others:?}");
            }
            changes += u32::from(first != before);
            before = first;
        }
        // The canvas goes up in every blank, also within a frame that is late.
        assert!(changes > 15, "{changes} pictures on {}", target.title());
    }
}

#[test]
fn a_picture_shown_twice_is_not_mixed_with_the_one_before() {
    // The third picture goes up in late frames, and once all of it is there it is
    // shown again elsewhere, without a look at `ready`. So nothing has put it in
    // the cells yet.
    let source = "
        let mut step: u8 = 0;
        let mut waste: u16 = 1;
        fn waste_time() { for i in 0..20000 { waste = waste * 5 + 1; } }
        system draw if step < 4 {
            if step == 3 {
                waste_time();
                back.canvas(4, 4);
                step = 4;
                return;
            }
            if !canvas.ready() { return; }
            step += 1;
            canvas.rect(0, 0, canvas.width, canvas.height, step);
            back.canvas(2, 2);
        }";
    for target in Target::FLAT {
        let picture = shown(source, 300, target);
        // The first pictures were in cells further up and to the left.
        for y in 32..152 {
            let row = &picture[y * WIDTH + 32..][..184];
            let whole = row.iter().all(|p| *p == [true, true, false]);
            assert!(whole, "row {y} on {}", target.title());
        }
    }
}
