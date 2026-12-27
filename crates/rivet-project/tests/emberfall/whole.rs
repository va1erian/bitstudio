//! Plays the whole game on a console, from the dice to "The end": the cartridge that is
//! shipped, with nothing added, and only by its buttons.

use std::path::{Path, PathBuf};

use rivet_machine::Button;
use rivet_project::Target;

use super::bot::{self, Area, Bot, Place, flag_names};
use super::console::{Console, Shipped};
use super::film::Film;
use super::hands::Hands;
use super::run::Run;
use super::story::{DORA, Port};

const LIMIT: u32 = 3_000_000;

/// Somebody who sits down at a console.
fn player(shipped: &Shipped, folder: Option<PathBuf>) -> Run {
    let size = shipped.build.machine().size();
    let mut film = Film::new(folder, size);
    let watcher = Box::new(move |memory: &_, picture: &_| film.look(memory, picture));
    let console = Console::new(shipped, watcher);
    let hands = Hands::new(console.memory(), shipped.tables.clone());
    let mut bot = Bot::new(Box::new(console), LIMIT);
    bot.hands = Some(hands);
    Run::with(bot)
}

/// A part of the story, and the crystal where its end is kept: below it, or beside it.
struct Part {
    name: &'static str,
    play: fn(&mut Run),
    crystal: Option<Place>,
    moored: Port,
}

const fn part(
    name: &'static str,
    play: fn(&mut Run),
    crystal: Option<Place>,
    moored: Port,
) -> Part {
    Part {
        name,
        play,
        crystal,
        moored,
    }
}

const HILDE: Option<Place> = Some(Place(Area::House(1), 10, 9));

fn parts(oster_first: bool) -> [Part; 9] {
    let brightholm = part(
        "Brightholm",
        Run::brightholm,
        Some(Place(Area::Parlour(17), 10, 9)),
        Port::Brightholm,
    );
    let oster = part(
        "Oster",
        Run::oster,
        Some(Place(Area::House(26), 10, 9)),
        Port::Oster,
    );
    let (first, second) = if oster_first {
        (oster, brightholm)
    } else {
        (brightholm, oster)
    };
    [
        part(
            "trust",
            Run::trust,
            Some(Place(Area::Castle, 4, 26)),
            Port::Frostmark,
        ),
        part("flame", Run::flame, HILDE, Port::Frostmark),
        part(
            "Saltmere",
            Run::saltmere,
            Some(Place(Area::House(8), 10, 9)),
            Port::Frostmark,
        ),
        first,
        second,
        part(
            "Low Harbour",
            Run::low_harbour,
            Some(Place(Area::Cabin(30), 10, 9)),
            Port::LowHarbour,
        ),
        part(
            "Hearthrow",
            Run::hearthrow,
            Some(Place(Area::GateRoad, 21, 13)),
            Port::LowHarbour,
        ),
        part("night", Run::night, HILDE, Port::Emberfall),
        part("gift", Run::gift, None, Port::Emberfall),
    ]
}

/// Saves at a crystal: whoever only says yes does that.
fn keep(run: &mut Run, crystal: Place) -> Vec<u8> {
    run.bot.take_save();
    run.act(crystal, Button::Up);
    // A console takes half a second to hand it over.
    run.bot.wait(60);
    run.bot.take_save().expect("the crystal remembers")
}

/// Turns the machine off and on, and goes on with the journey that was saved after some parts.
fn go_on_from(run: &mut Run, save: &[u8], before: &Part) {
    run.bot.insert_save(save);
    run.moored = before.moored;
    run.go_on();
}

/// What the party has done and has, to compare it with that on another machine.
fn tell(run: &Run, part: &Part) {
    let bot = &run.bot;
    println!("{}: {} frames, {:?}", part.name, bot.frames(), bot.told);
    println!("  fights {}, fell before {:?}", bot.fights, bot.losses);
    let set = flag_names().enumerate().filter(|(i, _)| bot.has(*i));
    let set: Vec<_> = set.map(|(_, name)| name).collect();
    println!("  FLAGS {}", set.join(" "));
}

/// One journey, and all that is not saved is lost after each chapter.
#[test]
fn a_journey_that_is_loaded_after_each_chapter_has_an_end() {
    let mut run = Run::new();
    for part in parts(false) {
        (part.play)(&mut run);
        if let Some(crystal) = part.crystal {
            let save = keep(&mut run, crystal);
            go_on_from(&mut run, &save, &part);
        }
    }
}

/// The first minutes: the dice, somebody at the gate, a shop, and the lesson of the captain.
fn begins(target: Target) {
    let mut run = player(&Shipped::new(target), None);
    run.go_on();
    run.act(DORA, Button::Up);
    assert!(
        run.bot.told.gold < 60,
        "nothing is bought: {:?}",
        run.bot.told
    );
    run.until("MetCaptain", bot::CAPTAIN, Button::Up, None);
    assert!(run.bot.fights > 0, "she teaches how to fight");
}

#[test]
fn the_mega_drive_is_played_with_its_buttons() {
    begins(Target::MegaDrive);
}

#[test]
fn the_super_nintendo_is_played_with_its_buttons() {
    begins(Target::Snes);
}

/// `EMBERFALL_CONSOLE=snes:4:some/folder` plays the whole game on the Super Nintendo, or on the
/// Mega Drive with `md`, from the save after part 4 on, or from the dice with 0. That takes an
/// hour or more. The saves are kept in the folder, with a picture of every fifth second. Nothing
/// is played if nobody asks for it.
#[test]
fn a_console_is_played_to_the_end_by_hand() {
    let Ok(wanted) = std::env::var("EMBERFALL_CONSOLE") else {
        return;
    };
    let parts: Vec<&str> = wanted.split(':').collect();
    let [target, from, folder] = parts[..] else {
        panic!("{wanted} is not a console, a number and a folder");
    };
    play_all(
        target,
        from.parse().expect("a number"),
        &PathBuf::from(folder),
    );
}

fn play_all(target: &str, from: usize, folder: &Path) {
    let oster_first = std::env::var("OSTER_FIRST").is_ok();
    let mut run = match target {
        "pc" => Run::new(),
        "snes" => player(&Shipped::new(Target::Snes), Some(folder.to_owned())),
        _ => player(&Shipped::new(Target::MegaDrive), Some(folder.to_owned())),
    };
    let parts = parts(oster_first);
    let save = |number: usize| folder.join(format!("{number}.sav"));
    if from > 0 {
        let bytes = std::fs::read(save(from)).expect("a save");
        go_on_from(&mut run, &bytes, &parts[from - 1]);
    }
    std::fs::create_dir_all(folder).expect("a folder");
    for (i, part) in parts.iter().enumerate().skip(from) {
        (part.play)(&mut run);
        tell(&run, part);
        if let Some(crystal) = part.crystal {
            let bytes = keep(&mut run, crystal);
            std::fs::write(save(i + 1), bytes).expect("a file");
        }
    }
    println!("the end");
}
