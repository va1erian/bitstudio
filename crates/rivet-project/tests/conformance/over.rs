//! `screen.draw_over`: pictures in front of tiles that are over all other sprites.

use rivet_machine::Pad;
use rivet_project::{Target, Unsaved};

use super::common::machine;
use super::layer::{colours, ground, png};
use super::{HEIGHT, WIDTH};

/// A picture of one colour, with a corner that is clear.
fn plain(side: usize, color: [u8; 3]) -> Vec<u8> {
    png(side, side, |x, y| (x + y > 2).then_some(color))
}

fn files() -> Unsaved {
    Unsaved::from([
        ("ground.png".into(), ground()),
        ("small.png".into(), plain(8, [255, 0, 0])),
        ("large.png".into(), plain(16, [0, 0, 255])),
        ("wide.png".into(), plain(40, [0, 255, 0])),
    ])
}

/// Which colours show in the left 256 columns after some frames.
fn shown(source: &str, target: Target) -> Vec<[bool; 3]> {
    let mut machine = machine(source, &files(), target);
    for _ in 0..40 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    colours(machine.as_ref())
}

/// What all machines show, which has to be the same.
fn same(source: &str) -> Vec<[bool; 3]> {
    let [pc, consoles @ ..] = Target::FLAT.map(|target| (target, shown(source, target)));
    for (target, picture) in consoles {
        let wrong = (0..WIDTH * HEIGHT).find(|&at| picture[at] != pc.1[at]);
        let place = wrong.map(|at| (at % WIDTH, at / WIDTH));
        assert_eq!(place, None, "a pixel differs on {}", target.title());
    }
    pc.1
}

const NAMES: &str = "let GROUND = tiles(\"ground.png\"); let SMALL = image(\"small.png\", 8, 8); let LARGE = image(\"large.png\", 16, 16);
    let WIDE = image(\"wide.png\", 40, 40);
    on start { back.fill(0, 0, 40, 28, (GROUND + 2).over());
        front.fill(0, 0, 20, 28, (GROUND + 3).over()); }";

/// All ways through the runtimes: images of one piece and of more, flipped, remembered from
/// the one before, and over each edge. A Super Nintendo shows 34 tiles of sprites on a line.
#[test]
fn it_is_over_all_tiles_wherever_it_is_and_however_it_is_flipped() {
    let draw = |name: &str, side: i32, y: i32| {
        (0..4).fold(String::new(), |all, flip| {
            let x = 4 + flip * (side + 5);
            all + &format!(
                "screen.draw_over({name}, 0, {x}, {y}, {flip}); screen.draw({name}, 0, {x}, {}, {flip});",
                y + side + 2
            )
        })
    };
    let whole = draw("SMALL", 8, 20) + &draw("LARGE", 16, 50) + &draw("WIDE", 40, 100);
    // Apart from those, as a Super Nintendo has room for 128 pieces.
    let mut cut = String::new();
    for (x, y) in [
        (-4, 60),
        (-20, 200),
        (100, -5),
        (230, 212),
        (-300, 0),
        (0, 300),
    ] {
        for name in ["SMALL", "LARGE", "WIDE"] {
            cut += &format!("screen.draw_over({name}, 0, {x}, {y}, 0);");
        }
    }
    for body in [whole, cut] {
        let picture = same(&format!("{NAMES} system show {{ {body} }}"));
        // The tiles, which fill the screen, are neither red nor blue.
        for sprite in [[true, false, false], [false, false, true]] {
            assert!(picture.contains(&sprite));
        }
    }
}

#[test]
fn the_earlier_sprite_is_in_front_and_the_next_one_is_not_over() {
    let body = "screen.draw_over(LARGE, 0, 40, 40, 0); screen.draw(LARGE, 0, 80, 40, 0);
        screen.draw(SMALL, 0, 104, 40, 0); screen.draw_over(LARGE, 0, 100, 36, 0);
        screen.draw_over(SMALL, 0, 144, 40, 0); screen.draw(LARGE, 0, 140, 36, 0);
        screen.draw_over(SMALL, 0, 200, 36, 0); screen.draw_over(LARGE, 0, 196, 30, 0);";
    same(&format!("{NAMES} system show {{ {body} }}"));
}

/// A full list has no room for more, and what is in it stays as it is.
#[test]
fn a_full_list_takes_no_more() {
    let body = "for i in 0..150 { screen.draw(SMALL, 0, i % 25 * 10, i / 25 * 10 + 8, 0); }
        screen.draw_over(LARGE, 0, 200, 200, 0);";
    for target in Target::FLAT {
        let source = format!("{NAMES} system show {{ {body} }}");
        let with = shown(&source, target);
        let without = source.replace("screen.draw_over(LARGE, 0, 200, 200, 0);", "");
        assert!(with == shown(&without, target), "{target:?}");
    }
}

/// The frames of a streamed image have rooms, and their first picture is on its way.
#[test]
fn a_streamed_picture_can_be_over_too() {
    let names = NAMES.replace(
        "image(\"large.png\", 16, 16)",
        "image(\"large.png\", 16, 16, 2)",
    );
    assert_ne!(names, NAMES);
    let body = "screen.draw_over(LARGE, 0, 40, 40, 0); screen.draw_over(LARGE, 0, 80, 40, 1);
        screen.draw(LARGE, 0, 120, 40, 0);";
    same(&format!("{names} system show {{ {body} }}"));
}
