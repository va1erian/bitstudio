//! Where the word at the caret is declared, or explained if it is a word of the
//! language that has no source.

mod declared;
mod scope;
#[cfg(test)]
mod tests;
mod topics;

pub use declared::Place;

use super::guide::Page;
use super::highlight::{DECLARATIONS, SOUND_WORDS};
use declared::{Declarations, Places};
use rivet_compiler::{INSTRUMENTS, is_sound_file, object_method, prelude_parts};
use rivet_project::Kind;
use rivet_syntax::{Token, TokenKind};

/// Where a jump leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Destination {
    /// A source of the project or, if [`library`] knows its name, of the language.
    Source(Place),
    /// A heading of the guide, by the name that links use.
    Guide {
        /// The page.
        page: &'static Page,
        /// The heading.
        heading: String,
    },
}

/// What the names of the language's own sources begin with, which no file of a
/// project can.
const LIBRARY: &str = "//prelude/";

/// The language's own sources for a kind of project, by the names that [`Place`]s have.
fn library_sources(kind: Kind) -> impl Iterator<Item = (String, &'static str)> {
    let instruments = (kind == Kind::Flat).then_some(("instruments.snd", INSTRUMENTS));
    let parts = prelude_parts(kind).iter().copied().chain(instruments);
    parts.map(|(name, text)| (format!("{LIBRARY}{name}"), text))
}

/// The text of the language's own source `name`, if it is one.
pub fn library(name: &str) -> Option<&'static str> {
    let mut sources = Kind::ALL.into_iter().flat_map(library_sources);
    Some(sources.find(|(source, _)| source == name)?.1)
}

/// Where the word at the character offset `caret` of `text`, the source called
/// `file`, leads. `sources` are the names and texts of the project's, which is of the
/// kind `kind`.
pub fn find(
    kind: Kind,
    sources: &[(String, String)],
    file: &str,
    text: &str,
    caret: usize,
) -> Option<Destination> {
    let sounds = is_sound_file(file);
    if !sounds && !file.ends_with(".rv") {
        return None;
    }
    let at = text.char_indices().nth(caret);
    let at = at.map_or(text.len(), |(byte, _)| byte) as u32;
    let (tokens, _) = rivet_syntax::lex(0, text);
    let index = token_at(&tokens, at)?;
    let search = Search {
        known: &Known::read(kind, sources),
        own: &Declarations::read([(file, text)]),
        file,
        text,
        tokens: &tokens,
        index,
    };
    if sounds {
        search.in_sounds(at)
    } else {
        search.in_code()
    }
}

/// The word or string at the byte `at`: the one after the caret, or else the one
/// before it.
fn token_at(tokens: &[Token<'_>], at: u32) -> Option<usize> {
    let wanted = |token: &Token<'_>| {
        use TokenKind::{Ident, Keyword, Str};
        matches!(token.kind, Ident | Keyword | Str)
    };
    let after = tokens
        .iter()
        .position(|t| wanted(t) && t.span.start <= at && at < t.span.end);
    after.or_else(|| tokens.iter().position(|t| wanted(t) && t.span.end == at))
}

/// The brace that is still open at the end of `tokens`.
fn open_brace(tokens: &[Token<'_>]) -> Option<usize> {
    let mut closed = 0;
    for (index, token) in tokens.iter().enumerate().rev() {
        match token.text {
            ")" | "]" | "}" => closed += 1,
            "(" | "[" | "{" if closed > 0 => closed -= 1,
            "{" => return Some(index),
            "(" | "[" => return None,
            _ => {}
        }
    }
    None
}

/// The `[` that is still open at the end of `tokens`, with nothing else open in it.
fn open_bracket(tokens: &[Token<'_>]) -> Option<usize> {
    let mut closed = 0;
    for (index, token) in tokens.iter().enumerate().rev() {
        match token.text {
            ")" | "]" | "}" => closed += 1,
            "(" | "[" | "{" if closed > 0 => closed -= 1,
            "[" => return Some(index),
            "(" | "{" => return None,
            _ => {}
        }
    }
    None
}

/// Everything that is declared.
struct Known {
    project: Declarations,
    library: Declarations,
}

impl Known {
    fn read(kind: Kind, sources: &[(String, String)]) -> Known {
        let library: Vec<(String, &str)> = library_sources(kind).collect();
        Known {
            project: Declarations::read(sources.iter().map(|(n, t)| (n.as_str(), t.as_str()))),
            library: Declarations::read(library.iter().map(|(n, t)| (n.as_str(), *t))),
        }
    }
}

/// A search for the token at `index`.
struct Search<'a> {
    known: &'a Known,
    /// What the file itself declares. Its versions for other machines have the same names.
    own: &'a Declarations,
    file: &'a str,
    text: &'a str,
    tokens: &'a [Token<'a>],
    index: usize,
}

impl Search<'_> {
    fn word(&self) -> &str {
        self.tokens[self.index].text
    }

    /// The token so many before the one searched for, or nothing.
    fn before(&self, count: usize) -> &str {
        let index = self.index.checked_sub(count);
        index.map_or("", |index| self.tokens[index].text)
    }

    fn after(&self) -> &str {
        self.tokens.get(self.index + 1).map_or("", |t| t.text)
    }

    /// The place that a look into the file's own declarations gives, or else one into the
    /// project's or the language's.
    fn declared<'s>(
        &'s self,
        look: impl Fn(&'s Declarations) -> Option<&'s Place>,
    ) -> Option<Destination> {
        let place = self
            .in_project(&look)
            .or_else(|| look(&self.known.library))?;
        Some(Destination::Source(place.clone()))
    }

    fn in_project<'s, T>(&'s self, look: impl Fn(&'s Declarations) -> Option<T>) -> Option<T> {
        look(self.own).or_else(|| look(&self.known.project))
    }

    fn in_code(&self) -> Option<Destination> {
        if self.tokens[self.index].kind == TokenKind::Str {
            return None;
        }
        match self.before(1) {
            "." => return self.member(),
            "::" => return self.declared(|d| d.member(self.before(2), self.word())),
            "@" if matches!(self.word(), "place" | "saved") => return topics::keyword(self.word()),
            // Nothing else names a system.
            "system" => return Some(self.here()),
            _ => {}
        }
        self.name_in_table()
            .or_else(|| self.name_in_braces())
            .or_else(|| self.local())
            .or_else(|| self.free())
    }

    /// The place of the word itself.
    fn here(&self) -> Destination {
        let places = Places::new(self.file, self.text);
        Destination::Source(places.of(self.tokens[self.index].span))
    }

    /// `x` in `Pos { x: 1.0 }` and in the declaration of `Pos`, or a name in the
    /// declaration of an enum.
    fn name_in_braces(&self) -> Option<Destination> {
        let brace = open_brace(&self.tokens[..self.index])?;
        let before = |count| Some(self.tokens.get(brace.checked_sub(count)?)?.text);
        if self.after() != ":" && before(2) != Some("enum") {
            return None;
        }
        let owner = before(1)?;
        self.declared(|d| d.member(owner, self.word()))
    }

    /// `Bat` in `let HP: [i16; Foe] = [Slime | Bat: 3, _: 0];` and in a field like it.
    fn name_in_table(&self) -> Option<Destination> {
        let bracket = self.table()?;
        let before = |count| Some(self.tokens.get(bracket.checked_sub(count)?)?.text);
        let of = match (before(4), before(2), before(1)?) {
            (Some(";"), Some("]"), "=") => before(3)?,
            (_, Some(field), ":") => {
                let brace = open_brace(&self.tokens[..bracket - 2])?;
                let owner = self.tokens.get(brace.checked_sub(1)?)?.text;
                self.in_project(|d| d.length_of(owner, field))?
            }
            _ => return None,
        };
        self.declared(|d| d.member(of, self.word()))
    }

    /// The `[` of the table in which the word is one of the names before a `:`.
    fn table(&self) -> Option<usize> {
        let is_name = |t: &&Token<'_>| t.kind == TokenKind::Ident || t.text == "|";
        let mut rest = self.tokens[self.index..].iter();
        if rest.find(|t| !is_name(t))?.text != ":" {
            return None;
        }
        let first = self.tokens[..self.index]
            .iter()
            .rposition(|t| !is_name(&t))?;
        if !matches!(self.tokens[first].text, "[" | ",") {
            return None;
        }
        open_bracket(&self.tokens[..=first])
    }

    fn binding(&self, index: usize) -> Option<scope::Binding> {
        let token = self.tokens[index];
        // The text may be one of the game or of its tests, which can have more.
        let (file, _) = rivet_syntax::parse_tests(0, self.text);
        scope::local(&file, token.text, token.span.start)
    }

    fn local(&self) -> Option<Destination> {
        let binding = self.binding(self.index)?;
        let places = Places::new(self.file, self.text);
        Some(Destination::Source(places.of(binding.span)))
    }

    fn free(&self) -> Option<Destination> {
        let word = self.word();
        if self.tokens[self.index].kind == TokenKind::Keyword {
            return topics::keyword(word);
        }
        if word == "_" {
            return topics::keyword("match");
        }
        self.declared(|d| d.place(word)).or_else(|| {
            if DECLARATIONS.contains(&word) {
                topics::keyword(word)
            } else {
                topics::word(word)
            }
        })
    }

    /// What is after a dot.
    fn member(&self) -> Option<Destination> {
        let (word, owner) = (self.word(), self.before(2));
        if owner == "]" {
            // `entity[Component].field`, or an element of an array.
            let component = self.before(3);
            let field = self.declared(|d| d.member(component, word));
            let field = field.or_else(|| self.field_of_element());
            return field.or_else(|| topics::member(None, word));
        }
        if self.before(3) == "." {
            let button = owner == "pressed" && matches!(self.before(4), "pad" | "pad2");
            return if button {
                topics::word("pad")
            } else {
                topics::member(None, word)
            };
        }
        if let Some((function, _)) = object_method(owner, word) {
            return self.declared(|d| d.place(function));
        }
        let owned = |of: Option<&str>| {
            let field = of.and_then(|of| self.declared(|d| d.member(of, word)));
            field.or_else(|| topics::member(of, word))
        };
        match self.index.checked_sub(2).and_then(|i| self.binding(i)) {
            Some(binding) => owned(binding.of.as_deref()),
            // The names of objects cannot be declared.
            None => match self.in_project(|d| d.place(owner)) {
                Some(_) => owned(self.in_project(|d| d.type_of(owner))),
                None => topics::word(owner).or_else(|| topics::member(None, word)),
            },
        }
    }

    /// `x` in `blocks[i].x`, where the elements of the array are structs.
    fn field_of_element(&self) -> Option<Destination> {
        let bracket = open_bracket(&self.tokens[..self.index.checked_sub(2)?])?;
        let array = self.tokens.get(bracket.checked_sub(1)?)?.text;
        let strct = self.in_project(|d| d.elements_of(array))?;
        self.declared(|d| d.member(strct, self.word()))
    }

    fn in_sounds(&self, at: u32) -> Option<Destination> {
        let token = self.tokens[self.index];
        if token.kind == TokenKind::Str {
            let note = note_at(token.text, (at - token.span.start) as usize);
            return self
                .declared(|d| d.instrument(note))
                .or_else(|| topics::setting("notes"));
        }
        match (self.before(2), self.before(1), self.after()) {
            (_, "instrument", "{") | ("instrument", ":", _) => {
                self.declared(|d| d.instrument(token.text))
            }
            (_, "sound" | "music", "{") => self.declared(|d| d.place(token.text)),
            (_, _, ":") => topics::setting(token.text),
            _ if SOUND_WORDS.contains(&token.text) => topics::keyword(token.text),
            _ => self.free(),
        }
    }
}

/// The word around the byte `at` of a string of notes, which ends in quotes.
fn note_at(notes: &str, at: usize) -> &str {
    let apart = |c: char| c.is_whitespace() || c == '"';
    let start = notes[..at].rfind(apart).map_or(0, |i| i + 1);
    let end = notes[at..].find(apart).map_or(notes.len(), |i| at + i);
    notes.get(start..end).unwrap_or_default()
}
