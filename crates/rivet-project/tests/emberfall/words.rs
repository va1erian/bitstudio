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
    /// Who speaks, if `talk` has the name on the same line.
    speaker: Option<String>,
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
            let mut speaker = None;
            for at in (1..pieces.len()).step_by(2) {
                let before = pieces[at - 1].trim_end();
                let is_name = before.ends_with("talk(");
                if is_name || before.ends_with("say(") || before.ends_with("ask(") {
                    speaker = is_name.then(|| pieces[at].to_owned());
                }
                found.push(Text {
                    file: file.to_string(),
                    before: pieces[at - 1].to_owned(),
                    speaker: speaker.clone().filter(|_| !is_name),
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

/// The message box, as `ui.rv` has it: 28 tiles wide, three lines.
const BOX_WIDE: usize = 224;
const BOX_LINES: usize = 3;

/// Breaks words into lines as `write` in `ui.rv` does.
fn broken_into_lines<'a>(words: &'a str, widths: &[u8]) -> Vec<Vec<&'a str>> {
    let width_of = |letter: u8| usize::from(widths[usize::from(letter - 32)]);
    let mut lines = vec![Vec::new()];
    let mut x = 0;
    for word in words.split(' ') {
        let width: usize = word.bytes().map(width_of).sum();
        if x > 0 {
            x += width_of(b' ');
        }
        if x > 0 && x + width > BOX_WIDE {
            lines.push(Vec::new());
            x = 0;
        }
        lines.last_mut().expect("a line").push(word);
        x += width;
    }
    lines
}

/// Nobody wants to turn a page for a word or two.
#[test]
fn no_last_page_has_only_a_word_or_two() {
    let font = fs::read(format!("{ROOT}/gfx/font.png")).expect("the font");
    let font = rivet_assets::Picture::decode_png(&font).expect("a picture");
    let widths = rivet_assets::letter_widths(&font);
    let mut wrong = Vec::new();
    for text in texts() {
        let speaker = text.speaker.as_deref();
        let words = speaker.map_or(text.words.clone(), |name| format!("{name}: {}", text.words));
        let lines = broken_into_lines(&words, &widths);
        let last = lines.last().expect("a line");
        if lines.len() > BOX_LINES && lines.len() % BOX_LINES == 1 && last.len() <= 2 {
            wrong.push(format!("{}: {:?} is left of: {words}", text.file, last[0]));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A line of the notebook has room for so many letters, and the rest is lost.
#[test]
fn every_aim_fits_into_the_notebook() {
    let notebook = fs::read_to_string(format!("{ROOT}/src/notebook.rv")).expect("a source");
    let most = notebook.split_once("let AIM_LETTERS: ").expect("it").1;
    let most = most.split_once("= ").expect("a number").1;
    let most: usize = most.split(';').next().unwrap().trim().parse().unwrap();
    let mut aims = 0;
    for text in texts() {
        if text.before.trim_end().ends_with("aim(") {
            aims += 1;
            assert!(text.words.len() <= most, "{}: {}", text.file, text.words);
        }
    }
    assert!(aims > 20, "only {aims} aims");
}
