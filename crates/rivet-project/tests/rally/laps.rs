//! Laps, picture by picture on each machine, and those that `tools/rally_art/lap.py` found.

use super::*;

/// The signs of the race are in the rows above.
const BELOW_SIGNS: usize = 32;
/// The step after the first picture of a race that is the first to feel the buttons.
const FIRST_STEP: u32 = 177;

/// The fastest laps that the search found, as input scripts from the first step on. Their
/// first line says how many steps the lap takes, without the way to the line. After a change
/// to `handling.rv` or a road they are made anew: `python tools/rally_art/lap.py world
/// crates/rivet-project/tests/rally/furrow.keys`.
const LAPS: [&str; 3] = [
    include_str!("furrow.keys"),
    include_str!("quarry.keys"),
    include_str!("proving.keys"),
];

/// What a screen `wide` pixels wide shows of a picture, without the signs.
fn middle(machine: &dyn Machine, wide: usize) -> Vec<u8> {
    let own = machine.size().0 as usize;
    let left = (own - wide) / 2;
    let rows = machine.picture().chunks_exact(own * 4).skip(BELOW_SIGNS);
    rows.flat_map(|row| row[left * 4..(left + wide) * 4].to_vec())
        .collect()
}

/// Shows a race on a console beside the PC. A late frame would put them out of step.
fn keeps_up_with_the_pc(
    mut pc: Box<dyn Machine>,
    mut console: Box<dyn Machine>,
    keys: &Script,
    frames: u32,
) {
    let wide = console.size().0 as usize;
    let mut before = Vec::new();
    let mut still = 0;
    for frame in 0..frames {
        let pad = keys.pads(frame)[0];
        step(&mut *pc, pad);
        step(&mut *console, pad);
        let (shown, wanted) = (middle(&*console, wide), middle(&*pc, wide));
        let mut pairs = pixels(&shown).zip(pixels(&wanted));
        assert!(pairs.all(|(a, b)| alike(a, b)), "frame {frame} differs");
        still += u32::from(frame >= STARTING && shown == before);
        before = shown;
    }
    // Only a car that hardly moves leaves a picture as it was.
    assert!(
        still < frames / 50,
        "{still} of {frames} pictures stood still"
    );
}

fn shows_a_demonstration(name: &str, target: Target) {
    let copy = with_spy(name, "");
    without_luck(&copy);
    let [pc, console] = [Target::Pc, target].map(|target| demonstration(&copy, target));
    keeps_up_with_the_pc(pc, console, &Script::default(), STARTING + LAP);
}

/// A player among the others, with drifts, jumps and all grounds. Nobody is pushed and nothing
/// hits the player, or the buttons would no longer lead along the road.
fn shows_a_player(name: &str, target: Target, track: usize) {
    let copy = with_spy(name, "");
    choose_track(&copy, track as u16);
    without_luck(&copy);
    replace(&copy, "cars.rv", "part(i, j, x, y);", "");
    let can = "fn can_happen(car: u16) -> bool {";
    let not = format!("{can} if car == 0 {{ return false; }}");
    replace(&copy, "mishaps.rv", can, &not);
    // Signs at the edges are elsewhere on a wider picture.
    replace(
        &copy,
        "items.rv",
        "system show_item if ",
        "system show_item if false && ",
    );
    replace(&copy, "thrown.rv", "if !player.drives ||", "if true ||");
    let race = |target| until_the_race(start(&copy, target), Pad(Button::Start as u16));
    keeps_up_with_the_pc(
        race(Target::Pc),
        race(target),
        &keys(track),
        last_step(track),
    );
}

#[test]
fn the_mega_drive_keeps_up_with_the_pc() {
    shows_a_demonstration("rally-md", Target::MegaDrive);
}

#[test]
fn the_super_nintendo_keeps_up_with_the_pc() {
    shows_a_demonstration("rally-snes", Target::Snes);
}

#[test]
fn a_player_on_a_mega_drive_sees_what_one_on_a_pc_does() {
    shows_a_player("rally-player-md", Target::MegaDrive, 1);
    shows_a_player("rally-player-md", Target::MegaDrive, 2);
}

#[test]
fn a_player_on_a_super_nintendo_sees_what_one_on_a_pc_does() {
    shows_a_player("rally-player-snes", Target::Snes, 1);
    shows_a_player("rally-player-snes", Target::Snes, 2);
}

/// The buttons of the lap that was found, from the first picture of a race on.
fn keys(track: usize) -> Script {
    let later = |line: &str| {
        let (frame, held) = line.split_once(' ')?;
        let frame: u32 = frame.parse().ok()?;
        Some(format!("{} {held}\n", frame + FIRST_STEP))
    };
    let script: String = LAPS[track].lines().filter_map(later).collect();
    Script::parse(&script).expect("a script")
}

/// The frame in which the last buttons of a lap are pressed.
fn last_step(track: usize) -> u32 {
    let last = LAPS[track]
        .lines()
        .last()
        .and_then(|line| line.split(' ').next());
    FIRST_STEP
        + last
            .and_then(|frame| frame.parse::<u32>().ok())
            .expect("a frame")
}

/// The lap takes as long in the game as in the search, to the step.
fn is_driven_as_it_was_found(name: &str, track: usize) {
    let spy = "let mut crossed: i16 = 0;
    system spy if mode == Mode::Race && passed_stops[0] > crossed {
        let lap = (track.end - track.first) as i16;
        if crossed == 0 || passed_stops[0] > lap {
            log(frames as i32);
            crossed = if crossed == 0 { lap } else { 32000 };
        }
    }";
    let copy = with_spy(name, spy);
    choose_track(&copy, track as u16);
    leave_the_others_out(&copy);
    let machine = start(&copy, Target::Pc);
    let mut machine = until_the_race(machine, Pad(Button::Start as u16));
    let keys = keys(track);
    let mut crossings = Vec::new();
    for frame in 0..STARTING + LAP {
        step(&mut *machine, keys.pads(frame)[0]);
        crossings.extend(logged(&mut *machine));
    }
    let found: i32 = (LAPS[track].lines().next())
        .and_then(|line| line.split(' ').nth(1)?.parse().ok())
        .expect("the steps of the lap");
    // A step is two frames.
    assert_eq!(crossings.len(), 2, "crossings of the line");
    assert_eq!(crossings[1] - crossings[0], found * 2);
}

/// Takes the other cars out of the maps, as the search knows none.
pub fn leave_the_others_out(copy: &Path) {
    for map in ["world.map", "quarry.map", "proving.map"] {
        let file = copy.join("maps").join(map);
        let text = std::fs::read_to_string(&file).expect("a map");
        let alone = |line: &&str| !line.starts_with("thing car") || line.contains("number=0");
        let kept: Vec<&str> = text.lines().filter(alone).collect();
        std::fs::write(&file, kept.join("\n")).expect("a copy");
    }
}

#[test]
fn the_best_lap_of_the_search_is_driven_on_first_furrow() {
    is_driven_as_it_was_found("rally-lap-furrow", 0);
}

#[test]
fn the_best_lap_of_the_search_is_driven_on_long_drop() {
    is_driven_as_it_was_found("rally-lap-quarry", 1);
}

#[test]
fn the_best_lap_of_the_search_is_driven_on_the_proving_ground() {
    is_driven_as_it_was_found("rally-lap-proving", 2);
}
