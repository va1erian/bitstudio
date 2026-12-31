//! `screen.picture`: a picture that fills the screen, seen on every machine.

mod common;
#[path = "pictures/problems.rs"]
mod problems;

use std::collections::HashSet;

use common::machine;
use rivet_machine::{Button, Machine, Pad, encode_png};
use rivet_project::{MANIFEST, Project, Target, Unsaved};

/// What of the screen all machines show.
const SEEN: (usize, usize) = (256, 224);

type Rgb = [bool; 3];

/// A picture from the colour of each pixel, or none where it is clear.
fn png(size: (usize, usize), pixel: impl Fn(usize, usize) -> Option<Rgb>) -> Vec<u8> {
    let pixels = (0..size.0 * size.1).flat_map(|i| match pixel(i % size.0, i / size.0) {
        Some([r, g, b]) => [r, g, b, true].map(|on| u8::from(on) * 255),
        None => [0; 4],
    });
    encode_png(size.0 as u32, size.1 as u32, &pixels.collect::<Vec<u8>>()).expect("a picture")
}

/// Noise in eight colours that every machine shows as they are: no tile is like another, so
/// none can be left out. `seed` makes another picture.
fn noise(seed: usize, x: usize, y: usize) -> Rgb {
    // Mixes the bits of the place and the seed (Knuth's multiplier).
    let place = ((seed * 256 + y) * 512 + x) as u32;
    let number = place.wrapping_mul(2_654_435_769).rotate_left(11);
    [0, 1, 2].map(|bit| number >> bit & 1 == 1)
}

fn font(inks: usize) -> Vec<u8> {
    png((128, 48), |x, y| {
        let letter = y / 8 * 16 + x / 8;
        let ink = letter > 0 && (1..2 + letter % 7).contains(&(x % 8)) && y % 8 < 7;
        let colors = [
            [true; 3],
            [false, true, true],
            [true, true, false],
            [true, false, true],
        ];
        ink.then(|| colors[y % inks])
    })
}

fn files(inks: usize, manifest: &str) -> Unsaved {
    let manifest =
        format!("title = \"T\"\n{manifest}\n[font]\nfile = \"font.png\"\nletters = 150\n");
    let still =
        |seed: usize, rows: usize| png((320, rows * 8), move |x, y| Some(noise(seed, x, y)));
    Unsaved::from([
        (MANIFEST.into(), manifest.into_bytes()),
        ("font.png".into(), font(inks)),
        (
            "ground.png".into(),
            png((32, 8), |x, y| {
                let light = (x / 2 + y / 2) % 2 == 0;
                Some([light, x / 8 % 2 == 0, x / 16 == 0])
            }),
        ),
        (
            "hero.png".into(),
            png((64, 16), |x, y| {
                (x % 16 + y > 5).then_some([true, false, x / 16 % 2 == 0])
            }),
        ),
        ("tall.png".into(), still(TALL, 23)),
        ("full.png".into(), still(FULL, 28)),
        ("low.png".into(), still(LOW, 3)),
    ])
}

const TALL: usize = 1;
const FULL: usize = 2;
const LOW: usize = 3;

/// Goes on by one step each time the button is pressed.
const PROGRAM: &str = r#"
    let GROUND = tiles("ground.png");
    let TALL = picture("tall.png");
    let FULL = picture("full.png");
    let LOW = picture("low.png");
    let mut step: u8 = 0;

    on start {
        for y in 0..32 { for x in 0..64 {
            back.put(x, y, GROUND + (x + y & 3) as u16);
            if x % 5 == 1 { front.put(x, y, GROUND + 2); }
        } }
        front.write(4, 10, "What is there");
        front.scroll(4, 3);
    }
    system stars { for y in 0..5 { screen.draw(HERO, step & 3, y * 40, y * 40 + 3, 0); } }
    system go if pad.pressed.a {
        step += 1;
        if step == 1 { screen.picture(TALL); front.write(5, 24, "Below a picture"); }
        if step == 2 { screen.picture(FULL); }
        if step == 3 { screen.picture(LOW); front.write(9, 3, "Right below"); front.write(9, 27, "At the end"); }
        if step == 4 { screen.end_picture(); front.write(4, 10, "What is there"); }
        if step == 5 { screen.end_picture(); }
        if step == 6 { screen.picture(FULL); }
        if step == 7 { screen.end_picture(); front.write(4, 10, "What is there"); }
        if step == 8 { screen.picture(FULL); }
        if step == 9 { screen.picture(TALL); front.write(4, 26, "After a full one"); }
    }
"#;

/// The picture that each step shows, and its rows.
const STEPS: [Option<(usize, usize)>; 10] = [
    None,
    Some((TALL, 23)),
    Some((FULL, 28)),
    Some((LOW, 3)),
    None,
    None,
    Some((FULL, 28)),
    None,
    Some((FULL, 28)),
    Some((TALL, 23)),
];

fn seen(machine: &dyn Machine) -> Vec<Rgb> {
    let width = machine.size().0 as usize;
    let rows = machine.picture().chunks(width * 4).take(SEEN.1);
    let pixels = rows.flat_map(|row| row[..SEEN.0 * 4].chunks(4));
    pixels.map(|p| [0, 1, 2].map(|i| p[i] > 128)).collect()
}

fn held(button: Button) -> Pad {
    let mut pad = Pad(0);
    pad.set(button, true);
    pad
}

fn run(machine: &mut dyn Machine, frames: u32, pad: Pad) {
    for _ in 0..frames {
        machine.step([pad; 2]).expect("it runs");
    }
}

/// What the machine shows in each of the steps, once it has come to rest.
fn played(source: &str, files: &Unsaved, target: Target) -> Vec<Vec<Rgb>> {
    let mut machine = machine(source, files, target);
    run(machine.as_mut(), 90, Pad(0));
    let mut shown = vec![seen(machine.as_ref())];
    for _ in 1..STEPS.len() {
        run(machine.as_mut(), 3, held(Button::A));
        run(machine.as_mut(), 90, Pad(0));
        shown.push(seen(machine.as_ref()));
    }
    shown
}

fn assert_same(what: &str, own: &[Rgb], wanted: &[Rgb]) {
    let wrong: Vec<usize> = (0..own.len()).filter(|&i| own[i] != wanted[i]).collect();
    let place = wrong.first().map(|i| (i % SEEN.0, i / SEEN.0));
    assert_eq!(place, None, "{what}: {} pixels are wrong", wrong.len());
}

/// Plays all steps on `targets`: the pictures are what the files have, and all else is as it
/// is on a PC.
fn check(source: &str, files: &Unsaved, targets: &[Target]) {
    let source = format!("{PROGRAM}{source}");
    let pc = played(&source, files, Target::Pc);
    for &target in targets {
        let own = played(&source, files, target);
        // A Super Nintendo shows the middle.
        let left = if target == Target::Snes { 32 } else { 0 };
        for (step, (own, pc)) in own.iter().zip(&pc).enumerate() {
            let what = format!("step {step} on {}", target.title());
            let (seed, rows) = STEPS[step].unwrap_or_default();
            let picture = (0..rows * 8 * SEEN.0)
                .map(|i| noise(seed, left + i % SEEN.0, i / SEEN.0))
                .collect::<Vec<_>>();
            assert_same(&what, &own[..picture.len()], &picture);
            assert_same(&what, &own[picture.len()..], &pc[picture.len()..]);
            let ink = pc[picture.len()..].iter().filter(|p| **p == [true; 3]);
            assert!(rows == 28 || ink.count() > 100, "{what} has text");
        }
    }
}

const HERO: &str = "let HERO = image(\"hero.png\", 16, 16);";

#[test]
fn pictures_are_seen_with_text_below_and_the_game_comes_back() {
    // Letters of up to three colours have a layer of their own on a Super Nintendo.
    for inks in [2, 4] {
        check(HERO, &files(inks, ""), &Target::FLAT);
    }
}

#[test]
fn pictures_can_be_packed() {
    check(HERO, &files(4, "pack_pictures = true"), &Target::FLAT);
}

/// Lines that are not written again have to be there after a picture.
#[test]
fn lines_with_a_scroll_of_their_own_come_back() {
    let game = "let HERO = image(\"hero.png\", 16, 16);
        system hills { back.scroll_lines(40, 60, 9); back.scroll_lines(100, 90, 18); }";
    check(game, &files(2, ""), &Target::FLAT);
}

/// Six tiles with 15 colours each, of which every machine shows the same parts as bright.
fn many_colors() -> Vec<u8> {
    let pixels = (0..48 * 8).flat_map(|i| {
        let (tile, x, y) = (i % 48 / 8, i % 8, i / 48);
        let shade = (y * 8 + x) % 15;
        let part = |bright: bool, step: usize| if bright { 192 + 8 * step } else { 8 * step };
        let color = [
            part(shade % 2 == 1, shade / 2),
            part(tile % 2 == 1, tile / 2),
            part(tile / 2 == 1, 0),
        ];
        [color[0] as u8, color[1] as u8, color[2] as u8, 255]
    });
    encode_png(48, 8, &pixels.collect::<Vec<u8>>()).expect("a picture")
}

/// The palettes that only a PC and a Super Nintendo have are there around a picture, and it
/// takes nothing from them.
#[test]
fn a_game_in_more_palettes_comes_back() {
    let game = "let HERO = image(\"hero.png\", 16, 16);
        let MANY = tiles(\"many.png\");
        on start { for x in 0..60 { back.put(x, 20, MANY.at(x % 6)); } }";
    for inks in [2, 4] {
        let mut files = files(inks, "");
        files.insert("many.png".into(), many_colors());
        check(game, &files, &[Target::Snes]);
    }
}

/// Frames that wait to be sent must not come into a picture.
#[test]
fn sprites_that_are_sent_stay_out_of_a_picture() {
    let hero = "let HERO = image(\"hero.png\", 16, 16, 2);
        let mut turn: u8 = 0;
        system turns if step > 0 && step != 4 && step != 5 && step != 7 {
            turn += 1;
            for x in 0..2 { screen.draw(HERO, (turn / 2 + x as u8) & 3, x as i16 * 90, 100, 0); }
        }";
    check(hero, &files(2, ""), &Target::FLAT);
}

#[test]
fn stages_and_values_for_lines_come_back() {
    let more = "let GAME = stage(HERO, GROUND);
        let OTHER = stage(GROUND);
        let WAVE: wave = wave(9, 32);
        system sway { back.wave(40, 90, WAVE, 3); front.scroll_lines(150, 40, 77); }
        on start { screen.stage(OTHER); screen.stage(GAME); front.write(4, 10, \"What is there\"); }";
    for inks in [2, 4] {
        check(&format!("{HERO}{more}"), &files(inks, ""), &Target::FLAT);
    }
}

/// Not on a Mega Drive, which has no windows for it.
#[test]
fn a_spotlight_comes_back() {
    let light = "let LIGHT: spotlight = spotlight(60, 60);
        system light { screen.spotlight(LIGHT, 100, 90); }";
    for inks in [2, 4] {
        check(&format!("{HERO}{light}"), &files(inks, ""), &[Target::Snes]);
    }
}

/// It is 0, the number of the first stage, and not that of a picture.
#[test]
fn a_picture_that_was_never_set_changes_nothing() {
    let source = r#"
        let HERO = image("hero.png", 16, 16);
        let GROUND = tiles("ground.png");
        let FIRST = stage(HERO);
        let SECOND = stage(GROUND);
        let TALL = picture("tall.png");
        struct Scene { shown: picture }
        let mut scene = Scene {};
        on start {
            screen.stage(SECOND);
            back.fill(0, 0, 64, 32, GROUND.at(1));
            front.write(4, 10, "What is there");
        }
        system go {
            if pad.pressed.a { screen.picture(scene.shown); }
            if pad.pressed.b { screen.picture(TALL); front.write(5, 24, "Below a picture"); }
        }
    "#;
    for target in Target::FLAT {
        let mut machine = machine(source, &files(2, ""), target);
        run(machine.as_mut(), 90, Pad(0));
        let game = seen(machine.as_ref());
        run(machine.as_mut(), 3, held(Button::A));
        run(machine.as_mut(), 90, Pad(0));
        let title = target.title();
        assert_same(
            &format!("the game on {title}"),
            &seen(machine.as_ref()),
            &game,
        );
        run(machine.as_mut(), 3, held(Button::B));
        run(machine.as_mut(), 90, Pad(0));
        let picture = seen(machine.as_ref());
        assert!(picture != game, "a picture on {title}");
        run(machine.as_mut(), 3, held(Button::A));
        run(machine.as_mut(), 90, Pad(0));
        assert_same(
            &format!("a picture on {title}"),
            &seen(machine.as_ref()),
            &picture,
        );
    }
}

/// From one picture to the next the screen is dark, and never shows a part of either.
#[test]
fn nothing_is_seen_in_between() {
    let source = r#"
        let GROUND = tiles("ground.png");
        let HERO = image("hero.png", 16, 16);
        let TALL = picture("tall.png");
        let FULL = picture("full.png");
        let mut step: u8 = 0;
        on start { back.fill(0, 0, 64, 32, GROUND + 1); front.fill(3, 9, 9, 9, GROUND + 2); }
        system star { screen.draw(HERO, 0, 100, 100, 0); front.scroll_lines(150, 40, 77); }
        system go if pad.pressed.a {
            step += 1;
            if step == 1 { screen.picture(FULL); }
            if step == 2 { screen.picture(TALL); }
            if step == 3 { screen.end_picture(); front.fill(3, 9, 9, 9, GROUND + 2); }
            if step == 4 { screen.picture(TALL); }
            if step == 5 { screen.picture(FULL); }
            if step == 6 { screen.end_picture(); }
        }
    "#;
    for target in Target::FLAT {
        let mut machine = machine(source, &files(2, ""), target);
        run(machine.as_mut(), 90, Pad(0));
        let mut before = seen(machine.as_ref());
        for step in 1..=6 {
            let pads = (0..60).map(|frame| if frame < 3 { held(Button::A) } else { Pad(0) });
            let frames: Vec<_> = pads
                .map(|pad| {
                    run(machine.as_mut(), 1, pad);
                    seen(machine.as_ref())
                })
                .collect();
            let after = frames.last().expect("frames").clone();
            assert!(after != before, "step {step} on {}", target.title());
            let odd = frames.iter().position(|frame| {
                *frame != before && *frame != after && frame.iter().any(|p| *p != [false; 3])
            });
            assert_eq!(odd, None, "step {step} on {}", target.title());
            before = after;
        }
    }
}

/// Without `picture`, a Mega Drive has 61 colours, and a Super Nintendo 106 for tiles.
#[test]
fn the_example_has_more_colours_than_a_game() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/lake");
    let project = Project::open(root).expect("a manifest");
    for (target, least) in [(Target::MegaDrive, 90), (Target::Snes, 200)] {
        let game = project.build(target).expect("it builds");
        let mut machine = game.machine().expect("it loads");
        run(machine.as_mut(), 120, Pad(0));
        run(machine.as_mut(), 3, held(Button::A));
        run(machine.as_mut(), 200, Pad(0));
        let colors: HashSet<_> = machine.picture().chunks(4).collect();
        assert!(
            colors.len() >= least,
            "{} on {}",
            colors.len(),
            target.title()
        );
    }
}

/// Black and white are reached, whatever a console does for more colours.
#[test]
fn a_picture_fades_to_black_and_white() {
    let fade = "system fade if step == 1 { screen.fade(if pad.b { 0 } else { 30 }); }";
    for target in Target::FLAT {
        let mut machine = machine(&format!("{PROGRAM}{HERO}{fade}"), &files(2, ""), target);
        run(machine.as_mut(), 60, Pad(0));
        run(machine.as_mut(), 90, held(Button::A));
        let same = |machine: &dyn Machine, color| seen(machine).iter().all(|p| *p == color);
        assert!(
            same(machine.as_ref(), [true; 3]),
            "white on {}",
            target.title()
        );
        run(machine.as_mut(), 10, held(Button::B));
        assert!(
            same(machine.as_ref(), [false; 3]),
            "black on {}",
            target.title()
        );
    }
}
