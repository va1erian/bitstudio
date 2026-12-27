//! Reads all texts of the game. The story hangs on who says "lent" and who says "given".

use std::collections::BTreeSet;
use std::fs;

use super::ROOT;

/// Who may stand before a colon. Everybody else in a text is a name without a speaker.
const SPEAKERS: &str = include_str!("speakers.txt");
/// Every line with "lent" or "given" in it, after its file: whoever adds one adds it here,
/// and asks whether the speaker knows what they say.
const LENT_AND_GIVEN: &str = include_str!("lent_and_given.txt");

/// What nobody in this story says.
const NEVER_SAID: [&str; 3] = ["destiny", "chosen", "evil"];

/// A window shows this many letters or more, and nobody speaks for more than three.
const LETTERS_IN_THREE_WINDOWS: usize = 330;

struct Text {
    file: String,
    /// The code before it on its line.
    before: String,
    words: String,
}

/// The texts between quotes in the sources, but not those in comments.
fn texts() -> Vec<Text> {
    let sources = fs::read_dir(format!("{ROOT}/src")).expect("the sources");
    let mut paths: Vec<_> = sources.map(|entry| entry.expect("a file").path()).collect();
    paths.sort();
    let mut found = Vec::new();
    for path in paths {
        if path.extension().is_none_or(|end| end != "rv") {
            continue;
        }
        let file = path.file_name().expect("a name").to_string_lossy();
        for line in fs::read_to_string(&path).expect("a source").lines() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            let pieces: Vec<&str> = line.split('"').collect();
            for at in (1..pieces.len()).step_by(2) {
                found.push(Text {
                    file: file.to_string(),
                    before: pieces[at - 1].to_owned(),
                    words: pieces[at].to_owned(),
                });
            }
        }
    }
    assert!(found.len() > 500, "the sources have texts");
    found
}

fn says(words: &str, wanted: &str) -> bool {
    let mut each = words.split(|letter: char| !letter.is_ascii_alphabetic());
    each.any(|word| word.eq_ignore_ascii_case(wanted))
}

#[test]
fn lent_and_given_are_never_used_loosely() {
    let found = texts().into_iter();
    let found = found.filter(|text| says(&text.words, "lent") || says(&text.words, "given"));
    let found: BTreeSet<String> = found
        .map(|text| format!("{}: {}", text.file, text.words))
        .collect();
    let known = LENT_AND_GIVEN.lines().map(str::to_owned).collect();
    assert_eq!(
        found, known,
        "tests/emberfall/lent_and_given.txt has the known ones"
    );
}

#[test]
fn nobody_says_destiny() {
    for text in texts() {
        for word in NEVER_SAID {
            assert!(!says(&text.words, word), "{}: {}", text.file, text.words);
        }
    }
}

#[test]
fn everybody_who_speaks_is_known_and_brief() {
    let known: BTreeSet<&str> = SPEAKERS.lines().collect();
    let mut wrong = Vec::new();
    for text in texts() {
        let speaks = text.before.trim_end().ends_with("talk(");
        let named = text.words.split_once(": ").map(|(name, _)| name);
        let asked = text.before.trim_end().ends_with("ask(") && named.is_some();
        let speaker = if speaks {
            Some(text.words.as_str())
        } else {
            named.filter(|_| asked)
        };
        if speaker.is_some_and(|name| !known.contains(name)) {
            wrong.push(format!("{}: who is {speaker:?}?", text.file));
        }
        if text.words.len() > LETTERS_IN_THREE_WINDOWS {
            wrong.push(format!("{}: too long: {}", text.file, text.words));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
