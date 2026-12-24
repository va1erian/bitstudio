//! The notes of a piece in time. They are changed with the mouse here and with
//! the keyboard in [`keys`](super::roll_keys).

use std::sync::Arc;

use xui_core::Dip;
use xui_core::backend::Event;
use xui_core::geometry::Rect;
use xui_core::message::{Key, Modifiers, MouseButton};
use xui_core::widget::Orientation;
use xui_core::widget::scrollbar::{TrackHit, hit, offset_from_drag, paged_offset};

use super::grid::Grid;
use super::paint::{self, Marks};
use super::pencil::{Hold, Pencil};
use super::piano;
use super::sheet::{Sheet, struck};
use super::surface::{Area, Face, Frame, Reply, cancels, inside};
use super::{Look, SoundMsg};
use crate::model::{Instrument, Kind, Lane, Mark, Piece, Roll, limits, word};

/// How far a notch of the wheel scrolls.
const NOTCH: Dip = Dip(48.0);
/// The part at the end of a note that makes it longer.
const END: Dip = Dip(5.0);

/// A scroll bar's thumb that is held.
#[derive(Clone, Copy)]
struct Thumb {
    orientation: Orientation,
    /// The pointer and the offset when it was grabbed.
    pointer: i32,
    offset: i32,
}

/// What the pointer holds.
enum Drag {
    Thumb(Thumb),
    /// The end of what is selected.
    Selection,
    Note(Pencil),
}

pub(super) struct RollFace {
    pub(super) grid: Grid,
    piece: Option<Arc<Piece>>,
    roll: Roll,
    /// The marks that a machine does not play as they are written.
    limited: Vec<usize>,
    band: Vec<Arc<Instrument>>,
    /// The round that `roll` shows.
    round: u32,
    /// The frame of the roll that is playing.
    position: Option<u32>,
    drag: Option<Drag>,
    /// The track that is edited.
    pub(super) track: usize,
    pub(super) sheet: Sheet,
    /// Whether to look for the notes of the track once the size is known.
    pub(super) lost: bool,
    /// Whether keys write notes.
    pub(super) entry: bool,
    /// The octave of the computer's keys.
    pub(super) octave: u8,
    /// The computer's key that holds a note. Its octave may change meanwhile.
    pub(super) held: Option<Key>,
}

impl Default for RollFace {
    fn default() -> RollFace {
        RollFace {
            grid: Grid::default(),
            piece: None,
            roll: Roll::default(),
            limited: Vec::new(),
            band: Vec::new(),
            round: 0,
            position: None,
            drag: None,
            track: 0,
            sheet: Sheet::default(),
            lost: false,
            entry: false,
            octave: piano::OCTAVE,
            held: None,
        }
    }
}

impl RollFace {
    /// Shows `piece`, of which number `track` is edited. The same piece with
    /// other text stays where it is.
    pub fn show(&mut self, piece: Option<Arc<Piece>>, track: usize, band: &[Arc<Instrument>]) {
        let name = |piece: &Option<Arc<Piece>>| piece.as_ref().map(|piece| piece.name.clone());
        let same = name(&self.piece) == name(&piece);
        if !same {
            (self.position, self.round, self.drag) = (None, 0, None);
            self.grid.scroll_to(0, 0);
        }
        self.lost |= !same || self.track != track;
        self.track = track;
        if let Some(piece) = &piece
            && let Some(edited) = piece.tracks.get(track)
        {
            let place = piece.track_place(track);
            self.sheet.show(place, &edited.notes, edited.speed);
        }
        let named = band.iter().filter(|i| i.note.is_some());
        self.sheet.drums = named.map(|i| i.name.clone()).collect();
        self.band = band.to_vec();
        self.piece = piece;
        self.lay_out(self.round);
    }

    fn lay_out(&mut self, round: u32) {
        self.round = round;
        let (piece, drums) = (self.piece.as_deref(), &self.sheet.drums);
        self.roll = piece.map_or_else(Roll::default, |piece| Roll::new(piece, round, drums));
        self.limited = self.piece.as_deref().map_or_else(Vec::new, |piece| {
            let met = limits(&self.roll, piece, &self.band);
            met.into_iter().map(|(mark, _)| mark).collect()
        });
        self.grid.fit(&self.roll);
    }

    /// Shows that `frame` of the piece is playing, or that none is.
    pub fn play(&mut self, frame: Option<u32>) {
        // A piece without steps has a mistake and is never played.
        let Some(frame) = frame.filter(|_| self.roll.frames > 0) else {
            self.position = None;
            if self.round != 0 {
                self.lay_out(0);
            }
            return;
        };
        let (round, position) = (frame / self.roll.frames, frame % self.roll.frames);
        // Notes do not go away from under the pointer.
        let held = self.drag.is_some();
        if round != self.round && !held {
            self.lay_out(round);
        }
        if !held {
            self.grid.follow(self.position, position);
        }
        self.position = Some(position);
    }

    fn song(&self) -> bool {
        let piece = self.piece.as_ref();
        piece.is_some_and(|piece| piece.kind == Kind::Song)
    }

    /// The step of the edited track at `x`. After the end of the longest track,
    /// that one can go on.
    fn step_at(&self, x: i32) -> usize {
        let (frame, count) = (self.grid.frame(x), self.sheet.count());
        let step = (self.round * self.roll.frames + frame) / self.sheet.speed;
        let step = step as usize;
        if frame >= self.roll.frames && count as u32 * self.sheet.speed == self.roll.frames {
            return count + ((frame - self.roll.frames) / self.sheet.speed) as usize;
        }
        match self.song() {
            true => step % count.max(1),
            false => step,
        }
    }

    /// The frame of the roll at which a step begins.
    fn frame_of(&self, step: usize) -> u32 {
        let (frame, track) = (
            step as u32 * self.sheet.speed,
            self.sheet.count() as u32 * self.sheet.speed,
        );
        let gone = self.round * self.roll.frames;
        match gone.saturating_sub(frame) {
            0 => frame - gone,
            _ if track == 0 => 0,
            behind => behind.next_multiple_of(track) - behind,
        }
    }

    pub(super) fn reveal_cursor(&mut self) {
        let frame = self.frame_of(self.sheet.cursor);
        self.grid.reveal(frame);
    }

    /// The word that strikes what is in a row.
    fn word_of(&self, lane: Lane) -> String {
        match lane {
            Lane::Pitch(pitch) => word(pitch),
            Lane::Drum(drum) => self.roll.drums.get(drum).cloned().unwrap_or_default(),
        }
    }

    /// The note at a place, those of the edited track first.
    fn mark_at(&self, lane: Lane, x: i32) -> Option<&Mark> {
        let there = |mark: &&Mark| {
            let (left, right) = (self.grid.x(mark.frames.start), self.grid.x(mark.frames.end));
            mark.lane == lane && (left..right).contains(&x)
        };
        let mut found = self.roll.marks.iter().filter(there);
        let own = found.clone().find(|mark| mark.track == self.track);
        own.or_else(|| found.next())
    }

    fn press(&mut self, x: i32, y: i32, modifiers: Modifiers) -> Reply {
        if let Some(reply) = self.press_bar(x, y) {
            return reply;
        }
        let step = self.step_at(x);
        if inside(self.grid.ruler(), x, y) || modifiers.shift {
            self.sheet.go(step, modifiers.shift);
            self.drag = Some(Drag::Selection);
            return Reply::redraw();
        }
        if !inside(self.grid.body(), x, y) {
            return Reply::none();
        }
        let lane = self.grid.lane(self.grid.row_at(y));
        let pencil = match self.mark_at(lane, x) {
            Some(mark) if mark.track != self.track => {
                return Reply::say(SoundMsg::Look(Look::Track(mark.track)));
            }
            Some(mark) => {
                let near = self.grid.x(mark.frames.end) - x <= self.grid.px(END);
                let hold = if near { Hold::Stretch } else { Hold::Move };
                Pencil::take(&self.sheet, mark.step, step, hold)
            }
            None => Some(Pencil::draw(&self.sheet, step, &self.word_of(lane))),
        };
        let Some(pencil) = pencil else {
            return Reply::none();
        };
        self.sheet.go(pencil.place().0, false);
        let say = match pencil.unchanged() {
            true => pencil.heard().map(SoundMsg::Strike),
            false => Some(pencil.say(&self.sheet, false, pencil.heard())),
        };
        self.drag = Some(Drag::Note(pencil));
        Reply { redraw: true, say }
    }

    /// Takes a note out.
    fn erase(&mut self, x: i32, y: i32) -> Reply {
        let lane = self.grid.lane(self.grid.row_at(y));
        let mark = self.mark_at(lane, x).filter(|m| m.track == self.track);
        let Some(step) = mark.map(|mark| mark.step) else {
            return Reply::none();
        };
        if !inside(self.grid.body(), x, y) || self.drag.is_some() {
            return Reply::none();
        }
        let mut notes = self.sheet.notes.clone();
        notes.clear(step..step + 1);
        self.sheet.go(step, false);
        Reply::say(SoundMsg::edit(self.sheet.write(&notes), true))
    }

    fn follow(&mut self, x: i32, y: i32) -> Reply {
        let step = self.step_at(x);
        let row = self.word_of(self.grid.lane(self.grid.row_at(y)));
        match &mut self.drag {
            None => Reply::none(),
            Some(Drag::Thumb(thumb)) => {
                let thumb = *thumb;
                self.pull(thumb, x, y);
                Reply::redraw()
            }
            Some(Drag::Selection) => {
                self.sheet.go(step, true);
                Reply::redraw()
            }
            Some(Drag::Note(pencil)) => {
                let before = pencil.word().to_owned();
                // In its own row, it keeps the way it is written.
                let same = struck(&before) == struck(&row);
                let word = if same { &before } else { &row };
                if !pencil.follow(step, word, self.sheet.count()) {
                    return Reply::none();
                }
                let note = pencil.heard().filter(|_| pencil.word() != before);
                Reply::say(pencil.say(&self.sheet, false, note))
            }
        }
    }

    fn release(&mut self) -> Reply {
        let Some(Drag::Note(pencil)) = self.drag.take() else {
            return Reply::none();
        };
        let (step, length) = pencil.place();
        self.sheet.remember(pencil.word(), length);
        self.sheet.go(step, false);
        if pencil.unchanged() {
            // What was tried on the way is given up.
            return Reply::say(SoundMsg::Revert);
        }
        Reply::say(pencil.say(&self.sheet, true, None))
    }

    /// Gives up what the pointer holds.
    pub(super) fn cancel(&mut self) -> Reply {
        match self.drag.take() {
            Some(Drag::Note(_)) => Reply::say(SoundMsg::Revert),
            Some(_) => Reply::redraw(),
            None => Reply::none(),
        }
    }

    fn press_bar(&mut self, x: i32, y: i32) -> Option<Reply> {
        let mut bars = [Orientation::Horizontal, Orientation::Vertical].into_iter();
        let orientation = bars.find(|bar| inside(self.grid.bar(*bar), x, y))?;
        let pointer = along(orientation, x, y);
        let scroll = self.grid.scroll(orientation);
        let track = self.grid.bar(orientation);
        match hit(track, scroll, orientation, pointer, self.grid.dpi()) {
            Some(TrackHit::Thumb) => {
                self.drag = Some(Drag::Thumb(Thumb {
                    orientation,
                    pointer,
                    offset: scroll.offset,
                }));
            }
            Some(side) => {
                let direction = if side == TrackHit::Before { -1 } else { 1 };
                let offset = paged_offset(scroll, direction, scroll.viewport);
                self.scroll(orientation, offset);
            }
            None => {}
        }
        Some(Reply::redraw())
    }

    fn pull(&mut self, thumb: Thumb, x: i32, y: i32) {
        let offset = offset_from_drag(
            self.grid.bar(thumb.orientation),
            self.grid.scroll(thumb.orientation),
            thumb.orientation,
            thumb.offset,
            thumb.pointer,
            along(thumb.orientation, x, y),
            self.grid.dpi(),
        );
        self.scroll(thumb.orientation, offset);
    }

    fn scroll(&mut self, orientation: Orientation, offset: i32) {
        let other = |orientation| self.grid.scroll(orientation).offset;
        match orientation {
            Orientation::Horizontal => {
                self.grid.scroll_to(offset, other(Orientation::Vertical));
            }
            Orientation::Vertical => {
                self.grid.scroll_to(other(Orientation::Horizontal), offset);
            }
        }
    }

    fn wheel(&mut self, away: bool, horizontal: bool, x: i32, modifiers: Modifiers) {
        if modifiers.ctrl {
            self.grid.zoom(away, x);
            return;
        }
        let step = self.grid.px(NOTCH) * if away { -1 } else { 1 };
        if horizontal {
            self.grid.scroll_by(-step, 0);
        } else if modifiers.shift {
            self.grid.scroll_by(step, 0);
        } else {
            self.grid.scroll_by(0, step);
        }
    }

    fn marks(&self) -> Marks {
        let speed = self.sheet.speed;
        let frames = |step, count: usize| {
            let start = self.frame_of(step);
            start..start + count as u32 * speed
        };
        let selection = self.sheet.selection();
        Marks {
            track: self.track,
            step: speed,
            cursor: frames(self.sheet.cursor, self.sheet.length),
            selection: selection.map(|range| frames(range.start, range.len())),
            position: self.position,
        }
    }
}

fn along(orientation: Orientation, x: i32, y: i32) -> i32 {
    match orientation {
        Orientation::Horizontal => x,
        Orientation::Vertical => y,
    }
}

impl Face for RollFace {
    fn paint(&mut self, frame: &mut Frame<'_>) {
        let theme = frame.theme;
        self.grid
            .resize((frame.area.width, frame.area.height), frame.area.dpi);
        if self.piece.is_none() {
            frame.fill(frame.all(), theme.background);
            return;
        }
        if std::mem::take(&mut self.lost) {
            let own = self.roll.marks.iter().filter(|m| m.track == self.track);
            let mut rows: Vec<i32> = own.map(|mark| self.grid.row(mark.lane)).collect();
            if rows.is_empty() {
                // Middle C is where most begin.
                rows.push(self.grid.row(Lane::Pitch(60)));
            }
            self.grid.show_rows(&rows);
        }
        let marks = self.marks();
        let (canvas, (x, y)) = frame.canvas();
        let grid = self.grid.drawn_at(x, y);
        paint::paint(canvas, theme, &grid, (&self.roll, &self.limited), &marks);
        if frame.focused {
            let all: Rect = frame.all();
            frame.outline(all, theme.border_focused);
        }
    }

    fn handle(&mut self, event: &Event, _: Area) -> Reply {
        match *event {
            Event::MouseWheel {
                delta,
                horizontal,
                x,
                modifiers,
                ..
            } => {
                self.wheel(delta > 0, horizontal, x, modifiers);
                Reply::redraw()
            }
            Event::MouseDown {
                x,
                y,
                button: MouseButton::Left,
                modifiers,
            } => self.press(x, y, modifiers),
            Event::MouseDown {
                x,
                y,
                button: MouseButton::Right,
                ..
            } => self.erase(x, y),
            Event::MouseMove { x, y, .. } => self.follow(x, y),
            Event::MouseUp {
                button: MouseButton::Left,
                ..
            } => self.release(),
            Event::KeyDown {
                key,
                modifiers,
                repeat,
                system: false,
            } => self.key_down(key, modifiers, repeat),
            Event::KeyUp { key, .. } => self.key_up(key),
            Event::Char(c) => self.character(c),
            // The release of a key that is down goes elsewhere now.
            Event::KillFocus if self.held.take().is_some() => {
                self.drag = None;
                Reply::say(SoundMsg::LetGo)
            }
            _ if cancels(event) => self.cancel(),
            _ => Reply::none(),
        }
    }
}

#[cfg(test)]
#[path = "roll_tests.rs"]
mod tests;
