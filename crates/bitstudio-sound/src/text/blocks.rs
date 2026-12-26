//! Settings and blocks in a text.

use std::ops::Range;

use rivet_syntax::ast::{ExprKind, Group, Setting, SoundItem as Declared};
use rivet_syntax::{Span, Token};

use super::{Edit, Item, Notes, Place};

/// Settings that go last because they are long.
const LONG: [&str; 1] = ["notes"];

/// A text and what is in it.
struct Source<'a> {
    text: &'a str,
    items: Vec<Declared>,
    tokens: Vec<Token<'a>>,
}

impl<'a> Source<'a> {
    fn new(text: &'a str) -> Source<'a> {
        Source {
            text,
            items: rivet_syntax::parse_sounds(0, text).0.items,
            tokens: rivet_syntax::lex(0, text).0,
        }
    }

    /// The last token before `at`, a position where one begins or ends.
    fn before(&self, at: u32) -> Option<&Token<'a>> {
        self.tokens.iter().rev().find(|t| t.span.end <= at)
    }

    /// The first token from `at` on.
    fn after(&self, at: u32) -> Option<&Token<'a>> {
        self.tokens.iter().find(|t| t.span.start >= at)
    }

    fn with(&self, range: Range<usize>, new: &str) -> String {
        [&self.text[..range.start], new, &self.text[range.end..]].concat()
    }

    /// Without `range`, nor its line if there is nothing else on it.
    fn without(&self, range: Range<usize>) -> String {
        let line = self.text[..range.start].rfind('\n').map_or(0, |n| n + 1);
        let rest = &self.text[range.end..];
        let blank = |text: &str| text.trim().is_empty();
        let end = rest.find('\n').map_or(rest.len(), |n| n + 1);
        if blank(&self.text[line..range.start]) && blank(&rest[..end]) {
            return self.with(line..range.end + end, "");
        }
        if rest.starts_with(['\r', '\n']) {
            let start = self.text[..range.start].trim_end_matches(' ').len();
            return self.with(start..range.end, "");
        }
        let spaces = rest.len() - rest.trim_start_matches(' ').len();
        self.with(range.start..range.end + spaces, "")
    }

    /// The spaces before what begins at `at`, if nothing else is before it on
    /// its line.
    fn indent(&self, at: usize) -> Option<&'a str> {
        let line = self.text[..at].rfind('\n').map_or(0, |n| n + 1);
        let indent = &self.text[line..at];
        indent.trim().is_empty().then_some(indent)
    }
}

fn range(span: Span) -> Range<usize> {
    span.start as usize..span.end as usize
}

/// The setting that counts: the last one of its name.
fn setting<'a>(group: &'a Group, key: &str) -> Option<&'a Setting> {
    group.settings.iter().rev().find(|s| s.key.text == key)
}

pub(super) fn apply(text: &str, edit: &Edit) -> Option<String> {
    let source = Source::new(text);
    match edit {
        Edit::Set(place, key, value) => set(&source, place.find(&source.items)?, key, value),
        Edit::Unset(place, key) => {
            let group = place.find(&source.items)?;
            Some(match setting(group, key) {
                Some(setting) => unset(&source, setting),
                None => text.to_owned(),
            })
        }
        Edit::Add(place, block) => add(&source, place.find(&source.items)?, block),
        Edit::Remove(place) => {
            // A declaration is not a block.
            place.blocks.last()?;
            let span = place.find(&source.items)?.span;
            let comma = source.after(span.end).filter(|t| t.text == ",");
            let none = span.end as usize..span.end as usize;
            let comma = comma.map_or(none, |t| range(t.span));
            Some(take_out(&source, range(span), comma))
        }
        Edit::Swap(place) => swap(&source, place),
        Edit::LayOut(place, bar, bars) => lay_out(&source, place, *bar, *bars),
        Edit::Declare(after, new) => Some(declare(&source, after.as_ref(), new)),
        Edit::Delete(item) => delete(&source, item),
        Edit::Name(item, name) => {
            let group = source.items.iter().find_map(|d| item.group(d))?;
            Some(source.with(range(group.name.span), name))
        }
    }
}

fn set(source: &Source<'_>, group: &Group, key: &str, value: &str) -> Option<String> {
    if let Some(setting) = setting(group, key) {
        return Some(source.with(range(setting.value.span), value));
    }
    let new = format!("{key}: {value}");
    let long = |s: &&Setting| LONG.contains(&s.key.text.as_str());
    if let Some(next) = group.settings.iter().find(long)
        && !LONG.contains(&key)
    {
        let at = next.key.span.start as usize;
        return Some(source.with(at..at, &format!("{new}, ")));
    }
    if let Some(last) = group.settings.last() {
        let at = last.value.span.end as usize;
        return Some(source.with(at..at, &format!(", {new}")));
    }
    // The first setting of the group goes before its blocks.
    let brace = source.after(group.name.span.end)?.span.end;
    let next = source.after(brace)?;
    let empty = next.text == "}";
    let tail = match (empty, next.span.start == brace) {
        (true, true) => " ",
        (true, false) => "",
        (false, _) => ",",
    };
    let at = brace as usize;
    Some(source.with(at..at, &format!(" {new}{tail}")))
}

fn unset(source: &Source<'_>, setting: &Setting) -> String {
    let (start, end) = (setting.key.span.start, setting.value.span.end);
    if let Some(comma) = source.after(end).filter(|t| t.text == ",") {
        return take_out(source, start as usize..end as usize, range(comma.span));
    }
    // The last one takes the comma before it along, unless a comment is
    // between them.
    let comma = source.before(start).filter(|t| t.text == ",");
    let comma = comma.map(|t| range(t.span));
    match comma.filter(|c| source.text[c.end..start as usize].trim().is_empty()) {
        Some(comma) => source.with(comma.start..end as usize, ""),
        None => source.without(start as usize..end as usize),
    }
}

/// Without `range` and the comma after it, but with a comment between them.
fn take_out(source: &Source<'_>, range: Range<usize>, comma: Range<usize>) -> String {
    let between = &source.text[range.end..comma.start];
    if between.trim().is_empty() {
        return source.without(range.start..comma.end);
    }
    let rest = &source.text[comma.end..];
    [&source.text[..range.start], between.trim_start(), rest].concat()
}

/// Where the comma after `at` ends; `at` if there is none.
fn comma_after(source: &Source<'_>, at: u32) -> usize {
    let comma = source.after(at).filter(|t| t.text == ",");
    comma.map_or(at, |t| t.span.end) as usize
}

fn add(source: &Source<'_>, group: &Group, block: &str) -> Option<String> {
    if let Some(last) = group.groups.last() {
        let at = comma_after(source, last.span.end);
        let space = match source.indent(last.span.start as usize) {
            Some(indent) => format!("\n{indent}"),
            None => " ".to_owned(),
        };
        return Some(source.with(at..at, &format!("{space}{block}")));
    }
    let brace = source.before(group.span.end)?.span.start;
    let at = source.before(brace)?.span.end as usize;
    let tail = if at == brace as usize { " " } else { "" };
    Some(source.with(at..at, &format!(" {block}{tail}")))
}

fn lay_out(source: &Source<'_>, place: &Place, bar: usize, bars: usize) -> Option<String> {
    let value = &setting(place.find(&source.items)?, "notes")?.value;
    let ExprKind::Str(notes) = &value.kind else {
        return None;
    };
    // One step further in than the line where they begin.
    let start = value.span.start as usize;
    let line = source.text[..start].rfind('\n').map_or(0, |n| n + 1);
    let line = &source.text[line..start];
    let own = &line[..line.len() - line.trim_start().len()];
    let new = Notes::new(notes).laid_out(bar, bars, &format!("{own}    "));
    Some(source.with(range(value.span), &format!("\"{new}\"")))
}

fn swap(source: &Source<'_>, place: &Place) -> Option<String> {
    let mut next = place.clone();
    *next.blocks.last_mut()? += 1;
    let first = range(place.find(&source.items)?.span);
    let second = range(next.find(&source.items)?.span);
    let between = &source.text[first.end..second.start];
    let (a, b) = (&source.text[first.clone()], &source.text[second.clone()]);
    Some(source.with(first.start..second.end, &[b, between, a].concat()))
}

fn declare(source: &Source<'_>, after: Option<&Item>, new: &str) -> String {
    let declared = after.and_then(|item| source.items.iter().find_map(|d| item.group(d)));
    let at = declared.map_or(source.text.trim_end().len(), |g| g.span.end as usize);
    if at == 0 {
        return source.with(0..0, &format!("{new}\n"));
    }
    let rest = &source.text[at..];
    let tail = if rest.contains('\n') { "" } else { "\n" };
    // Declarations that stand close together stay so.
    let next = rest.split_once('\n').map_or("", |(_, next)| next);
    let close = !next.is_empty() && !next.starts_with(['\r', '\n']);
    let space = if close { "\n" } else { "\n\n" };
    source.with(at..at, &format!("{space}{new}{tail}"))
}

fn whole(source: &Source<'_>, item: &Item) -> Option<Range<usize>> {
    let group = source.items.iter().find_map(|d| item.group(d))?;
    let word = source.before(group.name.span.start)?;
    Some(word.span.start as usize..group.span.end as usize)
}

fn delete(source: &Source<'_>, item: &Item) -> Option<String> {
    let range = whole(source, item)?;
    let rest = source.without(range.clone());
    // Of the empty lines before and after it, one is enough.
    let line = source.text[..range.start].rfind('\n').map_or(0, |n| n + 1);
    let (before, after) = rest.split_at(line.min(rest.len()));
    if after.is_empty() && before.ends_with("\n\n") {
        return Some(before[..before.len() - 1].to_owned());
    }
    if after.starts_with('\n') && (before.is_empty() || before.ends_with("\n\n")) {
        return Some([before, &after[1..]].concat());
    }
    Some(rest)
}

pub(super) fn declaration(text: &str, item: &Item) -> Option<Range<usize>> {
    whole(&Source::new(text), item)
}
