//! Giving a declaration another name everywhere.

use rivet_syntax::ast::{ExprKind, Group, SoundItem as Declared};
use rivet_syntax::{Span, Token, TokenKind};

use super::Item;

/// What else may have the name of a song or an effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// Only what looks like a use of the sound: not `NAME:`, which is a field, a
    /// setting or a variable's declaration, nor `.NAME`.
    Uses,
    /// Every such word, for a program that has a variable of the same name.
    Words,
}

/// `text` with `item` named `to` where it is declared and used, in code or in a
/// sound file. Comments keep the old name.
pub fn renamed(text: &str, item: &Item, to: &str, reach: Reach) -> String {
    // Code declares no sounds, so all that is found in it are uses.
    let items = rivet_syntax::parse_sounds(0, text).0.items;
    let mut spans = match item {
        Item::Instrument(name) => instrument(text, &items, name),
        Item::Piece(name) => piece(text, &items, name, reach),
    };
    spans.sort_by_key(|span| span.start);
    let mut new = String::new();
    let mut at = 0;
    for span in spans {
        new += &text[at..span.start as usize];
        new += to;
        at = span.end as usize;
    }
    new + &text[at..]
}

/// The blocks that say how notes are played: effects, and the tracks of songs.
fn players(items: &[Declared]) -> impl Iterator<Item = &Group> {
    items.iter().flat_map(|item| match item {
        Declared::Sound(group) => std::slice::from_ref(group),
        Declared::Music(group) => group.groups.as_slice(),
        Declared::Instrument(_) => &[],
    })
}

/// The names in `instrument: NAME` settings.
fn chosen<'a>(items: &'a [Declared], name: &'a str) -> impl Iterator<Item = Span> + 'a {
    let settings = players(items).flat_map(|group| &group.settings);
    settings
        .filter(move |s| {
            s.key.text == "instrument" && matches!(&s.value.kind, ExprKind::Name(n) if n == name)
        })
        .map(|s| s.value.span)
}

fn declared(items: &[Declared], item: &Item) -> Option<Span> {
    Some(items.iter().find_map(|d| item.group(d))?.name.span)
}

/// Where the text names an instrument: its declaration, tracks, and `notes`.
fn instrument(text: &str, items: &[Declared], name: &str) -> Vec<Span> {
    let mut spans: Vec<Span> = chosen(items, name).collect();
    spans.extend(declared(items, &Item::Instrument(name.to_owned())));
    let settings = players(items).flat_map(|group| &group.settings);
    for notes in settings.filter(|s| s.key.text == "notes") {
        let span = notes.value.span;
        let string = &text[span.start as usize..span.end as usize];
        let ends = |c: char| c.is_whitespace() || matches!(c, '"' | '|');
        let mut start = 0;
        for word in string.split(ends) {
            if word == name {
                let from = span.start + start as u32;
                spans.push(Span {
                    start: from,
                    end: from + word.len() as u32,
                    ..span
                });
            }
            // All that ends a word is found again behind it, some of it longer
            // than a byte.
            let rest = &string[start + word.len()..];
            start += word.len() + rest.chars().next().map_or(0, char::len_utf8);
        }
    }
    spans
}

/// Where the text names a song or an effect. Instruments have names of their
/// own.
fn piece(text: &str, items: &[Declared], name: &str, reach: Reach) -> Vec<Span> {
    let mut others: Vec<Span> = chosen(items, name).collect();
    others.extend(declared(items, &Item::Instrument(name.to_owned())));
    let tokens: Vec<Token<'_>> = rivet_syntax::lex(0, text).0;
    let is = |at: Option<usize>, text: &str| {
        at.and_then(|at| tokens.get(at))
            .is_some_and(|token| token.text == text)
    };
    let uses = |(at, token): (usize, &Token<'_>)| {
        let wanted = token.kind == TokenKind::Ident
            && token.text == name
            && !others.contains(&token.span)
            && (reach == Reach::Words || !is(at.checked_sub(1), ".") && !is(Some(at + 1), ":"));
        wanted.then_some(token.span)
    };
    tokens.iter().enumerate().filter_map(uses).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_instrument_is_renamed_in_notes_and_tracks() {
        let text = "// kick\ninstrument kick { note: \"C2\", fm { noise: true } }
            sound kick { notes: \"kick\\u{a0}. | kick kicks\" }
            music M { track { instrument: kick, notes: \"kick\n kick|-\" } }"
            .replace("\\u{a0}", "\u{a0}");
        let new = renamed(&text, &Item::Instrument("kick".into()), "THUD", Reach::Uses);
        assert_eq!(new.matches("THUD").count(), 6, "{new}");
        let code = "on start { let a = \"kick\"; } // kick";
        let item = Item::Instrument("kick".into());
        assert_eq!(renamed(code, &item, "THUD", Reach::Uses), code);
        assert!(new.contains("instrument THUD {") && new.contains("instrument: THUD,"));
        assert!(new.contains("\"THUD\u{a0}. | THUD kicks\""), "{new}");
        assert!(new.contains("\"THUD\n THUD|-\""));
        assert_eq!(
            renamed(&new, &Item::Instrument("THUD".into()), "kick", Reach::Uses),
            text
        );
    }

    #[test]
    fn a_sound_is_renamed_where_it_is_used() {
        let sounds = "sound HIT { instrument: HIT, notes: \"HIT\" } // HIT";
        let text = "struct A { HIT: i16 } // HIT
            on start { play(HIT); let s = HIT; a.HIT = 1; }";
        let item = Item::Piece("HIT".into());
        let new = renamed(sounds, &item, "BLOW", Reach::Uses);
        assert_eq!(new, "sound BLOW { instrument: HIT, notes: \"HIT\" } // HIT");
        let new = renamed(text, &item, "BLOW", Reach::Uses);
        assert!(new.contains("A { HIT: i16 } // HIT"));
        assert!(
            new.contains("play(BLOW); let s = BLOW; a.HIT = 1;"),
            "{new}"
        );
        let all = renamed(text, &item, "BLOW", Reach::Words);
        assert!(all.contains("A { BLOW: i16 }") && all.contains("a.BLOW"));
    }
}
