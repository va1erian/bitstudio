//! Text comes out right however soon it follows a page of more letters than a blank
//! sends, while music with samples plays.

use rivet_project::Target;

use super::opens_with;

/// Frames until all is written, however slowly.
const FRAMES: u32 = 240;

/// What the screen shows after two halves of a page with `between` amid them, and
/// `each` after every line.
fn page(target: Target, between: &str, each: &str) -> Vec<u8> {
    let opening = format!(
        "play_music(BATTLE_SONG);
        fade_in();
        window(LEFT, 0, 32, 28);
        wait(1);
        for place in 0..24 {{
            if place == 12 {{ {between} }}
            label(LEFT + 1 + place / 12 * 15, 1 + place % 12 * LINE, ITEM_NAMES[Item.at(place % 20 + 1, Item::Nothing)]);
            {each}
        }}
        loop {{ wait(1); }}"
    );
    let mut machine = opens_with(target, &opening, "");
    for _ in 0..FRAMES {
        machine.step(Default::default()).expect("it runs");
    }
    machine.picture().to_vec()
}

fn follows_a_page(target: Target) {
    let slowly = page(target, "", "wait(5);");
    let wrong: Vec<(u32, usize)> = (0..10)
        .map(|pause| {
            let shown = page(target, &"wait(1);".repeat(pause as usize), "");
            let pixels = shown.chunks(4).zip(slowly.chunks(4));
            (pause, pixels.filter(|(a, b)| a != b).count())
        })
        .filter(|&(_, pixels)| pixels > 0)
        .collect();
    assert_eq!(wrong, [], "frames between the halves, and wrong pixels");
}

#[test]
fn letters_can_follow_a_long_page_on_the_mega_drive() {
    follows_a_page(Target::MegaDrive);
}

#[test]
fn letters_can_follow_a_long_page_on_the_super_nintendo() {
    follows_a_page(Target::Snes);
}
