//! The songs, effects and instruments of a file: a list of them, what is chosen
//! in it, and the buttons to hear it. The host owns the
//! [`Preview`](crate::Preview), as a window has one pair of speakers but may
//! show many files.

mod actions;
mod algorithm;
mod buttons;
mod cell;
mod cells;
mod compose;
mod envelope;
mod fields;
mod grid;
mod instrument;
mod island;
mod list;
mod meters;
mod msg;
mod paint;
mod pencil;
mod piano;
mod piece;
mod roll;
mod roll_keys;
mod sheet;
mod status;
mod surface;
mod switches;
mod tracks;

pub(crate) use surface::{Frame, paint_with};

use std::cell::RefCell;
use std::sync::Arc;

use rivet_compiler::MAX_TRACKS;
use rivet_project::{Kind as Project, Target};
use xui_core::app::Ui;
use xui_core::arrange::{
    Align, Handle, Layout, LayoutExt, button, column, label, list, row, split, stack, toolbar,
};
use xui_core::icon::Lucide;
use xui_core::widget::{Button, Fill, HasText, Label, ListView, Placeable};

use crate::model::{Book, Instrument, Kind, LOWEST_KEY, Voice};
use crate::preview::{News, Progress};
use crate::text::{Edit, Item, Notes, Place};
pub use actions::Outcome;
use instrument::InstrumentView;
use island::{Island, island};
pub use list::Entry;
use list::{Rows, entries};
use meters::Meters;
pub use msg::{Action, Look, NoteAction, Question, SoundMsg, Struck, TrackAction};
use piano::Piano;
use piece::PieceView;
use surface::{Surface, surface};
use switches::{Remarks, Switches};

/// The frames between running a frame and hearing it: 50 ms in the queue of the
/// speakers, and about 20 ms in the device itself. The line in the roll waits as
/// long.
const BEHIND: u32 = 4;

/// The buttons above the list.
const TOOLS: [(Lucide, &str, SoundMsg); 6] = [
    (Lucide::Disc, "New song", new(Action::NewPiece(Kind::Song))),
    (
        Lucide::Volume2,
        "New effect",
        new(Action::NewPiece(Kind::Effect)),
    ),
    (
        Lucide::Settings,
        "New instrument",
        new(Action::NewInstrument),
    ),
    (Lucide::Copy, "Copy under a new name", new(Action::Copy)),
    (
        Lucide::Tag,
        "Rename everywhere (F2)",
        SoundMsg::Ask(Question::Name),
    ),
    (Lucide::Trash2, "Delete", new(Action::Delete)),
];

const fn new(action: Action) -> SoundMsg {
    SoundMsg::Do(action)
}

/// The widgets, and what they show.
pub struct SoundView<M: 'static> {
    list: Handle<ListView<M>>,
    play: Handle<Button<M>>,
    machines: Switches<M>,
    meters: Handle<Surface<M, Meters>>,
    status: Handle<Label<M>>,
    piece: PieceView<M>,
    /// What hides a song or an effect as a whole.
    pieces: Handle<Island<M>>,
    instrument: InstrumentView<M>,
    piano: Handle<Surface<M, Piano>>,
    shown: RefCell<Shown>,
}

struct Shown {
    /// What the project is made for.
    project: Project,
    entries: Vec<Entry>,
    /// Every instrument that a track can name.
    band: Vec<Arc<Instrument>>,
    chosen: usize,
    /// The texts of the button and the status, to leave them alone while they
    /// stay the same: this is asked for sixty times a second.
    texts: (String, String),
    /// Whether a preview of what is chosen has news.
    playing: bool,
    /// The machine that is heard.
    heard: Target,
}

impl Default for Shown {
    fn default() -> Shown {
        Shown {
            project: Project::default(),
            entries: Vec::new(),
            band: Vec::new(),
            chosen: 0,
            texts: Default::default(),
            playing: false,
            heard: Target::Pc,
        }
    }
}

impl<M: 'static> Default for SoundView<M> {
    fn default() -> SoundView<M> {
        SoundView {
            list: Handle::new(),
            play: Handle::new(),
            machines: Switches::default(),
            meters: Handle::new(),
            status: Handle::new(),
            piece: PieceView::default(),
            pieces: Handle::new(),
            instrument: InstrumentView::default(),
            piano: Handle::new(),
            shown: RefCell::default(),
        }
    }
}

impl<M: Clone + 'static> SoundView<M> {
    /// Where the widgets go. `map` makes the host's messages; everything else
    /// may only be called once the layout is mounted.
    pub fn layout(&self, map: impl Fn(SoundMsg) -> M + Clone + 'static) -> Layout<M> {
        let play = button("Play")
            .on_click(map(SoundMsg::Play))
            .bind(&self.play);
        let mut controls = row().padding(6).gap(6).align(Align::Center);
        controls = controls.child(play.width(72));
        for machine in self.machines.build(map.clone()) {
            controls = controls.child(machine);
        }
        // On a line of its own: the reasons of a machine can be long.
        let status = row().padding(6).child(label("").bind(&self.status).fill(1));
        let detail = column().children((
            controls,
            status,
            stack()
                .children((
                    island(self.piece.layout(map.clone()))
                        .bind(&self.pieces)
                        .fill(1),
                    self.instrument.layout(map.clone()).fill(1),
                ))
                .fill(1),
            surface(&self.piano, map.clone()).height(56),
        ));
        let names = column().child(island(self.names(map)).fill(1));
        let detail = column().child(island(detail).fill(1));
        let both = split(names, detail).position(200).min(120, 300).fill(1);
        column().child(island(column().child(both)).fill(1))
    }

    /// The list and the buttons above it.
    fn names(&self, map: impl Fn(SoundMsg) -> M + Clone + 'static) -> Layout<M> {
        let (choose, again, meters) = (map.clone(), map.clone(), map.clone());
        let mut tools = toolbar();
        for (icon, tip, _) in TOOLS {
            tools = tools.item(icon, tip);
        }
        let act = move |at: usize| map(TOOLS[at.min(TOOLS.len() - 1)].2.clone());
        column().children((
            row().padding(4).child(tools.on_click(act).fill(1)),
            list()
                .column("Name", Fill)
                .column_right("", 64)
                .on_select(move |row| choose(SoundMsg::Choose(row)))
                .on_activate(move |row| again(SoundMsg::Again(row)))
                .bind(&self.list)
                .fill(1),
            surface(&self.meters, meters).height(meters::HEIGHT),
        ))
    }

    /// Lists what `file` declares, keeping what is chosen if it is still there.
    pub fn show(&self, ui: &Ui<M>, book: &Book, file: &str) {
        self.meters.get().with(|meters| meters.count(book.usage()));
        self.machines.show(ui, book.project());
        let entries = entries(book, file);
        {
            let shown = self.shown.borrow();
            let same = shown.project == book.project() && shown.entries == entries;
            if same && shown.band == book.band() {
                return;
            }
        }
        let before = self.chosen();
        let row = before.and_then(|old| entries.iter().position(|new| new.is(&old)));
        let rows = Rows::new(&entries);
        {
            let mut shown = self.shown.borrow_mut();
            shown.project = book.project();
            (shown.entries, shown.band) = (entries, book.band());
        }
        self.list.get().set_model(rows);
        let last = self.shown.borrow().chosen;
        self.put(ui, row.unwrap_or(last));
        // What plays goes on, and so does the line that shows where.
        if row.is_none() || !self.shown.borrow().playing {
            self.playing(None);
        }
    }

    /// Shows what is in `row`; false if it is shown already.
    pub fn choose(&self, ui: &Ui<M>, row: usize) -> bool {
        if self.shown.borrow().chosen == row {
            return false;
        }
        self.put(ui, row);
        self.meters.get().with(Meters::forget);
        self.playing(None);
        true
    }

    /// Shows the declaration `item`, if it is listed.
    pub fn find(&self, ui: &Ui<M>, item: &Item) {
        let row = {
            let shown = self.shown.borrow();
            let mut entries = shown.entries.iter();
            entries.position(|entry| entry.item().as_ref() == Some(item))
        };
        if let Some(row) = row {
            self.choose(ui, row);
        }
    }

    fn put(&self, ui: &Ui<M>, row: usize) {
        {
            let mut shown = self.shown.borrow_mut();
            shown.chosen = row.min(shown.entries.len().saturating_sub(1));
        }
        let entry = self.chosen();
        let row = self.shown.borrow().chosen;
        self.list.get().select(entry.is_some().then_some(row));
        let is_instrument = matches!(entry, Some(Entry::Instrument(_)));
        ui.set_visible(self.pieces.get().id(), !is_instrument);
        ui.set_visible(self.instrument.id(), is_instrument);
        let band = || self.shown.borrow().band.clone();
        let project = self.shown.borrow().project;
        match &entry {
            Some(Entry::Piece(piece)) => self.piece.show(ui, project, Some(piece), band()),
            Some(Entry::Instrument(instrument)) => self.instrument.show(ui, instrument),
            None => self.piece.show(ui, project, None, band()),
        }
        let remarks = Remarks::of(project, entry.as_ref(), &self.shown.borrow().band);
        self.machines.remark(remarks);
        let playable = self.voice().is_some();
        self.piano.get().with(|piano| piano.enable(playable));
    }

    /// What is chosen in the list.
    pub fn chosen(&self) -> Option<Entry> {
        let shown = self.shown.borrow();
        shown.entries.get(shown.chosen).cloned()
    }

    /// What the keys of the piano play, and the key that shows best what it
    /// sounds like.
    pub fn voice(&self) -> Option<(Voice, u8)> {
        match self.chosen()? {
            Entry::Instrument(instrument) => {
                let good = instrument.problems.everywhere().is_none();
                good.then(|| (Voice::plain(&instrument.name), instrument.key()))
            }
            Entry::Piece(_) => {
                let (_, track) = self.piece.track()?;
                Some((Voice::of(&track), 60 - LOWEST_KEY))
            }
        }
    }

    /// What plays a note, and with which key.
    pub fn struck(&self, note: &Struck) -> Option<(Voice, u8)> {
        match note {
            Struck::Key(key) => Some((self.voice()?.0, *key)),
            Struck::Named(name) => {
                let shown = self.shown.borrow();
                let instrument = shown.band.iter().find(|i| i.name == *name)?;
                Some((Voice::plain(name), instrument.key()))
            }
        }
    }

    /// The changes that a button makes.
    pub fn act(&self, book: &Book, action: Action) -> Outcome {
        let chosen = self.chosen();
        let Some(Entry::Piece(piece)) = &chosen else {
            return actions::act(book, chosen.as_ref(), action);
        };
        let Some((at, _)) = self.piece.track() else {
            return actions::act(book, chosen.as_ref(), action);
        };
        match action {
            Action::Track(action) => compose::act(book, piece, at, action),
            Action::Notes(action) => {
                let (edits, note) = self.piece.notes(|roll| roll.sheet.act(action));
                Outcome {
                    note,
                    ..Outcome::of(edits)
                }
            }
            Action::Play(row) => {
                let (place, key) = (piece.track_place(at), "instrument".to_owned());
                let name = self.piece.instrument(row);
                Outcome {
                    note: Some(match &name {
                        Some(name) => Struck::Named(name.clone()),
                        None => Struck::Key(60 - LOWEST_KEY),
                    }),
                    ..Outcome::of(vec![match name {
                        Some(name) => Edit::Set(place, key, name),
                        None => Edit::Unset(place, key),
                    }])
                }
            }
            _ => actions::act(book, chosen.as_ref(), action),
        }
    }

    /// Whether each track of the song is silent.
    pub fn silent(&self) -> [bool; MAX_TRACKS] {
        self.piece.silent()
    }

    /// The changes that playing a key makes: with step entry on, it is written.
    pub fn enter(&self, key: u8) -> Vec<Edit> {
        match self.chosen() {
            Some(Entry::Piece(_)) => self.piece.notes(|roll| roll.enter(key)),
            _ => Vec::new(),
        }
    }

    /// What to copy: the call that plays the piece if the list has the
    /// keyboard, and else the notes that are selected.
    pub fn copy(&self, ui: &Ui<M>) -> Option<String> {
        let Entry::Piece(piece) = self.chosen()? else {
            return None;
        };
        match self.lists(ui) {
            true => Some(compose::call(&piece)),
            false => self.piece.notes(|roll| roll.sheet.copy()),
        }
    }

    /// Whether the list has the keyboard, and not what is chosen in it.
    pub fn lists(&self, ui: &Ui<M>) -> bool {
        ui.focus_holder() == Some(self.list.get().id())
    }

    /// The changes that put the notes in `text` at the cursor, or `None` if it
    /// has none.
    pub fn paste(&self, text: &str) -> Option<Vec<Edit>> {
        match self.chosen()? {
            Entry::Piece(_) => self.piece.notes(|roll| roll.sheet.paste(text)),
            Entry::Instrument(_) => None,
        }
    }

    /// The track that is edited and its notes.
    pub fn bars(&self) -> Option<(Place, Notes)> {
        let Entry::Piece(piece) = self.chosen()? else {
            return None;
        };
        let (at, track) = self.piece.track()?;
        Some((piece.track_place(at), Notes::new(&track.notes)))
    }

    /// Shows what an [`Outcome`] leads to, once its changes are made.
    pub fn follow(&self, ui: &Ui<M>, outcome: &Outcome) {
        if let Some(item) = &outcome.choose {
            self.find(ui, item);
        }
        if let Some(track) = outcome.track {
            self.piece.follow(ui, track);
        }
    }

    /// Looks at another part of what is chosen.
    pub fn look(&self, ui: &Ui<M>, look: Look) {
        match self.chosen() {
            Some(Entry::Instrument(_)) => self.instrument.look(ui, look),
            _ => self.piece.look(ui, look),
        }
    }

    /// Shows how to change an instrument that comes with the language.
    pub fn show_copy(&self) {
        self.instrument.show_copy();
    }

    /// Marks the machine that is heard.
    pub fn hear(&self, target: Target) {
        self.machines.hear(target);
        self.meters.get().with(|meters| meters.hear(target));
        self.shown.borrow_mut().heard = target;
        if !self.shown.borrow().playing {
            self.playing(None);
        }
    }

    /// Shows how the preview of what is chosen is doing, or that there is
    /// none. `target` is the machine that is heard.
    pub fn playing(&self, preview: Option<(&News, Target)>) {
        self.shown.borrow_mut().playing = preview.is_some();
        let Some(entry) = self.chosen() else {
            self.say("Play", String::new());
            return;
        };
        let Some((news, target)) = preview else {
            self.piece.play(None);
            self.meters.get().with(Meters::rest);
            let remarks = self.machines.remarks();
            let heard = self.shown.borrow().heard;
            self.say("Play", status::idle(&entry, heard, &remarks.on(heard)));
            return;
        };
        self.meters.get().with(|meters| meters.news(news));
        let frame = match news.progress {
            Progress::Playing(frame) => Some(frame.saturating_sub(BEHIND)),
            Progress::Preparing | Progress::Over => None,
        };
        let Entry::Piece(piece) = &entry else {
            self.say("Play", status::status(&entry, news, target, frame));
            return;
        };
        // The end of an effect goes on after its last step.
        let within = |frame: &u32| piece.kind == Kind::Song || *frame < piece.frames();
        self.piece.play(frame.filter(within));
        let button = match news.progress {
            Progress::Over => "Play",
            _ => "Stop",
        };
        self.say(button, status::status(&entry, news, target, frame));
    }

    fn say(&self, button: &str, status: String) {
        let texts = (button.to_owned(), status);
        let mut shown = self.shown.borrow_mut();
        if shown.texts.0 != texts.0 {
            self.play.get().set_text(&texts.0);
        }
        if shown.texts.1 != texts.1 {
            self.status.get().set_text(&texts.1);
        }
        shown.texts = texts;
    }

    /// What the line above the chosen entry says.
    pub fn remark(&self) -> String {
        self.shown.borrow().texts.1.clone()
    }

    /// Gives the keyboard to the list.
    pub fn focus(&self, ui: &Ui<M>) {
        ui.focus(self.list.get().id());
    }
}
