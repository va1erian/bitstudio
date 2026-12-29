//! The consoles draw the same pictures, each with its own colours. Here a Super Nintendo gets those
//! of the Mega Drive, dot for dot; the finer ones that it has are seen to show the same things.

use std::collections::HashMap;

use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Target, Unsaved};

use super::{ROOT, built, main_file, main_with, opens_with};

/// The columns of a Mega Drive's picture beside that of a Super Nintendo.
const SIDE: usize = 32;

type Color = [u8; 3];

/// The side of what [`resembles`] compares, how much its colours may be off, and how many of
/// them a picture may have that are more so.
const BLOCK: usize = 8;
const FAR: u32 = 40;
const MOVED: usize = 4;

/// How the names of the finer pictures end, and those of the others.
const FINER: [&str; 2] = [".snes.pc.png", ".png"];

/// The game with the pictures that a Mega Drive has.
fn coarse(target: Target, main: String) -> Box<dyn Machine> {
    let mut files = Unsaved::from([("src/main.rv".to_owned(), main.into_bytes())]);
    for entry in std::fs::read_dir(format!("{ROOT}/gfx")).expect("the pictures") {
        let name = entry.expect("a picture").file_name();
        let name = name.to_str().expect("a name");
        if let Some(stem) = name.strip_suffix(FINER[0]) {
            let common = format!("{ROOT}/gfx/{stem}{}", FINER[1]);
            let common = std::fs::read(common).expect("the common picture");
            files.insert(format!("gfx/{name}"), common);
        }
    }
    built(target, files)
}

fn color(machine: &dyn Machine, x: usize, y: usize) -> Color {
    let at = (y * machine.size().0 as usize + x) * 4;
    let pixel = &machine.picture()[at..at + 3];
    [pixel[0], pixel[1], pixel[2]]
}

/// How many frames later than the Mega Drive the Super Nintendo may start: it first
/// fills the memory of its sound processor, which takes longer the better the
/// recordings are.
const LATER: usize = 24;

/// Checks that the machines show the same down to line `lines`: wherever the
/// Super Nintendo has a colour, the Mega Drive has the one it is rounded to.
fn alike(scene: &str, mega_drive: &dyn Machine, snes: &dyn Machine, lines: usize) {
    if let Err(difference) = compare(mega_drive, snes, lines) {
        panic!("{scene}: {difference}");
    }
}

/// The same for pictures that move with time, as the Super Nintendo starts later.
fn alike_in_time(scene: &str, mega_drive: &dyn Machine, snes: &mut dyn Machine) {
    for _ in 0..LATER {
        if compare(mega_drive, snes, 224).is_ok() {
            return;
        }
        snes.step(Default::default()).expect("it runs");
    }
    alike(scene, mega_drive, snes, 224);
}

fn compare(mega_drive: &dyn Machine, snes: &dyn Machine, lines: usize) -> Result<(), String> {
    let colors = rounded(mega_drive, snes, lines)?;
    // The map of the world, in ink and two washes, has the fewest: 21.
    if colors <= 20 {
        return Err(format!("there are only {colors} colours"));
    }
    Ok(())
}

/// How many colours the Super Nintendo shows, if the Mega Drive has one for each.
fn rounded(mega_drive: &dyn Machine, snes: &dyn Machine, lines: usize) -> Result<usize, String> {
    let mut rounded: HashMap<Color, Color> = HashMap::new();
    for y in 0..lines {
        for x in 0..snes.size().0 as usize {
            let coarse = color(mega_drive, x + SIDE, y);
            let fine = color(snes, x, y);
            let known = *rounded.entry(fine).or_insert(coarse);
            if known != coarse {
                return Err(format!("{fine:?} is {known:?} and {coarse:?} at {x}, {y}"));
            }
        }
    }
    Ok(rounded.len())
}

/// Both consoles, some time after the same opening.
fn both(opening: &str) -> [Box<dyn Machine>; 2] {
    [Target::MegaDrive, Target::Snes].map(|target| {
        let mut machine = coarse(target, main_with(opening, ""));
        for _ in 0..300 {
            machine.step(Default::default()).expect("it runs");
        }
        machine
    })
}

/// Opens the game in the same way on both consoles and compares what they show.
fn same(scene: &str, opening: &str) {
    let [mega_drive, mut snes] = both(opening);
    alike_in_time(scene, mega_drive.as_ref(), snes.as_mut());
}

/// How many frames after the button both consoles stand still in the next scene.
const SETTLED: usize = 200;

/// Compares scenes that one program shows one after the other, each when A is pressed: to build
/// a program for each of them takes longer than all else.
fn same_one_by_one(scenes: &[(&str, String)]) {
    let (mut opening, mut declarations) = (String::new(), String::new());
    for (number, (_, script)) in scenes.iter().enumerate() {
        declarations += &format!("fn scene_{number}() {{ {script} }}\n");
        opening += &format!("scene_{number}(); while !pad.pressed.a {{ wait(1); }} fade_out();\n");
    }
    let mut machines = [Target::MegaDrive, Target::Snes]
        .map(|target| coarse(target, main_with(&opening, &declarations)));
    let mut finer = opens_with(Target::Snes, &opening, &declarations);
    let mut before = Vec::new();
    for (number, (scene, _)) in scenes.iter().enumerate() {
        let mut button = Pad(0);
        button.set(Button::A, number > 0);
        for machine in machines.iter_mut().chain([&mut finer]) {
            for frame in 0..if number == 0 { 300 } else { SETTLED } {
                let pad = if frame < 3 { button } else { Pad(0) };
                machine.step([pad, Pad(0)]).expect("it runs");
            }
        }
        let [mega_drive, snes] = &mut machines;
        assert!(mega_drive.picture() != before, "{scene} did not come");
        before = mega_drive.picture().to_vec();
        // A colour of the sky that is sent a moment late shows as a dot on a Mega Drive, for one
        // frame: see `frame.s`. The next one has none there.
        if compare(mega_drive.as_ref(), snes.as_ref(), 224).is_err() {
            mega_drive.step(Default::default()).expect("it runs");
        }
        alike_in_time(scene, mega_drive.as_ref(), snes.as_mut());
        resembles(scene, snes.as_ref(), finer.as_ref());
    }
}

/// Checks that finer colours show the same things: seen from so far that dots are even colours, only
/// what moves may be another.
fn resembles(scene: &str, snes: &dyn Machine, finer: &dyn Machine) {
    let (wide, high) = (
        snes.size().0 as usize / BLOCK,
        snes.size().1 as usize / BLOCK,
    );
    let other = |x, y| {
        let [one, two] = [snes, finer].map(|machine| from_afar(machine, x, y));
        one.iter().zip(two).any(|(a, b)| a.abs_diff(b) > FAR)
    };
    let places = (0..high).flat_map(|y| (0..wide).map(move |x| (x, y)));
    let others = places.filter(|&(x, y)| other(x, y)).count();
    assert!(
        others <= MOVED,
        "{scene}: {others} of {} blocks",
        wide * high
    );
    assert!(snes.picture() != finer.picture(), "{scene} is not finer");
}

/// The mean of the colours in a block.
fn from_afar(machine: &dyn Machine, x: usize, y: usize) -> [u32; 3] {
    let mut sum = [0; 3];
    for at in 0..BLOCK * BLOCK {
        let dot = color(machine, x * BLOCK + at % BLOCK, y * BLOCK + at / BLOCK);
        sum = std::array::from_fn(|part| sum[part] + u32::from(dot[part]));
    }
    sum.map(|sum| sum / (BLOCK * BLOCK) as u32)
}

#[test]
fn the_consoles_draw_the_same_fights() {
    // Which foes come is a matter of luck, so these are put there by hand.
    let fights = [
        ("Meadow", vec!["Slime", "Bat", "Boar"]),
        ("Woods", vec!["Bat", "Wolf", "Spider"]),
        ("Wilds", vec!["Wolf", "Spider", "Wisp"]),
        ("Cave", vec!["Wisp", "Golem", "Spider"]),
        ("Bandit", vec!["Bandit"]),
        ("Wyrm", vec!["Wyrm"]),
        ("Peaks", vec!["Harpy", "Wolf", "Bat"]),
        ("Chief", vec!["Chief", "Outlaw"]),
        ("Tundra", vec!["Shade", "Yeti", "Wolf"]),
        ("Moths", vec!["Glint", "Glint"]),
        ("Mine", vec!["Rimer", "Rimer"]),
        ("Harbourmaster", vec!["Harbourmaster"]),
        ("Streets", vec!["Sweeper", "Sweeper"]),
        ("Vail", vec!["Vail"]),
        (
            "Lamplighter",
            vec!["Lamplighter", "Lamplighter", "Lamplighter"],
        ),
    ];
    let scenes = fights.map(|(group, foes)| {
        let foes: String = foes
            .iter()
            .map(|foe| format!("add_foe(Foe::{foe});"))
            .collect();
        (
            group,
            format!("clear_fight(); foes.size = 0; {foes} enter_battle(Group::{group});"),
        )
    });
    same_one_by_one(&scenes);
}

#[test]
fn the_consoles_draw_the_same_areas() {
    // The camera is far enough from the sides for both.
    let places = [
        ("Village", 21, 9),
        ("Castle", 14, 8),
        ("Cave", 31, 8),
        ("Mountains", 22, 9),
        ("Haven", 17, 14),
        ("GateRoad", 22, 14),
        ("TollBridge", 14, 11),
        ("EastRoad", 26, 14),
        ("OldShrine", 16, 14),
        ("Landing", 16, 13),
        ("LandingLow", 13, 14),
        ("FrozenPier", 16, 11),
        ("Lake", 20, 12),
        ("Watchtower", 20, 10),
        ("Brightholm", 19, 28),
        ("GlassRoad", 16, 20),
        ("SlagRoad", 16, 15),
        ("Oster", 19, 18),
        ("Mine", 30, 20),
        ("LowHarbour", 21, 20),
        ("Cabin", 6, 8),
        ("Saloon", 15, 12),
        ("Hearthrow", 22, 24),
        ("Tower", 10, 55),
        ("TowerGallery", 10, 9),
        ("TowerTop", 10, 12),
        // Where no sky shows: each console has its own steps between the colours of that.
        ("LampHouse", 8, 66),
        ("Deck", 11, 10),
    ];
    let scenes = places.map(|(area, x, y)| {
        let crystal = format!("place_crystal({}, {y}, none);", x - 3);
        // Some have no crystal, and only the cave has a gate.
        let things = match area {
            "Village" | "Haven" | "EastRoad" | "Landing" | "LandingLow" | "Watchtower"
            | "Brightholm" | "GlassRoad" | "Deck" | "SlagRoad" | "Oster" | "Mine"
            | "LowHarbour" | "Saloon" => String::new(),
            "Cave" => format!("{crystal} thing(GATE, 0, {}, {y}, none);", x + 3),
            // As wide as the picture of one console, whose camera cannot move.
            "Tower" | "TowerGallery" | "TowerTop" => "leader[At].x = 152;".to_owned(),
            "LampHouse" => format!(
                "{crystal} thing(THINGS, 0, 10, {y}, none);
                person(HEROES, 2, 11, {y}, Dir::Down, none);"
            ),
            _ => crystal,
        };
        // Each console has a dark of its own: `veil.rs` and `spotlight.rs` have a look at those.
        // Nobody comes to the mine without Marn, and its stage has only her.
        // The only area here that has a room for each house is the cabin.
        // People walk about and crystals hover, and not in step: whether one has moved yet when
        // it is stopped is chance, so it goes back to its place.
        let opening = format!(
            "guest_here = Area::{area} == Area::Mine;
            house = LOW_INN;
            enter_area(Area::{area}, {x}, {y}, Dir::Up); lights_on(); {things}
            for (e: Entity, Wander) {{ e.remove(Wander); }}
            for (e: Entity, Flake) {{ e.despawn(); }}
            for (e: Entity, Crest) {{ e.despawn(); }}
            for (e: Entity, Waltz) {{ e.remove(Waltz); }}
            for (e: Entity, Prowler) {{ e.despawn(); }}
            for (e: Entity, at: mut At, hover: Hover) {{ at.y = hover.y; e.remove(Hover); }}
            for (e: Entity, at: mut At, star: Glitter) {{ at.x = star.x; at.y = star.y; e.remove(Glitter); }}
            if dark_here.on {{ dark_here.on = false; draw_area(); }}"
        );
        (area, opening)
    });
    same_one_by_one(&scenes);
}

#[test]
fn the_consoles_draw_the_same_map_of_the_world() {
    // The spark and the ring move with time, and not in step.
    let opening = "for flag in Flag { flags[flag] = true; }
        enter_area(Area::Landing, 16, 13, Dir::Up);
        unroll(); chart.hearth[Town::Emberfall] = Hearth::Out; chart.hearth[Town::LowHarbour] = Hearth::Out;
        banner(AREA_NAMES[Area::Lake]); lights_on(); wait(30000);";
    same("the map", opening);
}

/// Three people on the top of the north face, and the cities that shine below them.
#[test]
fn the_consoles_draw_the_same_top_of_the_mountain() {
    let opening = "party.size = 3; ready(2); chapter = 9; set(Flag::Relit); set(Flag::OonaComes);
        enter_area(Area::Mountains, 41, 21, Dir::Up); stand_on_the_top();";
    same("the summit", opening);
}

/// The menu needs more letters than any other page, also over the city, which has the fewest.
/// Its windows cover the whole picture that both show, and have few colours. The bag opens after
/// as long as it takes to choose it.
#[test]
fn the_consoles_draw_the_same_menu_with_a_full_bag() {
    let opening = "party.size = 3; ready(2); party.gold = 12345;
        enter_area(Area::Village, 21, 17, Dir::Up);
        for item in Item { bag[item] = 2; }
        show_menu(); draw_menu(); wait(TURN); lights_on(); wait(30);
        list_bag(Kind::Useful, true, false); draw_bag_page(0, 11, true); wait(30000);";
    let [mega_drive, snes] = both(opening);
    let colors = rounded(mega_drive.as_ref(), snes.as_ref(), 224).expect("the menu");
    assert!(colors > 10, "there are only {colors} colours");
}

/// The notebook of a late party has more letters than any other page. Nobody shows through it.
#[test]
fn the_consoles_have_room_for_the_words_of_the_notebook() {
    // Those at the fire nod, and not in step.
    let opening = "party.size = 3; ready(2);
        for debt in Debt { owed[debt] = if debt as i16 % 2 == 0 { Owed::Open } else { Owed::Paid }; }
        aim(\"The boat waits at the pier of the Glass Road, and so does everybody else who can walk.\", Area::Haven);
        enter_area(Area::GateRoad, 22, 14, Dir::Up); show_menu(); stand_up(); draw_menu(); lights_on(); menu_notes();";
    let [mega_drive, snes] = both(opening);
    let colors = rounded(mega_drive.as_ref(), snes.as_ref(), 224).expect("the notebook");
    // Paper, ink and the frame, and no wood: only there is it beside the pages.
    assert!(colors >= 8, "there are only {colors} colours");
}

/// The Super Nintendo first loads its sounds, and starts so many frames later.
const LOADS_SOUNDS: usize = 70;

#[test]
fn the_consoles_draw_the_same_title() {
    // By then its name burns. The embers over it rise by a clock, the same on both.
    let [mega_drive, mut snes] = [(Target::MegaDrive, 250), (Target::Snes, 250 + LOADS_SOUNDS)]
        .map(|(target, frames)| {
            let mut machine = coarse(target, main_file());
            for _ in 0..frames {
                machine.step(Default::default()).expect("it runs");
            }
            machine
        });
    alike_in_time("the title", mega_drive.as_ref(), snes.as_mut());
}
