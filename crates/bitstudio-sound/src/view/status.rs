//! What the line above a piece or an instrument says.

use rivet_project::Target;

use super::list::{Entry, length, time};
use super::switches::Remark;
use crate::model::{Kind, Piece};
use crate::preview::{News, Progress};

/// What to say about something that is not playing, when `target` would be
/// heard.
pub(super) fn idle(entry: &Entry, target: Target, remark: &Remark) -> String {
    match (&remark.problem, remark.limits.first()) {
        _ if entry.problems().everywhere().is_some() => summary(entry),
        (Some(problem), _) => format!("{} cannot play this: {problem}", target.title()),
        (None, Some(limit)) => format!("{}: {limit}", target.title()),
        (None, None) => summary(entry),
    }
}

/// What it is.
fn summary(entry: &Entry) -> String {
    if let Some(problem) = entry.problems().everywhere() {
        return format!("Cannot be played: {problem}");
    }
    match entry {
        Entry::Piece(piece) => contents(piece),
        Entry::Instrument(instrument) if instrument.builtin => {
            "Locked: make your own copy to change it".to_owned()
        }
        Entry::Instrument(_) => "Drag a number up or down, or click it and type".to_owned(),
    }
}

fn contents(piece: &Piece) -> String {
    let (count, length) = (piece.tracks.len(), length(piece));
    match (piece.kind, count) {
        (Kind::Effect, _) => format!("Effect, {length}"),
        (Kind::Song, 1) => format!("Song, 1 track, {length}"),
        (Kind::Song, _) => format!("Song, {count} tracks, {length}"),
    }
}

/// What to say about something whose preview has come to `frame`.
pub(super) fn status(entry: &Entry, news: &News, target: Target, frame: Option<u32>) -> String {
    let problem = news.problems.iter().find(|(other, _)| *other == target);
    if let Some((_, problem)) = problem {
        return format!("{} cannot play this: {problem}", target.title());
    }
    if news.no_device {
        return "There is no sound device".to_owned();
    }
    match (news.progress, frame, entry) {
        (Progress::Preparing, ..) => "Building…".to_owned(),
        (Progress::Playing(_), Some(frame), Entry::Piece(piece)) if piece.kind == Kind::Song => {
            let at = frame % piece.frames().max(1);
            format!("{} / {}", time(at), length(piece))
        }
        _ => summary(entry),
    }
}
