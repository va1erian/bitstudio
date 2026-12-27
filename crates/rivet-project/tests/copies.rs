//! Recoloured copies of sheets: in the ROM once, and right on every screen.

mod common;

use common::{machine, project};
use rivet_machine::{Machine, Pad};
use rivet_project::{Target, Unsaved};

/// The most a colour changes when a Mega Drive shows it.
const COARSE: i32 = 32;
const SHADES: [u8; 6] = [0, 52, 116, 172, 206, 255];
/// The colours of each picture here.
const COLOURS: usize = 12;

/// Which of its colours a pixel has. Every 8x8 tile is different.
fn number(x: usize, y: usize) -> usize {
    (x + y * 3 + (x / 8 + y / 8 * 3) * 5 + x * y / 7) % COLOURS
}

/// The pixel of a picture in the colours from `seed` on.
fn color(x: usize, y: usize, seed: usize) -> [u8; 3] {
    let number = seed + number(x, y);
    [
        SHADES[number % 6],
        SHADES[number / 6 % 6],
        SHADES[(number / 36 + number) % 6],
    ]
}

fn picture(side: usize, pixel: impl Fn(usize, usize) -> [u8; 3]) -> Vec<u8> {
    let mut rgba = Vec::new();
    for at in 0..side * side {
        rgba.extend(pixel(at % side, at / side));
        rgba.push(255);
    }
    rivet_machine::encode_png(side as u32, side as u32, &rgba).expect("a picture")
}

/// Day and night, each with a sheet and a large sprite. At night another sprite
/// takes the first tiles, so the copy's tiles get other numbers in video memory.
const PROGRAM: &str = r#"
    let DAY = tiles("day.png");
    let NIGHT = tiles("night.png");
    let SUN = image("sun.png", 64, 64);
    let GHOST = image("ghost.png", 16, 16);
    let MOON = image("moon.png", 64, 64);
    let DAYTIME = stage(DAY, SUN);
    let NIGHTTIME = stage(NIGHT, GHOST, MOON);

    fn show(night: bool) {
        for i in 0..16 {
            back.put(2 + i % 4, 2 + i / 4, if night { NIGHT.at(i) } else { DAY.at(i) });
        }
    }
    let mut age: u16 = 0;
    on start {
        show(false);
        spawn(Pos { x: 100.0, y: 100.0 }, Sprite { image: SUN });
    }
    system change {
        for (sprite: mut Sprite) {
            age += 1;
            if age == 40 {
                screen.stage(NIGHTTIME);
                sprite.image = MOON;
                show(true);
            }
        }
    }
"#;

fn files(
    night: impl Fn(usize, usize) -> [u8; 3],
    moon: impl Fn(usize, usize) -> [u8; 3],
) -> Unsaved {
    Unsaved::from([
        ("day.png".into(), picture(32, |x, y| color(x, y, 0))),
        ("night.png".into(), picture(32, &night)),
        ("sun.png".into(), picture(64, |x, y| color(x, y, 40))),
        ("ghost.png".into(), picture(16, |x, y| color(x, y, 80))),
        ("moon.png".into(), picture(64, &moon)),
    ])
}

/// Checks a square of the screen against the picture it shows.
fn shows(machine: &dyn Machine, at: usize, side: usize, seed: usize) {
    let width = machine.size().0 as usize;
    for y in 0..side {
        for x in 0..side {
            let pixel = ((at + y) * width + at + x) * 4;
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

/// The bytes of playfield and sprite tiles that the program carries.
fn stored(files: &Unsaved, target: Target) -> usize {
    let mut unsaved = files.clone();
    unsaved.insert("src/main.rv".into(), PROGRAM.into());
    let program = project(files).check(target, &unsaved);
    let assets = program.expect("it checks").assets;
    assets.tiles.len() + assets.sprite_tiles.len()
}

#[test]
fn a_recoloured_copy_is_stored_once_and_looks_right() {
    let copy = files(|x, y| color(x, y, 100), |x, y| color(x, y, 120));
    // The same colours, but no copies: the pictures are upside down.
    let other = files(|x, y| color(x, 31 - y, 100), |x, y| color(x, 63 - y, 120));
    for target in Target::FLAT {
        println!("{}", target.title());
        // The night sheet and the moon cost nothing.
        let saved = stored(&other, target) - stored(&copy, target);
        assert_eq!(saved, (16 + 64) * 32);
        let mut machine = machine(PROGRAM, &copy, target);
        for (frames, tiles, sprite) in [(30, 0, 40), (40, 100, 120)] {
            run(machine.as_mut(), frames);
            shows(machine.as_ref(), 16, 32, tiles);
            shows(machine.as_ref(), 100, 64, sprite);
        }
    }
}

/// Copies in every stage there may be, each time among other small sprites, so that
/// their tiles lie in many places: more loads than one bank of a Super Nintendo holds.
#[test]
fn copies_scattered_over_many_stages_are_all_loaded() {
    const STAGES: usize = 128;
    const COPIES: usize = 5;
    // Three colours, of which only the last is the copy's own, so that all fit.
    let few = |x: usize, y: usize, copy: usize| match (x * x * 7 + x * y * 5 + y * y * 3) / 4 % 3 {
        2 => color(0, 0, 60 + copy % COPIES),
        dark => color(0, 0, dark),
    };
    let mut files = Unsaved::new();
    let mut source = String::new();
    for i in 0..COPIES {
        files.insert(format!("copy{i}.png"), picture(64, |x, y| few(x, y, i)));
    }
    for i in 0..COPIES * 40 {
        source += &format!("let C{i} = image(\"copy{}.png\", 64, 64);\n", i % COPIES);
    }
    files.insert("small.png".into(), picture(16, |x, y| few(x + 64, y, 0)));
    for i in 0..20 {
        source += &format!("let D{i} = image(\"small.png\", 16, 16);\n");
    }
    for stage in 0..STAGES {
        let copies = (0..COPIES).map(|i| format!("C{}", (stage * COPIES + i) % (COPIES * 40)));
        let small = (0..6).map(|i| format!("D{}", (stage * stage * 5 + stage * i * 3 + i) % 20));
        let all: Vec<String> = copies.chain(small).collect();
        source += &format!("let S{stage} = stage({});\n", all.join(", "));
    }
    let last = (STAGES - 1) * COPIES % (COPIES * 40) + 3;
    source += &format!(
        "on start {{
            screen.stage(S{});
            spawn(Pos {{ x: 100.0, y: 100.0 }}, Sprite {{ image: C{last} }});
        }}",
        STAGES - 1
    );
    let mut machine = machine(&source, &files, Target::Snes);
    run(machine.as_mut(), 60);
    let width = machine.size().0 as usize;
    for (x, y) in (0..64 * 64).map(|at| (at % 64, at / 64)) {
        let pixel = ((100 + y) * width + 100 + x) * 4;
        let seen = &machine.picture()[pixel..pixel + 3];
        let wanted = few(x, y, 3);
        let close = |(a, b): (&u8, &u8)| (i32::from(*a) - i32::from(*b)).abs() <= COARSE;
        assert!(seen.iter().zip(&wanted).all(close), "{x}, {y} is {seen:?}");
    }
}
