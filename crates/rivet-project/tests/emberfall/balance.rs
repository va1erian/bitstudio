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
    let main = main_file().replace("fn opening() {", &opening) + include_str!("balance.rv");
    let quiet = include_str!("quiet.rv");
    let unsaved = Unsaved::from([
        ("src/main.rv".to_owned(), main.into_bytes()),
        ("src/looks.rv".to_owned(), quiet.into()),
        ("src/sparks.rv".to_owned(), Vec::new()),
        ("src/panel.rv".to_owned(), Vec::new()),
    ]);
    let mut machine = built(Target::Pc, unsaved);
    let mut told = Vec::new();
    while told.len() < 8 {
        machine.step_unseen([Pad(0); 2]).expect("it runs");
        let lines = machine.take_log();
        told.extend(
            lines
                .iter()
                .map(|line| line.parse::<i32>().expect("a number")),
        );
    }
    let won = [0, 1, 2, 3].map(|style| told[style * 2] * 100 / FIGHTS);
    let rounds = [0, 1, 2, 3].map(|style| told[style * 2 + 1]);
    Outcome { won, rounds }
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
