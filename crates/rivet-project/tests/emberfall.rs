//! The example role-playing game can be played from the dice to the end, and
//! runs on every machine.

#[path = "emberfall/bot.rs"]
mod bot;
#[path = "emberfall/corners.rs"]
mod corners;
#[path = "emberfall/pictures.rs"]
mod pictures;
#[path = "emberfall/tops.rs"]
mod tops;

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
    let project = Project::open(ROOT).expect("a manifest");
    let program = project.check(target, &unsaved).expect("it compiles");
    let game = Game::build(&program).expect("it builds");
    game.machine().expect("it loads")
}

/// The game with a strong party of two, another opening and more declarations.
fn opens_with(target: Target, opening: &str, declarations: &str) -> Box<dyn Machine> {
    let opening = format!(
        "{declarations}
        script opening {{
            party.size = 2;
            for i in 0..15 {{ hero.stats[i] = 18; }}
            ready(0);
            ready(1);
            {opening}
        }}
        script first_opening {{"
    );
    game(target, main_file().replace("script opening {", &opening))
}

/// The game with a probe that logs what the bot has to know.
fn probed() -> Box<dyn Machine> {
    game(Target::Pc, main_file() + include_str!("emberfall/probe.rv"))
}

#[test]
fn a_party_can_bring_the_flame_back() {
    let mut bot = Bot::new(probed(), 200_000);
    bot.go_on();
    bot.act_at(bot::ELDER, Button::Up);
    assert!(bot.has(bot::MET_ELDER), "the elder gave no quest");
    bot.act_at(bot::RANGER, Button::Up);
    assert_eq!(bot.state.party, 3, "the ranger stayed at home");
    bot.grind(3);
    assert!(!bot.can_reach(40, 20), "one can walk around the bandit");
    while !bot.has(bot::BANDIT_BEATEN) {
        bot.act_at(bot::BANDIT, Button::Right);
    }
    bot.grind(5);
    bot.visit(bot::MEADOW);
    assert!(bot.can_reach(40, 20), "the bridge is still closed");
    while !bot.has(bot::CHEST_KEY) {
        bot.act_at(bot::KEY, Button::Up);
    }
    while !bot.has(bot::GATE_OPEN) {
        bot.act_at(bot::GATE, Button::Up);
    }
    while !bot.has(bot::WYRM_BEATEN) {
        bot.train();
        bot.act_at(bot::WYRM, Button::Up);
    }
    bot.act_at(bot::BRAZIER, Button::Up);
    assert!(bot.has(bot::FLAME_BACK), "the brazier is still cold");
    println!("finished in {} frames: {:?}", bot.frames, bot.state);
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

/// From the title through the dice to the village, where the party walks.
fn starts(target: Target) {
    let mut machine = game(target, main_file());
    let sound = press_on(machine.as_mut(), 1100);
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
        "enter_area(Area::World, 14, 26, Dir::Down);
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
