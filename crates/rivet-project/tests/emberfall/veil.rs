//! The dark around a light, which a Mega Drive has as a ring of sprites over black tiles
//! (`veil.md.rv`): nothing is lit beyond it, and neither windows nor floors with light spoil it.

use rivet_machine::{Machine, Pad};
use rivet_project::Target;

use super::{is_dark, opens_with};

const WIDTH: usize = 320;
/// The light of the largest circle: nothing is farther from its middle than 72 pixels.
const ACROSS: usize = 144;

const WALKS: &str = "
    fn lead_on(dir: Dir, steps: i16) {
        for i in 0..steps {
            step_party(dir);
            while leader[Walk].left > 0 { wait(1); }
        }
    }
    fn alone_in(area: Area, x: i16, y: i16) {
        glow = 5;
        enter_area(area, x, y, Dir::Down);
        for (e: Entity, Prowler) { e.despawn(); }
        for (e: Entity, Wander) { e.despawn(); }
        lights_on();
    }";

fn steps(machine: &mut dyn Machine, frames: usize) {
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
    }
}

/// The most that a part of the colour of the dark has, which is not quite black on a PC.
const DARK: u8 = 24;

/// Where a picture does not have the colour of the dark.
fn lit(machine: &dyn Machine) -> Vec<bool> {
    let pixels = machine.picture().as_chunks::<4>().0.iter();
    let is_lit =
        |[red, green, blue, _]: &[u8; 4]| [red, green, blue].iter().any(|&&part| part > DARK);
    pixels.map(is_lit).collect()
}

/// How wide and high the part is that is not black.
fn extent(lit: &[bool]) -> (usize, usize) {
    let span = |places: &mut dyn Iterator<Item = usize>| {
        let first = places.next().expect("something is lit");
        let (least, most) = places.fold((first, first), |(a, b), at| (a.min(at), b.max(at)));
        most - least + 1
    };
    let places = || (0..lit.len()).filter(|at| lit[*at]);
    (
        span(&mut places().map(|at| at % WIDTH)),
        span(&mut places().map(|at| at / WIDTH)),
    )
}

/// In all four directions, with the camera and without it: Hearthrow ends to the right.
#[test]
fn nothing_is_lit_beyond_the_ring() {
    let opening = "set(Flag::HearthSeen); alone_in(Area::Hearthrow, 26, 35);
        lead_on(Dir::Right, 14); lead_on(Dir::Up, 7); lead_on(Dir::Down, 7); lead_on(Dir::Left, 14);
        fade_out(); wait(30000);";
    let mut machine = opens_with(Target::MegaDrive, opening, WALKS);
    let mut most = (0, 0);
    let mut walked = 0;
    for frame in 0..800 {
        steps(machine.as_mut(), 1);
        if is_dark(machine.as_ref()) {
            continue;
        }
        let (wide, high) = extent(&lit(machine.as_ref()));
        assert!(wide <= ACROSS && high <= ACROSS, "{frame}: {wide}x{high}");
        most = (most.0.max(wide), most.1.max(high));
        walked += 1;
    }
    assert!(walked > 42 * 8, "{walked} frames");
    assert!(most.0 > ACROSS - 8 && most.1 > ACROSS - 8, "{most:?}");
}

/// Whoever walks on as soon as a window has closed sees no more of the dark that was under it.
#[test]
fn windows_leave_nothing_behind() {
    let ends_with = |window: &str| {
        let opening = format!(
            "set(Flag::HearthSeen); alone_in(Area::Hearthrow, 26, 35);
            for i in 0..3 {{ {window} lead_on(Dir::Right, 1); }}
            lead_on(Dir::Up, 1); wait(30000);"
        );
        let mut machine = opens_with(Target::MegaDrive, &opening, WALKS);
        steps(machine.as_mut(), 500);
        lit(machine.as_ref())
    };
    let window =
        "veil_makes_room(2, 19, 36, 8); window(2, 19, 36, 8); wait(2); close(2, 19, 36, 8);";
    assert!(ends_with("") == ends_with(window));
}

/// The ring is in front of all else, so it makes room for what is to be read.
#[test]
fn windows_are_in_front_of_the_dark() {
    let shows = |light: &str| {
        let opening = format!(
            "set(Flag::HearthSeen); alone_in(Area::Hearthrow, 26, 35); {light}
            window(2, 12, 36, 14); wait(30000);"
        );
        let mut machine = opens_with(Target::MegaDrive, &opening, WALKS);
        steps(machine.as_mut(), 300);
        machine.picture().to_vec()
    };
    let (by_day, in_the_dark) = (shows("dark_here.on = false; draw_area();"), shows(""));
    let part = |picture: &[u8]| -> Vec<u8> {
        // Without the right and the lower edge, where its shadow lets through what is behind.
        let rows = (12 * 8..25 * 8).map(|y| (y * WIDTH + 2 * 8) * 4..(y * WIDTH + 37 * 8) * 4);
        rows.flat_map(|row| picture[row].to_vec()).collect()
    };
    assert!(by_day != in_the_dark, "it is not dark");
    assert!(part(&by_day) == part(&in_the_dark));
}

/// A PC hides the dark line by line, so such a floor is easy for it. The ring leaves the same floors
/// alone, and its dots end within the rim that a PC has.
#[test]
fn a_floor_with_light_ends_the_ring() {
    for (x, y) in [(8, 45), (9, 44), (10, 68), (11, 70), (15, 51)] {
        let shown = |target: Target, light: &str| {
            let opening = format!(
                "set(Flag::TowerSeen); set(Flag::MirrorLit); alone_in(Area::Tower, {x}, {y});
                {light} wait(30000);"
            );
            let mut machine = opens_with(target, &opening, WALKS);
            steps(machine.as_mut(), 300);
            machine
        };
        let ring = lit(shown(Target::MegaDrive, "").as_ref());
        let circle = shown(Target::Pc, "");
        let day = shown(Target::Pc, "dark_here.on = false; draw_area();");
        let seen = lit(circle.as_ref());
        let pixels = |machine: &dyn Machine| machine.picture().as_chunks::<4>().0.to_vec();
        let (circle, day) = (pixels(circle.as_ref()), pixels(day.as_ref()));
        let count = |wrong: &dyn Fn(usize) -> bool| (0..ring.len()).filter(|&at| wrong(at)).count();
        let beyond = count(&|at| ring[at] && !seen[at]);
        let missing = count(&|at| seen[at] && circle[at] == day[at] && !ring[at]);
        assert!(
            beyond < 40 && missing < 40,
            "{x}, {y}: {beyond}, {missing} pixels"
        );
    }
}
