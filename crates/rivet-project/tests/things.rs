//! What is placed in a level comes and goes alike on every machine.

mod common;

use common::{machine, project};
use rivet_machine::Pad;
use rivet_project::{Target, Unsaved};

/// Boxes along a level that is ten screens wide, and a camera that crosses it.
const PROGRAM: &str = r#"
    let LEVEL = map("maps/things.map");
    let BOX = image("box.png", 8, 8);
    let mut eye: i16 = 0;
    let mut made: u16 = 0;
    struct Box { x: i16, y: i16, wide: bool }
    @place(BOX) fn crate(x: i16, y: i16, wide: bool = false) -> Entity {
        made += 1;
        spawn(Box { x: x, y: y, wide: wide })
    }
    on start { things.open(LEVEL); }
    system pan if eye < 2000 { eye += 3; }
    system look { things.look(eye, 0); }
    system show {
        let mut count: i32 = 0;
        for (b: Box) {
            screen.draw(BOX, 0, b.x - eye, b.y, 0);
            if b.wide { screen.draw(BOX, 0, b.x - eye + 8, b.y, 0); }
            count += 1;
        }
        front.number(1, 1, count, 3);
        front.number(6, 1, made as i32, 3);
    }
"#;

/// The bright pixels of the left 256 columns.
fn bright(picture: &[u8], width: usize) -> Vec<bool> {
    let rows = picture.chunks(width * 4).take(224);
    let pixels = rows.flat_map(|row| row[..256 * 4].chunks(4));
    pixels
        .map(|p| p[..3].iter().all(|part| *part > 200))
        .collect()
}

fn files() -> Unsaved {
    let mut map = String::from("map 1 1\n.\nmargin 32\n");
    for i in 0..80 {
        let wide = if i % 3 == 0 { " wide=true" } else { "" };
        map += &format!("thing crate {} {}{wide}\n", i * 32 + 20, 40 + i % 5 * 30);
    }
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, 8, 8);
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header().expect("a picture");
    writer.write_image_data(&[255; 256]).expect("a picture");
    writer.finish().expect("a picture");
    let files = [
        ("maps/things.map".to_owned(), map.into_bytes()),
        ("box.png".into(), png),
    ];
    files.into_iter().collect()
}

#[test]
fn a_crossed_level_looks_the_same_on_every_machine() {
    let files = files();
    let pictures = Target::FLAT.map(|target| {
        let mut machine = machine(PROGRAM, &files, target);
        // The camera stands still by then, also where a machine starts later.
        for _ in 0..720 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        bright(machine.picture(), machine.size().0 as usize)
    });
    // Below the numbers, which count what is right of the narrower screen too.
    let boxes = |picture: &[bool]| picture[256 * 32..].to_vec();
    let lit = boxes(&pictures[0]).iter().filter(|p| **p).count();
    assert!(lit > 64 * 8, "only {lit} pixels are bright on the PC");
    for (target, picture) in Target::FLAT.iter().zip(&pictures).skip(1) {
        let same = boxes(picture) == boxes(&pictures[0]);
        assert!(same, "{} differs from the PC", target.title());
    }
}

#[test]
fn a_mistake_in_a_map_is_placed_at_the_line_of_the_map() {
    let mut files = files();
    let map = String::from("map 1 1\n.\nthing crate 1 1\nthing nope 1 1\n");
    files.insert("maps/things.map".into(), map.into_bytes());
    files.insert("src/main.rv".into(), PROGRAM.into());
    let problems = project(&files)
        .check(Target::Pc, &files)
        .expect_err("it has no thing `nope`");
    let [problem] = &problems[..] else {
        panic!("{problems:#?}");
    };
    assert_eq!(
        problem.to_string(),
        "maps/things.map:4:1: there is no thing `nope`"
    );
    let place = problem.place.as_ref().expect("a place");
    assert_eq!((place.start, place.end), (26, 40), "the bytes of the line");
}
