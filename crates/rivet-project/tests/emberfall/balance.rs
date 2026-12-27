//! Plays whole fights by the rules of the game, without its pictures and pauses.

use rivet_machine::Pad;
use rivet_project::{Target, Unsaved};

use super::{built, main_file};

const FIGHTS: i32 = 200;

/// A boss, and a party as it is before that one: chapter, level, weapon and armor.
const BOSSES: [(&str, i32, i32, &str, &str); 8] = [
    ("Chief", 1, 3, "Sword", "Cloak"),
    ("Wyrm", 2, 5, "Axe", "Mail"),
    ("Lamplighter", 4, 7, "Spear", "MirrorMail"),
    ("Engine", 4, 7, "Spear", "MirrorMail"),
    ("Lamplighter", 5, 8, "Pike", "Plate"),
    ("Engine", 5, 8, "Pike", "Plate"),
    ("Harbourmaster", 6, 9, "Sabre", "PilotCoat"),
    ("Vail", 7, 10, "OldIce", "WhiteCoat"),
];

/// How many of a hundred fights each style of play wins, and in how many tenths of a round.
struct Outcome {
    won: [i32; 4],
    rounds: [i32; 4],
}

fn plays(boss: &(&str, i32, i32, &str, &str)) -> Outcome {
    let (group, chapter, level, weapon, armor) = boss;
    let opening = format!(
        "fn opening() {{
            chapter = {chapter};
            raise_party({level}, Item::{weapon}, Item::{armor});
            tell_wins(Group::{group}, {FIGHTS});
            wait(30000);
        }}
        fn first_opening() {{"
    );
    let told = numbers(&opening, 8);
    let won = [0, 1, 2, 3].map(|style| told[style * 2] * 100 / FIGHTS);
    let rounds = [0, 1, 2, 3].map(|style| told[style * 2 + 1]);
    Outcome { won, rounds }
}

/// The first numbers that the game logs without its pictures.
fn numbers(opening: &str, wanted: usize) -> Vec<i32> {
    let main = main_file().replace("fn opening() {", opening)
        + include_str!("balance.rv")
        + include_str!("siege.rv");
    let quiet = include_str!("quiet.rv");
    let unsaved = Unsaved::from([
        ("src/main.rv".to_owned(), main.into_bytes()),
        ("src/looks.rv".to_owned(), quiet.into()),
        ("src/lastlooks.rv".to_owned(), Vec::new()),
        ("src/sparks.rv".to_owned(), Vec::new()),
        ("src/panel.rv".to_owned(), Vec::new()),
    ]);
    let mut machine = built(Target::Pc, unsaved);
    let mut told = Vec::new();
    while told.len() < wanted {
        machine.step_unseen([Pad(0); 2]).expect("it runs");
        let lines = machine.take_log();
        told.extend(
            lines
                .iter()
                .map(|line| line.parse::<i32>().expect("a number")),
        );
    }
    told
}

/// Borrowing to stop an announced blow is the best play there is, and wins at the level that
/// the story leads to. Borrowing without a plan is worse, and dangerous towards the end.
#[test]
fn a_party_that_borrows_to_break_wins() {
    let mut wrong = Vec::new();
    for boss in &BOSSES {
        let Outcome { won, rounds } = plays(boss);
        let line = format!("{} of chapter {}: {won:?} in {rounds:?}", boss.0, boss.1);
        println!("{line}");
        let [_, _, breaks, always] = won;
        if breaks < 90 || boss.1 >= 6 && always + 10 > breaks {
            wrong.push(line);
        }
    }
    assert!(
        wrong.is_empty(),
        "never, breaks, borrows, always: {wrong:#?}"
    );
}

/// Nobody has to be good at it to close Eira's book, and it does not take long either.
#[test]
fn the_book_is_closed_by_everybody() {
    for (level, weapon, armor) in [(11, "OldIce", "WhiteCoat"), (9, "Sabre", "PilotCoat")] {
        let Outcome { won, rounds } = plays(&("Book", 9, level, weapon, armor));
        println!("level {level}: {won:?} in {rounds:?}");
        assert!(won.into_iter().all(|won| won >= 99), "{level}: {won:?}");
        assert!(rounds.into_iter().all(|tenths| tenths < 100), "{rounds:?}");
    }
}

/// How often of a hundred nights the gate is held, the street behind it, and the square.
fn nights(level: i32, careful: bool, before: &str) -> Vec<i32> {
    let opening = format!(
        "fn opening() {{
            chapter = 8;
            raise_party({level}, Item::OldIce, Item::WhiteCoat);
            set(Flag::FiresOut);
            {before}
            tell_nights(100, {careful});
            wait(30000);
        }}
        fn first_opening() {{"
    );
    let told = numbers(&opening, 4);
    println!("level {level}, careful {careful}, {before}: {told:?}");
    told
}

/// At the level of the story the gate is held by whoever uses the minutes between the waves, or
/// has paid their debts. Without either it falls, and even a weak party never needs forever.
#[test]
fn the_siege_is_won_by_those_who_stand_together() {
    let paid = "owe(Debt::Apple); settle(Debt::Apple); owe(Debt::Fish); settle(Debt::Fish);
        owe(Debt::Painter); settle(Debt::Painter);";
    assert!(nights(10, true, "")[0] >= 90);
    assert!(nights(10, false, paid)[0] >= 90);
    assert!(nights(10, false, "")[0] <= 20);
    // Two levels lower one needs both.
    let friends = nights(8, true, paid)[0];
    assert!(friends >= 90 && friends > nights(8, true, "")[0] + 20);
    let weak = nights(6, false, "");
    assert!(weak[2] >= 90 && weak[3] < 30, "{weak:?}");
}

/// What the captain says of embers comes true for two who have only just met: of a hundred
/// times each, how often a guard catches one, her large blow is stopped, and a debt is collected.
#[test]
fn what_the_lesson_says_comes_true() {
    let opening = "fn opening() {
            raise_party(1, Item::Nothing, Item::Nothing);
            party.size = 2;
            note_strength();
            for step in 1..4 {
                let mut worked = 0;
                for i in 0..100 {
                    begin_fight(Group::Lesson);
                    prepare(LESSON[step]);
                    if step == 2 { foes.threat[0] = WOODEN_BLOW; }
                    for who in 0..2 { orders.what[who] = if step == 1 { Order::Guard } else { Order::Fight }; }
                    if step != 1 { stoke(0); }
                    play_round();
                    if step == 1 && embers.caught || step == 2 && foes.mood[0] == 0 || step == 3 && embers.pool == 0 { worked += 1; }
                }
                log(worked as i32);
            }
            log(standing() as i32);
            wait(30000);
        }
        fn first_opening() {";
    let told = numbers(opening, 4);
    println!("caught, stopped, collected, standing: {told:?}");
    assert!(told[..3].iter().all(|&times| times >= 75), "{told:?}");
    assert_eq!(told[3], 2, "nobody falls");
}
