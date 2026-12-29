//! When the light in the dark gets larger or smaller, or a window opens beside it: each picture
//! on the way there is that of before or that of after, and no window is drawn over.

use rivet_machine::{Machine, Pad};
use rivet_project::Target;

use super::{is_dark, opens_with};

const WIDTH: usize = 320;

const IN_HEARTHROW: &str = "
    fn alone_in_hearthrow() {
        set(Flag::HearthSeen);
        glow = 5;
        enter_area(Area::Hearthrow, 26, 35, Dir::Down);
        for (e: Entity, Prowler) { e.despawn(); }
        for (e: Entity, Wander) { e.despawn(); }
        lights_on();
        wait(30);
    }";

/// The pictures of so many frames, from the first that is not dark.
fn pictures(machine: &mut dyn Machine, frames: usize) -> Vec<Vec<u8>> {
    let mut shown = Vec::new();
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
        if !shown.is_empty() || !is_dark(machine) {
            shown.push(machine.picture().to_vec());
        }
    }
    shown
}

/// The pixels of a window: from a tile on, so many tiles wide and high.
fn part(picture: &[u8], [x, y, wide, high]: [usize; 4]) -> Vec<u8> {
    let rows = (y * 8..(y + high) * 8).map(|row| (row * WIDTH + x * 8) * 4);
    rows.flat_map(|from| picture[from..from + wide * 8 * 4].to_vec())
        .collect()
}

/// In how many pixels one is dark and the other is not. The upper left corner is dark in all.
fn lit_apart(one: &[u8], other: &[u8]) -> usize {
    let lit = |picture: &[u8]| -> Vec<bool> {
        let pixels = picture.as_chunks::<4>().0.iter();
        pixels.map(|pixel| pixel[..] != picture[..4]).collect()
    };
    let pairs = lit(one).into_iter().zip(lit(other));
    pairs.filter(|(one, other)| one != other).count()
}

/// The ring is in front of windows, so it has to be gone when the first one comes.
#[test]
fn a_window_is_whole_from_its_first_picture() {
    let opening = "alone_in_hearthrow(); window(2, 12, 36, 14); wait(30000);";
    let mut machine = opens_with(Target::MegaDrive, opening, IN_HEARTHROW);
    let shown = pictures(machine.as_mut(), 500);
    let last = shown.last().expect("something is shown");
    // Its upper left corner is far from the light.
    let corner = |picture: &[u8]| part(picture, [2, 12, 3, 3]);
    let inside = |picture: &[u8]| part(picture, [2, 12, 35, 13]);
    assert!(corner(last) != corner(&shown[0]), "no window opens");
    let first = shown.iter().position(|p| corner(p) == corner(last));
    for (after, picture) in shown[first.expect("the last has it")..].iter().enumerate() {
        assert!(inside(picture) == inside(last), "{after} frames after it");
    }
}

/// The tiles and the sprites of the dark change in the same picture.
#[test]
fn each_size_of_the_light_follows_the_last_at_once() {
    let sizes = [3, 0, 1, 2, 3, 1];
    let shows: String = sizes
        .map(|size| format!("dark_shows({size}); wait(40);"))
        .concat();
    // At the end it is day: all that a ring would leave behind is to be seen there.
    let opening = format!(
        "alone_in_hearthrow(); {shows}
        set(Flag::VailComes); show_new_light(); wait(30000);"
    );
    let mut machine = opens_with(Target::MegaDrive, &opening, IN_HEARTHROW);
    let shown = pictures(machine.as_mut(), 600);
    // What stays for a while is a picture that is meant to be.
    let near = |one: &[u8], other: &[u8]| lit_apart(one, other) < 40;
    let mut settled: Vec<&Vec<u8>> = Vec::new();
    for pair in shown.windows(20).step_by(5) {
        if pair.iter().all(|p| near(p, &pair[0])) && !settled.iter().any(|p| near(p, &pair[0])) {
            settled.push(&pair[0]);
        }
    }
    assert_eq!(settled.len(), 5, "four sizes and the day");
    // The colours come and go at the beginning.
    let begins = shown.iter().position(|p| near(p, settled[0]));
    for (frame, picture) in shown.iter().enumerate().skip(begins.expect("it is there")) {
        let nearest = settled.iter().map(|p| lit_apart(p, picture)).min();
        assert!(
            nearest < Some(40),
            "{frame}: {nearest:?} pixels are of neither"
        );
    }
}

/// The step on which the lantern gets as small as it can be is also one onto a closed door.
#[test]
fn a_light_that_fails_spares_the_window_of_that_step() {
    for target in [Target::MegaDrive, Target::Snes, Target::Pc] {
        let shows = |lantern: i16| {
            let opening = format!(
                "set(Flag::PageTorn); set(Flag::FiresOut); lantern = {lantern};
                enter_area(Area::Village, 38, 8, Dir::Up); lights_on();
                for (e: Entity, Prowler) {{ e.despawn(); }}
                for (e: Entity, Wander) {{ e.despawn(); }}
                wait(30); stepping = true; step_party(Dir::Up);"
            );
            let mut machine = opens_with(target, &opening, "");
            let shown = pictures(machine.as_mut(), 500);
            let picture = shown.last().expect("something is shown").clone();
            picture[picture.len() / 2..].to_vec()
        };
        assert!(shows(12) == shows(13), "{target:?}");
    }
}
