//! Stages and sheets of many colours, seen on every machine.

mod common;

use common::machine;
use rivet_machine::{Machine, Pad};
use rivet_project::{Target, Unsaved};

/// The most a colour changes when a Mega Drive shows it.
const COARSE: i32 = 32;
const SHADES: [u8; 6] = [0, 52, 116, 172, 206, 255];

/// The colour of a pixel of a test picture: three tiles in a row, with twelve
/// colours each, all different. `seed` makes another picture.
fn color(x: usize, y: usize, seed: usize) -> [u8; 3] {
    let number = seed + x / 8 * 12 + (x + y * 3) % 12;
    [
        SHADES[number % 6],
        SHADES[number / 6 % 6],
        SHADES[(number / 36 + number) % 6],
    ]
}

fn picture(width: usize, height: usize, seed: usize) -> Vec<u8> {
    let mut rgba = Vec::new();
    for at in 0..width * height {
        rgba.extend(color(at % width, at / width, seed));
        rgba.push(255);
    }
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header().expect("a picture");
    writer.write_image_data(&rgba).expect("a picture");
    writer.finish().expect("a picture");
    file
}

/// Checks a picture of the screen against `color`.
fn shows(machine: &dyn Machine, at: (usize, usize), size: (usize, usize), seed: usize) {
    let width = machine.size().0 as usize;
    for y in 0..size.1 {
        for x in 0..size.0 {
            let pixel = ((at.1 + y) * width + at.0 + x) * 4;
            let seen = &machine.picture()[pixel..pixel + 3];
            let wanted = color(x, y, seed);
            let close = |(a, b): (&u8, &u8)| (i32::from(*a) - i32::from(*b)).abs() <= COARSE;
            assert!(
                seen.iter().zip(&wanted).all(close),
                "{x}, {y} of picture {seed} is {seen:?}, not {wanted:?}"
            );
        }
    }
}

fn run(machine: &mut dyn Machine, frames: u32) {
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
    }
}

const PROGRAM: &str = r#"
    tiles DAY = "day.png";
    tiles NIGHT = "night.png";
    sprite SUN: (8, 8) = "sun.png";
    sprite MOON: (8, 8) = "moon.png";
    stage DAYTIME { DAY, SUN }
    stage NIGHTTIME { NIGHT, MOON }

    fn both(night: bool) {
        for i in 0..3 { back.put(2 + i, 2, if night { NIGHT.at(i) } else { DAY.at(i) }); }
    }
    start {
        both(false);
        let e = spawn (Pos { x: 64.0, y: 64.0 }, Sprite { image: SUN });
        wait_and_change(e);
    }
    component Changes { left: u8 }
    fn wait_and_change(e: Entity) { e.add(Changes { left: 80 }); }
    system change {
        for (changes: mut Changes, sprite: mut Sprite) {
            changes.left -= 1;
            if changes.left == 40 {
                screen.stage(NIGHTTIME);
                sprite.image = MOON;
                both(true);
            }
            if changes.left == 0 {
                screen.stage(DAYTIME);
                sprite.image = SUN;
                both(false);
                changes.left = 200;
            }
        }
    }
"#;

#[test]
fn each_stage_has_its_own_tiles_and_colours() {
    // The two stages have 72 + 24 colours, more than a machine holds.
    let files = Unsaved::from([
        ("day.png".into(), picture(24, 8, 0)),
        ("night.png".into(), picture(24, 8, 100)),
        ("sun.png".into(), picture(8, 8, 60)),
        ("moon.png".into(), picture(8, 8, 160)),
    ]);
    for target in Target::ALL {
        println!("{}", target.title());
        let mut machine = machine(PROGRAM, &files, target);
        for (frames, tiles, sprite) in [(30, 0, 60), (35, 100, 160), (40, 0, 60)] {
            run(machine.as_mut(), frames);
            shows(machine.as_ref(), (16, 16), (24, 8), tiles);
            shows(machine.as_ref(), (64, 64), (8, 8), sprite);
        }
    }
}
