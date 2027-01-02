//! What to offer at the caret.

mod index;

pub use index::{Entry, Index};

use super::highlight::{DECLARATIONS, SOUND_WORDS};
use rivet_compiler::COMPLETIONS;
use rivet_project::Kind;
use rivet_syntax::{KEYWORDS, Token, TokenKind, lex_line};
use xui_code_editor::CompletionKind;

/// The words to offer and where the word being typed starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The character offset the accepted word replaces from.
    pub start: usize,
    /// The words, in order.
    pub entries: Vec<Entry>,
}

/// The offer for the word ending at the character offset `caret` of `text`, a
/// sound file if `sounds`; none inside a comment or a string.
pub fn offer(index: &Index, text: &str, caret: usize, sounds: bool) -> Option<Offer> {
    let caret_byte = text
        .char_indices()
        .nth(caret)
        .map_or(text.len(), |(i, _)| i);
    let before = &text[..caret_byte];
    let (above, line) = before
        .rsplit_once('\n')
        .map_or(("", before), |(a, l)| (a, l));
    let in_comment = above
        .split('\n')
        .fold(false, |open, line| lex_line(line, open).1);
    let (tokens, _) = lex_line(line, in_comment);
    let mut tokens: Vec<Token<'_>> = tokens;
    if let Some(last) = tokens.last()
        && last.span.end as usize == line.len()
        && matches!(last.kind, TokenKind::Comment | TokenKind::Str)
        && !(last.text.len() > 1 && last.text.ends_with('"'))
    {
        return None;
    }
    let word = match tokens.last() {
        Some(t)
            if t.span.end as usize == line.len()
                && matches!(t.kind, TokenKind::Ident | TokenKind::Keyword) =>
        {
            let word = t.text;
            tokens.pop();
            word
        }
        _ => "",
    };
    let start = caret - word.chars().count();
    let entries = match tokens.last().map(|t| t.text) {
        Some(".") => after_dot(index, &tokens[..tokens.len() - 1], text),
        Some("::") => tokens
            .get(tokens.len().wrapping_sub(2))
            .and_then(|owner| index.members.get(owner.text))
            .cloned()
            .unwrap_or_default(),
        _ if sounds => in_sound_file(index),
        Some("@") => vec![Entry::new("place", "annotation", CompletionKind::Keyword)],
        _ => anywhere(index, text),
    };
    (!entries.is_empty()).then_some(Offer { start, entries })
}

/// The members of whatever the tokens before a dot end in.
fn after_dot(index: &Index, before: &[Token<'_>], text: &str) -> Vec<Entry> {
    let Some(owner) = before.last() else {
        return Vec::new();
    };
    let owner_before = before.len().checked_sub(3).map(|i| before[i].text);
    if owner.text == "pressed" && matches!(owner_before, Some("pad" | "pad2")) {
        return builtins(index.kind, "pad")
            .filter(|e| e.word != "pressed")
            .collect();
    }
    // `entity[Component].field` or `array[index].field`
    if owner.text == "]" {
        let component = before.len().checked_sub(2).map(|i| before[i].text);
        let strct = array_before(before).and_then(|array| index.arrays.get(array));
        return strct
            .map(String::as_str)
            .or(component)
            .and_then(|c| index.members.get(c))
            .cloned()
            .unwrap_or_default();
    }
    let object = match owner.text {
        "back" => "front",
        "pad2" => "pad",
        other => other,
    };
    let known: Vec<Entry> = builtins(index.kind, object).collect();
    if !known.is_empty() {
        return known;
    }
    if index.enums.contains(owner.text) {
        return of_enum();
    }
    if let Some(members) = index.members.get(owner.text) {
        return members.clone();
    }
    if let Some(members) = bound_component(index, text, owner.text) {
        return members;
    }
    methods()
}

/// The name before the bracket that the last of `tokens` closes.
fn array_before<'t>(tokens: &[Token<'t>]) -> Option<&'t str> {
    let mut open = 0;
    for (at, token) in tokens.iter().enumerate().rev() {
        match token.text {
            "]" => open += 1,
            "[" => open -= 1,
            _ => {}
        }
        if open == 0 {
            return Some(tokens.get(at.checked_sub(1)?)?.text);
        }
    }
    None
}

/// The fields of the component a query or a parameter binds `name` to.
fn bound_component(index: &Index, text: &str, name: &str) -> Option<Vec<Entry>> {
    let mut open = false;
    for line in text.split('\n') {
        let (tokens, still) = lex_line(line, open);
        open = still;
        let words: Vec<&str> = tokens.iter().map(|t| t.text).collect();
        for (at, _) in words.iter().enumerate().filter(|(_, w)| **w == name) {
            if words.get(at + 1) != Some(&":") {
                continue;
            }
            let skip = usize::from(words.get(at + 2) == Some(&"mut"));
            if let Some(members) = words.get(at + 2 + skip).and_then(|c| index.members.get(*c)) {
                return Some(members.clone());
            }
        }
    }
    None
}

/// What an enum itself has.
fn of_enum() -> Vec<Entry> {
    [("len", "()"), ("at", "(position, other)")]
        .map(|(word, detail)| Entry::new(word, detail, CompletionKind::Method))
        .to_vec()
}

/// What numbers and entities have.
fn methods() -> Vec<Entry> {
    [
        ("abs", "()"),
        ("min", "(b)"),
        ("max", "(b)"),
        ("clamp", "(low, high)"),
        ("has", "(Component)"),
        ("add", "(Component)"),
        ("remove", "(Component)"),
        ("alive", "() -> bool"),
        ("despawn", "()"),
    ]
    .map(|(word, detail)| Entry::new(word, detail, CompletionKind::Method))
    .to_vec()
}

/// What the language has after `owner.`, or alone, in a kind of project.
fn builtins(kind: Kind, owner: &str) -> impl Iterator<Item = Entry> {
    COMPLETIONS
        .iter()
        .filter(move |c| c.owner == owner && c.kind.is_none_or(|of| of == kind))
        .map(|c| {
            let kind = if c.detail.starts_with('(') {
                CompletionKind::Method
            } else {
                CompletionKind::Property
            };
            Entry::new(c.word, c.detail, kind)
        })
}

/// The names a setting of a sound file can use, and the words of sound files.
fn in_sound_file(index: &Index) -> Vec<Entry> {
    let mut entries = index.globals.clone();
    entries.extend(SOUND_WORDS.map(|k| Entry::new(k, "keyword", CompletionKind::Keyword)));
    entries
}

/// Everything that can stand on its own, the project's names first.
fn anywhere(index: &Index, text: &str) -> Vec<Entry> {
    let mut entries = index.globals.clone();
    entries.extend(locals(text));
    entries.extend(builtins(index.kind, "").map(|mut e| {
        if e.kind == CompletionKind::Method {
            e.kind = CompletionKind::Function;
        }
        e
    }));
    let keywords = KEYWORDS.iter().chain(&DECLARATIONS);
    entries.extend(keywords.map(|k| Entry::new(k, "keyword", CompletionKind::Keyword)));
    let mut seen = std::collections::HashSet::new();
    entries.retain(|e| seen.insert(e.word.clone()));
    entries
}

/// The names `let`, `for` and `name: Entity` introduce in this file.
fn locals(text: &str) -> Vec<Entry> {
    let mut found = Vec::new();
    for line in text.split('\n') {
        let (tokens, _) = lex_line(line, false);
        let entities = tokens.windows(3).filter(|w| w[1].text == ":");
        found.extend(
            entities
                .filter(|w| w[0].kind == TokenKind::Ident && w[2].text == "Entity")
                .map(|w| Entry::new(w[0].text, "local", CompletionKind::Variable)),
        );
        let mut words = tokens.iter().map(|t| (t.kind, t.text));
        while let Some((_, word)) = words.next() {
            if word == "let" || word == "for" {
                let mut next = words.next();
                if next.is_some_and(|(_, w)| w == "mut") {
                    next = words.next();
                }
                if let Some((TokenKind::Ident, name)) = next {
                    found.push(Entry::new(name, "local", CompletionKind::Variable));
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "struct Speed { x: fix = 0.0, y: fix }\n\
        struct Game { score: i32 = 0 }\n\
        let mut game = Game {};\n\
        let mut speeds: [Speed; 4] = [Speed {}; 4];\n\
        enum Mode { Play, Over }\n\
        let STAR = image(\"a.png\", 8, 8);\n\
        fn boost(a: fix) -> fix { a }\n\
        system s { for (v: mut Speed) { } }\n";

    fn words(typed: &str) -> Vec<String> {
        let text = format!("{SOURCE}{typed}");
        let index = Index::build(Kind::Flat, [("a.rv", text.as_str())]);
        let offer = offer(&index, &text, text.chars().count(), false);
        offer.map_or(Vec::new(), |o| {
            o.entries.into_iter().map(|e| e.word).collect()
        })
    }

    #[test]
    fn after_a_dot_only_what_fits_is_offered() {
        assert_eq!(words("front.p")[..2], ["put", "get"]);
        assert_eq!(words("back.")[0], "put");
        assert_eq!(words("game."), ["score"]);
        assert_eq!(words("v.y"), ["x", "y"]);
        assert_eq!(words("e[Speed]."), ["x", "y"]);
        assert_eq!(words("speeds[at[game] + 1]."), ["x", "y"]);
        assert_eq!(words("STAR."), ["width", "height", "frames"]);
        assert_eq!(words("Mode::"), ["Play", "Over"]);
        assert_eq!(words("Mode."), ["len", "at"]);
        assert_eq!(words("pad.pressed.").len(), 8);
        assert_eq!(words("@pl"), ["place"]);
        assert!(words("v.x.").contains(&"clamp".to_owned()));
        assert!(!words("screen.").contains(&"put".to_owned()));
    }

    #[test]
    fn free_words_include_declared_names_and_keywords() {
        let found = words("let speed = 1;\n  bo");
        for word in [
            "boost", "Speed", "STAR", "speed", "random", "while", "system", "piano",
        ] {
            assert!(found.contains(&word.to_owned()), "{word}");
        }
    }

    #[test]
    fn a_query_names_its_entity() {
        let found = words("system t { for (ball: Entity, Speed) {\n  bal");
        assert!(found.contains(&"ball".to_owned()));
    }

    #[test]
    fn the_index_of_a_computed_array_is_offered() {
        let found = words("let T: [u8; 4] = [for step in 0..4 { st");
        assert!(found.contains(&"step".to_owned()));
    }

    #[test]
    fn nothing_in_comments_and_strings() {
        assert!(words("// fro").is_empty());
        assert!(words("/* a\n fro").is_empty());
        assert!(words("front.text(1, 1, \"SC").is_empty());
        assert!(!words("front.text(1, 1, \"SC\"); fro").is_empty());
    }

    #[test]
    fn the_start_counts_characters() {
        let index = Index::default();
        let text = "\"é\" fro";
        assert_eq!(offer(&index, text, 7, false).unwrap().start, 4);
    }
}
