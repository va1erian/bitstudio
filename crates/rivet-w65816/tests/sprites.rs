//! The short ways a sprite can take, at the limits of each: what they show must be what the long
//! way shows.

mod common;

#[path = "common/assets.rs"]
mod assets;

#[path = "common/console.rs"]
mod console;

#[path = "common/program.rs"]
mod program;

use assets::*;
use console::{Console, boot};
use program::*;
use rivet_mir::Stmt;

/// Images of [`assets::assets`]: one large piece, and a large one beside two small ones.
const QUARTERS: i32 = 0;
const PARTS: i32 = 2;

/// Shows `sprites` in each frame.
fn shown(mut sprites: Vec<Stmt>) -> Console {
    sprites.push(end_frame());
    let forever = Stmt::Loop {
        cond: None,
        body: sprites,
        step: vec![],
    };
    let mut program = program(
        vec![],
        vec![],
        vec![func("main", 0, vec![], None, vec![forever])],
    );
    program.assets = assets::assets();
    let mut console = boot(&program);
    console.run(10);
    console
}

/// What [`mirrored_parts`] sees.
const MIRRORED: [&str; 4] = ["green", "blue", "red", "red"];

fn quarters(console: &Console, x: u32, y: u32) -> [&'static str; 4] {
    [(0, 0), (8, 0), (0, 8), (8, 8)].map(|(dx, dy)| console.color(x + dx, y + dy))
}

/// The upper small piece, the lower one and the ends of the large one, if `PARTS` is mirrored.
fn mirrored_parts(console: &Console, x: u32, y: u32) -> [&'static str; 4] {
    [(0, 0), (0, 8), (8, 0), (23, 15)].map(|(dx, dy)| console.color(x + dx, y + dy))
}

#[test]
fn a_picture_that_was_remembered_forgets_its_flips() {
    let flips = [0, 0, 1, 0, 3, 3, 2, 0];
    let sprites = flips.iter().enumerate();
    let console = shown(
        sprites
            .map(|(i, flip)| sprite(QUARTERS, 0, 8 + 24 * i as i32, 40, *flip))
            .collect(),
    );
    for (i, flip) in flips.iter().enumerate() {
        let want = match flip {
            0 => ["red", "green", "blue", "white"],
            1 => ["green", "red", "white", "blue"],
            2 => ["blue", "white", "red", "green"],
            _ => ["white", "blue", "green", "red"],
        };
        assert_eq!(
            quarters(&console, 8 + 24 * i as u32, 40),
            want,
            "sprite {i}"
        );
    }
}

#[test]
fn mirrored_images_reach_all_edges() {
    // Wholly on the screen, in its corners.
    let corners = [(0, 0), (232, 0), (0, 208), (232, 208)];
    let place = |(x, y): (u32, u32)| sprite(PARTS, 0, x as i32, y as i32, 1);
    let console = shown(corners.map(place).to_vec());
    for (x, y) in corners {
        assert_eq!(mirrored_parts(&console, x, y), MIRRORED, "at {x},{y}");
    }
    // One pixel further, the long way cuts it off and nothing comes in on the other side.
    let console = shown(vec![
        sprite(PARTS, 0, 233, 100, 1),
        sprite(PARTS, 0, -1, 40, 1),
    ]);
    assert_eq!(console.color(233, 100), "green");
    assert_eq!(console.color(255, 100), "red");
    assert_eq!(console.color(0, 100), "black");
    assert_eq!(console.color(6, 40), "green");
    assert_eq!(console.color(7, 40), "red");
    assert_eq!(console.color(255, 40), "black");
}

#[test]
fn a_full_list_takes_the_pieces_that_still_fit() {
    // 42 times three pieces leave room for two of the next one.
    let row = |i: i32| (8 + i % 7 * 32, 8 + i / 7 * 24);
    let mut sprites: Vec<Stmt> = (0..42)
        .map(|i| {
            let (x, y) = row(i);
            sprite(PARTS, 0, x, y, 1)
        })
        .collect();
    sprites.push(sprite(PARTS, 0, 100, 180, 1));
    sprites.push(sprite(QUARTERS, 0, 160, 180, 1));
    let console = shown(sprites);
    for i in 0..42 {
        let (x, y) = row(i);
        let [upper, lower, first, _] = mirrored_parts(&console, x as u32, y as u32);
        assert_eq!(
            [upper, lower, first],
            ["green", "blue", "red"],
            "sprite {i}"
        );
    }
    assert_eq!(console.color(108, 180), "red");
    assert_eq!(console.color(100, 180), "green");
    assert_eq!(console.color(100, 188), "black", "the third piece");
    assert_eq!(console.color(160, 180), "black", "the last sprite");
}

/// Only the colours that changed go up again: those of cells, or those of sprites.
#[test]
fn colours_of_cells_and_of_sprites_change_without_the_others() {
    const BLUE_LIGHT: [u8; 3] = [0, 0, 255];
    for (changed, wanted) in [
        (vec![1], ["blue", "red"]),
        (vec![7 * 16 + 1], ["red", "blue"]),
        (vec![1, 7 * 16 + 1], ["blue", "blue"]),
    ] {
        let mut body = vec![set_cell(1, 1, 1, i32::from(RED))];
        // The first colours are up after this, and nothing waits any more.
        body.extend([end_frame(), end_frame()]);
        body.extend(changed.iter().map(|&color| set_color(color, BLUE_LIGHT)));
        body.push(Stmt::Loop {
            cond: None,
            body: vec![sprite(QUARTERS, 0, 64, 64, 0), end_frame()],
            step: vec![],
        });
        let mut program = program(vec![], vec![], vec![func("main", 0, vec![], None, body)]);
        program.assets = assets::assets();
        let mut console = boot(&program);
        console.run(30);
        let seen = [console.color(12, 12), console.color(64, 64)];
        assert_eq!(seen, wanted, "{changed:?}");
    }
}
