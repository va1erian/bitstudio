//! Pictures that are packed in the cartridge look as they do without, on both consoles.

use crate::common::{game, project};
use rivet_machine::{Pad, encode_png};
use rivet_project::{Game, MANIFEST, Target, Unsaved};

const CONSOLES: [Target; 2] = [Target::MegaDrive, Target::Snes];

/// A picture of `width` by `height` pixels in 15 colours. Each block of `grain` pixels has
/// one of its own: 1 is noise, which cannot be packed, and 8 is easy.
fn sheet(width: usize, height: usize, grain: usize, seed: usize) -> Vec<u8> {
    let mut rgba = Vec::new();
    for at in 0..width * height {
        let (x, y) = (at % width / grain, at / width / grain);
        // Mixes the bits of the place and the seed (Knuth's multiplier).
        let place = (seed * 4096 + y * 512 + x) as u32;
        let number = place.wrapping_mul(2_654_435_769).rotate_left(11) % 15;
        rgba.extend([(number % 4 * 80) as u8, (number / 4 * 80) as u8, 80, 255]);
    }
    encode_png(width as u32, height as u32, &rgba).expect("a picture")
}

fn built(source: &str, files: &Unsaved, target: Target, packed: bool) -> Game {
    let mut files = files.clone();
    let manifest = format!("title = \"Test\"\npack_pictures = {packed}\n[font]\nletters = 40\n");
    files.insert(MANIFEST.into(), manifest.into());
    game(source, &files, target)
}

/// The bytes that pictures take in the cartridge.
fn pictures(game: &Game) -> u32 {
    let footprint = game.footprint.as_ref().expect("that of a console");
    let mut parts = footprint.areas.iter().flat_map(|area| &area.parts);
    let part = parts.find(|part| part.name == "Pictures");
    part.expect("pictures").bytes
}

/// How long a picture has to stay to count as settled.
const SETTLED: usize = 20;

/// The first `count` pictures that settle one after the other: to unpack a stage takes time,
/// in which the screen is dark or stays.
fn settled(game: &Game, count: usize) -> Vec<Vec<u8>> {
    let mut machine = game.machine().expect("it loads");
    let mut settled: Vec<Vec<u8>> = Vec::new();
    let (mut last, mut stayed) = (Vec::new(), 0);
    for _ in 0..count * 60 + 120 {
        machine.step([Pad(0); 2]).expect("it runs");
        let picture = machine.picture();
        stayed = if picture == last { stayed + 1 } else { 0 };
        last = picture.to_vec();
        let dark = picture.chunks(4).all(|pixel| pixel[..3] == [0; 3]);
        if stayed == SETTLED && !dark && settled.last() != Some(&last) {
            settled.push(last.clone());
        }
    }
    settled.truncate(count);
    assert_eq!(settled.len(), count, "pictures on {}", game.target.title());
    settled
}

/// Compares the first `count` pictures of both ways, and returns the bytes of the pictures in
/// each console's cartridge, plain and packed.
fn alike(source: &str, files: &Unsaved, count: usize) -> [[u32; 2]; 2] {
    CONSOLES.map(|target| {
        let ways = [false, true].map(|packed| built(source, files, target, packed));
        let [plain, packed] = [&ways[0], &ways[1]].map(|way| settled(way, count));
        for (number, (plain, packed)) in plain.iter().zip(&packed).enumerate() {
            assert!(plain == packed, "picture {number} on {}", target.title());
        }
        ways.each_ref().map(pictures)
    })
}

#[test]
fn stages_look_the_same() {
    // Noise and what is easy, more than a piece and less, in stages that share some, with
    // sprites, frames that are streamed, letters, and lines of their own.
    let source = r#"
        let NOISE = tiles("noise.png");
        let EASY = tiles("easy.png");
        let SMALL = tiles("small.png");
        let HERO = image("hero.png", 24, 32);
        let WOLF = image("wolf.png", 24, 32, 2);
        let FIRST = stage(NOISE, SMALL, HERO);
        let SECOND = stage(EASY, SMALL, WOLF);
        let THIRD = stage(SMALL, HERO, WOLF);
        let SKY: gradient = gradient(0, color(0, 0, 80), 223, color(60, 0, 0));
        let mut time: u16 = 0;
        let mut shown: u16 = 99;
        on start { screen.gradient(SKY, 0); }
        system show {
            if screen.ticks / 60 != shown {
                shown = screen.ticks / 60;
                back.clear();
                front.clear();
                for i in 0..4 { back.put(20 + i, 2, SMALL.at(i)); }
                if shown % 3 == 0 {
                    screen.stage(FIRST);
                    for i in 0..400 { back.put(1 + i % 25, 4 + i / 25, NOISE.at(i)); }
                } else if shown % 3 == 1 {
                    screen.stage(SECOND);
                    for i in 0..256 { back.put(1 + i % 25, 4 + i / 25, EASY.at(i)); }
                } else {
                    screen.stage(THIRD);
                }
                front.write_number(8, 1, shown as i32);
            }
            if shown % 3 != 1 { screen.draw(HERO, (shown % 2) as u8, 60, 120, 0); }
            if shown % 3 != 0 { screen.draw(WOLF, (shown % 4) as u8, 100, 120, 1); }
        }
    "#;
    let files = Unsaved::from([
        ("noise.png".into(), sheet(200, 128, 1, 0)),
        ("easy.png".into(), sheet(128, 128, 8, 1)),
        ("small.png".into(), sheet(32, 8, 2, 2)),
        ("hero.png".into(), sheet(48, 32, 4, 3)),
        ("wolf.png".into(), sheet(96, 32, 2, 4)),
    ]);
    alike(source, &files, 5);
}

#[test]
fn a_program_without_stages_looks_the_same() {
    let source = r#"
        let EASY = tiles("easy.png");
        let NOISE = tiles("noise.png");
        let HERO = image("hero.png", 24, 32);
        system show {
            let from = screen.ticks / 60 * 90;
            for i in 0..80 {
                back.put(1 + i % 25, 1 + i / 25, EASY.at(from as i16 + i));
                back.put(1 + i % 25, 6 + i / 25, NOISE.at(i));
            }
            screen.draw(HERO, 1, 60, 120, 0);
        }
    "#;
    let files = Unsaved::from([
        ("easy.png".into(), sheet(256, 192, 4, 5)),
        ("noise.png".into(), sheet(80, 64, 1, 6)),
        ("hero.png".into(), sheet(48, 32, 4, 7)),
    ]);
    for [plain, packed] in alike(source, &files, 4) {
        assert!(packed * 3 < plain * 2, "{packed} of {plain} bytes");
    }
}

/// A Mega Drive program with a gradient and a canvas of `height` lines that covers most of
/// the picture, which take most of the lower half of its work RAM.
fn beside_a_canvas(height: u16, packed: bool) -> Result<Game, String> {
    let source = r#"
        let EASY = tiles("easy.png");
        let SKY: gradient = gradient(0, color(0, 0, 80), 223, color(60, 0, 0));
        on start {
            screen.gradient(SKY, 0);
            for i in 0..64 { back.put(1 + i % 16, 23 + i / 16, EASY.at(i)); }
            canvas.rect(0, 0, canvas.width, canvas.height, 1);
            canvas.rect(8, 8, canvas.width - 16, canvas.height - 16, 2);
            front.canvas(0, 0);
        }
    "#;
    let manifest = format!(
        "title = \"Test\"\npack_pictures = {packed}\n[font]\nletters = 40\n\
         [canvas]\nwidth = 256\nheight = {height}\ninks = [\"#ff0000\", \"#00ff00\"]\n"
    );
    let files = Unsaved::from([
        ("easy.png".into(), sheet(64, 64, 4, 8)),
        (MANIFEST.into(), manifest.into()),
        ("src/main.rv".into(), source.into()),
    ]);
    let program = project(&files).check(Target::MegaDrive, &files);
    let program = program.map_err(|problems| problems[0].to_string())?;
    Game::build(&program).map_err(|problem| problem.to_string())
}

#[test]
fn a_canvas_leaves_room_to_unpack_or_is_refused() {
    // 148 bytes are left.
    let ways = [false, true].map(|packed| beside_a_canvas(136, packed).expect("it fits"));
    let [plain, packed] = [&ways[0], &ways[1]].map(|way| settled(way, 1));
    assert!(plain == packed);
    // Two lines of tiles more: 84 bytes are left if nothing is unpacked.
    beside_a_canvas(152, false).expect("it fits");
    let problem = beside_a_canvas(152, true)
        .map(|_| ())
        .expect_err("too much");
    assert!(problem.contains("do not fit in work RAM"), "{problem}");
}
