//! Sprites with `Depth` stand behind each other as their feet say.

mod common;

use common::machine;
use rivet_machine::Pad;
use rivet_project::{Target, Unsaved};

/// Three squares of 16 pixels that overlap, made from the back to the front
/// and from the front to the back, and one without `Depth`.
const PROGRAM: &str = r#"
    let RED = image("red.png", 16, 16);
    let GREEN = image("green.png", 16, 16);
    let BLUE = image("blue.png", 16, 16);
    fn square(image: image, x: i16, y: i16, feet: i16) {
        spawn(Pos { x: x as fix, y: y as fix }, Sprite { image: image }, Depth { feet: feet });
    }
    on start {
        square(RED, 40, 40, 16);
        square(GREEN, 48, 44, 16);
        square(BLUE, 56, 48, 16);
        square(BLUE, 140, 48, 16);
        square(GREEN, 132, 44, 16);
        square(RED, 124, 40, 16);
        // Higher on the screen, but with lower feet.
        square(RED, 40, 100, 32);
        square(GREEN, 48, 104, 16);
        // Of two on one line the first is in front.
        square(BLUE, 124, 100, 16);
        square(RED, 132, 100, 16);
        // Without `Depth` it is in front of all.
        square(GREEN, 200, 100, 16);
        spawn(Pos { x: 200.0, y: 92.0 }, Sprite { image: BLUE });
    }
"#;

fn square(color: [u8; 3]) -> Vec<u8> {
    sized(color, 16)
}

fn sized(color: [u8; 3], side: u16) -> Vec<u8> {
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, side.into(), side.into());
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().expect("a picture");
    writer
        .write_image_data(&color.repeat(usize::from(side) * usize::from(side)))
        .expect("a picture");
    writer.finish().expect("a picture");
    file
}

#[test]
fn whoever_is_lower_on_the_screen_is_in_front() {
    let files = Unsaved::from([
        ("red.png".into(), square([255, 0, 0])),
        ("green.png".into(), square([0, 255, 0])),
        ("blue.png".into(), square([0, 0, 255])),
    ]);
    // Places where two squares overlap, and the channel that shows.
    let places = [
        ((50, 50), 1),
        ((58, 54), 2),
        ((134, 50), 1),
        ((142, 54), 2),
        ((50, 110), 0),
        ((134, 108), 2),
        ((204, 102), 2),
    ];
    for target in Target::FLAT {
        let mut machine = machine(PROGRAM, &files, target);
        for _ in 0..30 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        let width = machine.size().0 as usize;
        for ((x, y), channel) in places {
            let pixel = &machine.picture()[(y * width + x) * 4..][..3];
            let brightest = (0..3).max_by_key(|&c| pixel[c]).expect("a channel");
            assert_eq!(brightest, channel, "{} at {x}, {y}", target.title());
        }
    }
}

/// The largest sprites, each with only its last column or row on the screen.
const EDGES: &str = r#"
    let BIG = image("big.png", 64, 64);
    fn big(x: i16, y: i16) {
        spawn(Pos { x: x as fix, y: y as fix }, Sprite { image: BIG }, Depth { feet: 64 });
    }
    on start {
        big(-63, 80);
        big(screen.width - 1, 80);
        big(100, -63);
        big(100, screen.height - 1);
    }
"#;

#[test]
fn a_sprite_shows_as_long_as_a_pixel_of_it_is_on_the_screen() {
    let files = Unsaved::from([("big.png".into(), sized([255, 0, 0], 64))]);
    for target in Target::FLAT {
        let mut machine = machine(EDGES, &files, target);
        for _ in 0..30 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        let (width, height) = machine.size();
        let (width, height) = (width as usize, height as usize);
        for (x, y) in [(0, 100), (width - 1, 100), (120, 0), (120, height - 1)] {
            let pixel = &machine.picture()[(y * width + x) * 4..][..3];
            assert!(pixel[0] > 200, "{} at {x}, {y}", target.title());
        }
    }
}
