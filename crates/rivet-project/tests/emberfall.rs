//! The example role-playing game can be played from the dice to the end, and
//! runs on every machine.

#[path = "emberfall/asides.rs"]
mod asides;
#[path = "emberfall/astray.rs"]
mod astray;
#[path = "emberfall/atlas.rs"]
mod atlas;
#[path = "emberfall/balance.rs"]
mod balance;
#[path = "emberfall/bells.rs"]
mod bells;
#[path = "emberfall/bot.rs"]
mod bot;
#[path = "emberfall/brightholm.rs"]
mod brightholm;
#[path = "emberfall/collectors.rs"]
mod collectors;
#[path = "emberfall/console.rs"]
mod console;
#[path = "emberfall/continues.rs"]
mod continues;
#[path = "emberfall/corners.rs"]
mod corners;
#[path = "emberfall/covered.rs"]
mod covered;
#[path = "emberfall/debts.rs"]
mod debts;
#[path = "emberfall/dots.rs"]
mod dots;
#[path = "emberfall/errands.rs"]
mod errands;
#[path = "emberfall/film.rs"]
mod film;
#[path = "emberfall/gossip.rs"]
mod gossip;
#[path = "emberfall/hands.rs"]
mod hands;
#[path = "emberfall/hearthrow.rs"]
mod hearthrow;
#[path = "emberfall/ice.rs"]
mod ice;
#[path = "emberfall/idle.rs"]
mod idle;
#[path = "emberfall/journeys.rs"]
mod journeys;
#[path = "emberfall/last_debts.rs"]
mod last_debts;
#[path = "emberfall/letters.rs"]
mod letters;
#[path = "emberfall/loud.rs"]
mod loud;
#[path = "emberfall/low.rs"]
mod low;
#[path = "emberfall/maps.rs"]
mod maps;
#[path = "emberfall/memory.rs"]
mod memory;
#[path = "emberfall/monkey.rs"]
mod monkey;
#[path = "emberfall/night.rs"]
mod night;
#[path = "emberfall/orders.rs"]
mod orders;
#[path = "emberfall/oster.rs"]
mod oster;
#[path = "emberfall/passing.rs"]
mod passing;
#[path = "emberfall/pictures.rs"]
mod pictures;
#[path = "emberfall/reach.rs"]
mod reach;
#[path = "emberfall/retries.rs"]
mod retries;
#[path = "emberfall/ride.rs"]
mod ride;
#[path = "emberfall/run.rs"]
mod run;
#[path = "emberfall/saves.rs"]
mod saves;
#[path = "emberfall/shut.rs"]
mod shut;
#[path = "emberfall/smooth.rs"]
mod smooth;
#[path = "emberfall/stages.rs"]
mod stages;
#[path = "emberfall/story.rs"]
mod story;
#[path = "emberfall/tops.rs"]
mod tops;
#[path = "emberfall/victory.rs"]
mod victory;
#[path = "emberfall/waterfalls.rs"]
mod waterfalls;
#[path = "emberfall/whole.rs"]
mod whole;
#[path = "emberfall/words.rs"]
mod words;
#[path = "emberfall/world.rs"]
mod world;

use bot::Bot;
use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Game, Project, Target, Unsaved};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/emberfall");

fn main_file() -> String {
    std::fs::read_to_string(format!("{ROOT}/src/main.rv")).expect("the game")
}

/// The game with another `src/main.rv`.
fn game(target: Target, main: String) -> Box<dyn Machine> {
    let unsaved = Unsaved::from([("src/main.rv".to_owned(), main.into_bytes())]);
    built(target, unsaved)
}

/// The game with some files other than those on disk.
fn built(target: Target, unsaved: Unsaved) -> Box<dyn Machine> {
    let project = Project::open(ROOT).expect("a manifest");
    let program = project.check(target, &unsaved).expect("it compiles");
    let game = Game::build(&program).expect("it builds");
    game.machine().expect("it loads")
}

/// The game with a strong party of two, another opening and more declarations.
fn opens_with(target: Target, opening: &str, declarations: &str) -> Box<dyn Machine> {
    let opening = format!(
        "{declarations}
        fn opening() {{
            party.size = 2;
            for i in 0..15 {{ hero.stats[i] = 18; }}
            ready(0);
            ready(1);
            {opening}
        }}
        fn first_opening() {{"
    );
    game(target, main_file().replace("fn opening() {", &opening))
}

/// The game with a probe that logs what the bot has to know.
fn probed(main: String) -> Bot {
    let main = main + include_str!("emberfall/probe.rv");
    Bot::new(game(Target::Pc, main), 120_000)
}

/// A later chapter of the story, for a party of three with experience to spend.
fn chapter(opening: &str) -> Bot {
    chapter_with(opening, "")
}

/// The same with more declarations.
fn chapter_with(opening: &str, declarations: &str) -> Bot {
    let opening = format!(
        "{declarations}
        fn opening() {{
            party.size = 3;
            for i in 0..15 {{ hero.stats[i] = 11; }}
            for i in 0..3 {{ ready(i); hero.xp[i] = 1850; }}
            set(Flag::MetCaptain);
            set(Flag::TrustWon);
            set(Flag::QuestGiven);
            {opening}
            lights_on();
        }}
        fn first_opening() {{"
    );
    probed(main_file().replace("fn opening() {", &opening))
}

/// The bot learns of each flag, also of those that nothing sets yet.
#[test]
fn the_probe_logs_as_many_flags_as_there_are() {
    let last = bot::flag_names().count() - 1;
    let opening = format!(
        "fn opening() {{
            party.size = 2;
            ready(0);
            ready(1);
            for flag in Flag {{ flags[flag] = flag as i16 % 7 == 0 || flag as i16 == {last}; }}
            enter_area(Area::Village, 21, 17, Dir::Up);
            lights_on();
        }}
        fn first_opening() {{"
    );
    let mut bot = probed(main_file().replace("fn opening() {", &opening));
    bot.go_on();
    for flag in 0..=last {
        assert_eq!(bot.has(flag), flag % 7 == 0 || flag == last, "flag {flag}");
    }
}

/// From the dice over the bandits' camp in the mountains to the king.
#[test]
fn a_party_can_win_the_trust_of_the_captain() {
    let mut bot = probed(main_file());
    bot.go_on();
    bot.act_at(bot::ELDER, Button::Up);
    assert!(bot.has(bot::flag("MetElder")), "the elder said nothing");
    bot.act_at(bot::RANGER, Button::Up);
    assert_eq!(bot.state.party, 3, "the ranger stayed at home");
    bot.act_at(bot::CAPTAIN, Button::Up);
    assert!(bot.has(bot::flag("MetCaptain")), "the captain said nothing");
    assert!(!bot.can_reach(21, 6), "the castle is open to all");
    bot.grind(3);
    bot.fight_at(bot::WATCH, bot::flag("WatchBeaten"));
    bot.act_at(bot::HERMIT, Button::Up);
    bot.fight_at(bot::SENTRIES, bot::flag("SentryBeaten"));
    bot.fight_at(bot::CHIEF, bot::flag("ChiefBeaten"));
    bot.act_at(bot::CAPTAIN, Button::Up);
    assert!(
        bot.has(bot::flag("TrustWon")),
        "the letter is worth nothing"
    );
    bot.act_at(bot::KING, Button::Up);
    assert!(bot.has(bot::flag("QuestGiven")), "the king gave no quest");
}

/// Over the bridge, through the cave and back.
#[test]
fn a_party_can_bring_the_flame_back() {
    let mut bot = chapter("enter_area(Area::GateRoad, 23, 12, Dir::Down);");
    bot.visit(bot::BANDIT);
    assert!(!bot.can_reach(24, 12), "one can walk around the bandit");
    while !bot.has(bot::flag("BanditBeaten")) {
        bot.train();
        bot.act_at(bot::BANDIT, Button::Right);
    }
    bot.visit(bot::BANDIT);
    assert!(bot.can_reach(24, 12), "the bridge is still closed");
    while !bot.has(bot::flag("ChestKey")) {
        bot.act_at(bot::KEY, Button::Up);
    }
    while !bot.has(bot::flag("GateOpen")) {
        bot.act_at(bot::GATE, Button::Up);
    }
    bot.fight_at(bot::WYRM, bot::flag("WyrmBeaten"));
    bot.act_at(bot::BRAZIER, Button::Up);
    assert!(bot.has(bot::flag("FlameBack")), "the brazier is still cold");
    assert!(bot.has(bot::flag("NewsHeard")), "nobody brought the news");
}

/// From the news to the town beyond the sea, and back over it.
#[test]
fn a_party_can_sail_away() {
    let mut bot = chapter(
        "set(Flag::FlameBack);
        set(Flag::NewsHeard);
        enter_area(Area::Village, 21, 15, Dir::Up);",
    );
    bot.train();
    bot.act_at(bot::KING, Button::Up);
    assert!(bot.has(bot::flag("HasBoat")), "the king kept his boat");
    bot.sail_away();
    bot.act_at(bot::KEEPER, Button::Up);
    assert!(
        bot.has(bot::flag("MetKeeper")),
        "Saltmere has nothing to tell"
    );
    bot.act_at(bot::JORUN, Button::Left);
    assert!(
        bot.has(bot::flag("HeardOfCities")),
        "the boy is still out there"
    );
    bot.sail_home();
}

/// A lost fight in the Frostmark ends in Saltmere, and the boat waits where it can be boarded.
#[test]
fn a_beaten_party_can_sail_home() {
    let mut bot = chapter(
        "set(Flag::HasBoat);
        set(Flag::MetKeeper);
        here = Area::Lake;
        run(wake_up);",
    );
    bot.sail_home();
}

/// Presses `a` again and again, and returns the sound.
fn press_on(machine: &mut dyn Machine, frames: u32) -> Vec<[f32; 2]> {
    let mut sound = Vec::new();
    for frame in 0..frames {
        let mut pad = Pad(0);
        pad.set(Button::A, frame % 12 < 3);
        machine.step([pad, Pad(0)]).expect("it runs");
        machine.take_audio(&mut sound);
    }
    sound
}

fn is_dark(machine: &dyn Machine) -> bool {
    let mut pixels = machine.picture().chunks(4);
    pixels.all(|p| p[..3].iter().all(|part| *part < 16))
}

/// From the title through the dice, and past the gentleman at the gate, to the village, where the party walks.
fn starts(target: Target) {
    let mut machine = game(target, main_file());
    let sound = press_on(machine.as_mut(), 1500);
    let loud = sound.iter().any(|s| s[0].abs() > 0.02);
    assert!(loud, "{} is silent", target.title());
    assert!(!is_dark(machine.as_ref()), "{} is dark", target.title());
    let mut pad = Pad(0);
    let before = machine.picture().to_vec();
    pad.set(Button::Up, true);
    for _ in 0..60 {
        machine.step([pad, Pad(0)]).expect("it runs");
    }
    // The camera follows, so most of the picture moves.
    let after = machine.picture().chunks(4);
    let moved = after.zip(before.chunks(4)).filter(|(a, b)| a != b).count();
    assert!(moved > 10_000, "{}: {moved} pixels moved", target.title());
}

/// A strong party wins a fight; the picture goes dark when it has.
fn fights(target: Target) {
    let mut machine = opens_with(
        target,
        "enter_area(Area::GateRoad, 24, 25, Dir::Down);
        if battle(Group::Woods) { fade_out(); wait(30000); }",
        "",
    );
    press_on(machine.as_mut(), 250);
    assert!(!is_dark(machine.as_ref()), "{}: no fight", target.title());
    let mut frames = 0;
    while !is_dark(machine.as_ref()) {
        press_on(machine.as_mut(), 12);
        frames += 12;
        assert!(frames < 6000, "{}: the fight goes on", target.title());
    }
    // The area comes back after a victory before the opening turns the light off,
    // and after a loss the party wakes up in a lit house.
    for _ in 0..150 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    assert!(is_dark(machine.as_ref()), "{}: a loss", target.title());
}

/// The bot's runs through the story neither draw nor play, so this hears the PC.
#[test]
fn it_starts_on_the_pc() {
    starts(Target::Pc);
}

#[test]
fn it_starts_on_the_mega_drive() {
    starts(Target::MegaDrive);
}

#[test]
fn it_starts_on_the_super_nintendo() {
    starts(Target::Snes);
}

#[test]
fn a_fight_can_be_won_on_the_mega_drive() {
    fights(Target::MegaDrive);
}

#[test]
fn a_fight_can_be_won_on_the_super_nintendo() {
    fights(Target::Snes);
}
