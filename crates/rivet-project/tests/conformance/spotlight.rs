//! `screen.spotlight`: a Super Nintendo cuts and dims with its windows what a PC paints so.

use rivet_machine::Pad;
use rivet_project::{MANIFEST, Target, Unsaved};

use super::common::machine;
use super::layer::{ground, png};
use super::{HEIGHT, WIDTH};

const MACHINES: [Target; 2] = [Target::Pc, Target::Snes];

fn files() -> Unsaved {
    let half = |x: usize, y: usize| Some([200, 120, 40 + (x + y) as u8 * 8]);
    let manifest = "title = \"T\"\n[font]\nletters = 200\n";
    Unsaved::from([
        (MANIFEST.into(), manifest.into()),
        ("ground.png".into(), ground()),
        ("pale.png".into(), png(8, 8, half)),
        ("dot.png".into(), png(16, 16, |_, _| Some([80, 160, 240]))),
    ])
}

/// Both playfields, tiles over sprites, letters, sprites, and a backdrop behind it all.
const SCENE: &str = "let GROUND = tiles(\"ground.png\"); let PALE = tiles(\"pale.png\"); let DOT = image(\"dot.png\", 16, 16);
    let LIGHT: spotlight = spotlight(30, 45); let mut turn: u16 = 0;
    on start {
        screen.backdrop(color(80, 40, 160));
        back.fill(0, 0, 32, 32, PALE);
        back.fill(4, 3, 8, 20, blank);
        for y in 0..28 { front.put(y, y, GROUND + 1); front.put(31 - y, y, GROUND.over()); }
        for y in 0..9 { front.write(6, y * 3 + 1, \"What is there 0123\"); }
    }
    system dots { for i in 0..8 { screen.draw(DOT, 0, i * 30 + 3, i * 25 + 4, 0); } }";

type Picture = Vec<[u8; 3]>;

/// The left 256 columns after so many frames.
fn shown(source: &str, target: Target, frames: u32) -> Picture {
    let mut machine = machine(&format!("{SCENE}{source}"), &files(), target);
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    let width = machine.size().0 as usize;
    let rows = machine.picture().chunks(width * 4).take(HEIGHT);
    let pixels = rows.flat_map(|row| row[..WIDTH * 4].chunks(4));
    pixels.map(|p| [p[0], p[1], p[2]]).collect()
}

/// What both show. Only how they make eight bits of five may differ.
fn same_after(source: &str, frames: u32) -> Picture {
    let [pc, snes] = MACHINES.map(|target| shown(source, target, frames));
    let near = |(a, b): (&u8, &u8)| a.abs_diff(*b) < 5;
    let wrong = (0..pc.len()).find(|&at| !pc[at].iter().zip(&snes[at]).all(near));
    let place = wrong.map(|at| ((at % WIDTH, at / WIDTH), pc[at], snes[at]));
    assert_eq!(place, None, "{source}");
    pc
}

fn same(body: &str) -> Picture {
    same_after(&format!("system light {{ {body} }}"), 40)
}

fn at(picture: &Picture, x: usize, y: usize) -> [u8; 3] {
    picture[y * WIDTH + x]
}

#[test]
fn only_the_circle_is_seen_and_its_rim_is_half_as_bright() {
    let lit = same("screen.spotlight(LIGHT, 128, 112);");
    let day = same("");
    let backdrop = [82, 41, 156];
    let mut parts = [0; 3];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let [dx, dy] = [x as i32 * 2 + 1 - 256, y as i32 * 2 + 1 - 224];
            let far = dx * dx + dy * dy;
            let (part, color) = match far {
                0..=3600 => (0, at(&day, x, y)),
                3601..=8100 => (
                    1,
                    at(&day, x, y).map(|c| ((c >> 3 >> 1) as f32 * 8.2) as u8),
                ),
                _ => (2, backdrop),
            };
            parts[part] += 1;
            let found = at(&lit, x, y);
            let near = found.iter().zip(&color).all(|(a, b)| a.abs_diff(*b) < 5);
            assert!(near, "{x} {y}: {found:?}, not {color:?}");
        }
    }
    assert!(parts.iter().all(|&pixels| pixels > 2000), "{parts:?}");
}

#[test]
fn the_light_may_be_anywhere() {
    for (x, y) in [
        (0, 0),
        (255, 223),
        (256, 100),
        (-1, 100),
        (-20, 60),
        (-29, 60),
        (-44, 60),
        (-45, 60),
        (285, 60),
        (301, 60),
        (128, -44),
        (128, -45),
        (128, 268),
        (128, 269),
        (30000, 100),
        (-30000, -30000),
    ] {
        same(&format!("screen.spotlight(LIGHT, {x}, {y});"));
    }
}

#[test]
fn circles_have_all_sizes() {
    for look in [
        "1, 1", "0, 20", "128, 128", "127, 140", "254, 255", "20, 255",
    ] {
        for x in [128, 3, -100] {
            same(&format!(
                "let look: spotlight = spotlight({look}); screen.spotlight(look, {x}, 100);"
            ));
        }
    }
}

/// Beside a window the light ends, and the window is seen, also where the light is not.
#[test]
fn a_window_beside_the_light_is_seen_whole() {
    let day = same("");
    for (x, from, to) in [
        (128, 100, 256),
        (128, 0, 120),
        (90, 100, 256),
        (40, 100, 256),
        (128, 100, 100),
        (128, 140, 120),
        (3, 0, 100),
        (250, 200, 256),
        (-10, 0, 20),
        (-10, 8, 256),
        (128, -50, 30000),
        (170, 128, 129),
    ] {
        let lit = same(&format!(
            "screen.spotlight(LIGHT, {x}, 100); screen.spotlight_between(80, 40, {from}, {to});"
        ));
        // A tile of `front` far from every light.
        assert_eq!(at(&lit, 172, 82), at(&day, 172, 82), "{x} {from} {to}");
    }
}

#[test]
fn bands_cover_the_ones_before() {
    let day = same("");
    let body = "screen.spotlight(LIGHT, 128, 100);
        screen.spotlight_off(200, 100); screen.spotlight_off(-5, 10); screen.spotlight_off(20, 0);
        screen.spotlight_between(60, 40, 128, 256); screen.spotlight_off(80, 8);
        screen.spotlight_between(84, 2, 0, 128); screen.spotlight_off(-20, 10); screen.spotlight_off(224, 5);";
    let lit = same(body);
    for y in [0, 4, 80, 83, 86, 87, 200, 223] {
        let row = |picture: &Picture| picture[y * WIDTH..][..WIDTH].to_vec();
        assert!(row(&lit) == row(&day), "line {y}");
    }
}

/// What a frame says replaces what an earlier one did, and what it said itself before.
#[test]
fn it_changes_and_ends() {
    let steps = "system light {
        turn += 1;
        if turn < 10 { screen.spotlight(LIGHT, 60, 60); screen.spotlight_off(100, 20); }
        if turn >= 10 && turn < 20 { screen.spotlight(LIGHT, 0, 0); screen.spotlight_off(0, 50); screen.spotlight(LIGHT, 200, 160); }
        if turn >= 30 { screen.spotlight(LIGHT, 100, 60 + (turn.min(50) as i16)); if turn < 60 { screen.spotlight_off(8, 9); } }
    }";
    // The first frames of a console come later, so only pictures that stay are compared.
    let pictures = [100].map(|frames| same_after(steps, frames));
    assert!(pictures[0] == same("screen.spotlight(LIGHT, 100, 110);"));
    let ended = "system light { turn += 1; if turn < 20 { screen.spotlight(LIGHT, 60, 60); } }";
    assert!(same_after(ended, 60) == same(""));
    let none = "struct NoneYet { look: spotlight } let mut none_yet = NoneYet {};
        system light { screen.spotlight_off(8, 9); screen.spotlight(none_yet.look, 9, 9); }";
    assert!(same_after(none, 40) == same(""));
}

/// A picture that fades keeps the light, and one that is brighter than all of it has no rim.
#[test]
fn it_fades() {
    for fade in [0, 7, 14, 15, 16, 20, 31] {
        same(&format!(
            "screen.fade({fade}); screen.spotlight(LIGHT, 100, 100);"
        ));
    }
}

/// The other lines of their own, cells that change, and a stage beside it: all share the DMA.
#[test]
fn it_goes_with_all_else_that_is_sent() {
    let rest = "let DAY = stage(GROUND, PALE, DOT); let DUSK = stage(PALE, GROUND, DOT); let WAVE: wave = wave(6, 32);
        let BAR: gradient = gradient(0, color(0, 160, 80), 16, color(200, 0, 0));
        system light {
            turn += 1;
            screen.bar(BAR, 90);
            back.wave(0, 224, WAVE, turn.min(50));
            screen.spotlight(LIGHT, 100 + (turn.min(50) as i16), 100);
            screen.spotlight_between(150, 20, 120, 256);
            let kind = GROUND + (turn.min(50) & 1);
            for y in 0..14 { front.put(20, y * 2, kind); back.put(y * 2 + 1, 27, kind); }
            if turn == 25 { screen.stage(DUSK); }
        }";
    same_after(rest, 120);
}
