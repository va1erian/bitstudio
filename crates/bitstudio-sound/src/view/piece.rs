//! The panel of a song or an effect: its tracks, the settings of the one that
//! is edited, and the notes.

use std::cell::{Cell as Shared, RefCell};
use std::sync::Arc;

use rivet_compiler::{DEFAULT_INSTRUMENT, MAX_TRACKS};
use rivet_project::Kind as Project;
use xui_core::app::Ui;
use xui_core::arrange::{Align, Handle, Layout, LayoutExt, column, list, row, stack, toolbar};
use xui_core::icon::{IconRef, Lucide};
use xui_core::widget::{Fill, ListModel, ListView, Placeable, Toolbar};

use super::cells;
use super::fields::Fields;
use super::instrument::FIELDS;
use super::msg::{Action, NoteAction, TrackAction};
use super::roll::RollFace;
use super::surface::{Surface, surface};
use super::tracks::{Heard, Tracks};
use super::{Look, Question, SoundMsg};
use crate::model::{Instrument, Kind, Piece, Track};

/// The buttons above the notes: those for tracks, and those for notes.
const TRACKS: [(Lucide, &str, TrackAction); 5] = [
    (Lucide::Plus, "Add a track", TrackAction::Add),
    (Lucide::Copy, "Copy this track", TrackAction::Copy),
    (
        Lucide::ChevronLeft,
        "Move the track to the left",
        TrackAction::Left,
    ),
    (
        Lucide::ChevronRight,
        "Move the track to the right",
        TrackAction::Right,
    ),
    (Lucide::Trash2, "Delete this track", TrackAction::Remove),
];
const NOTES: [(Lucide, &str, NoteAction); 3] = [
    (
        Lucide::ChevronUp,
        "A semitone higher (Up)",
        NoteAction::Raise(1),
    ),
    (
        Lucide::ChevronDown,
        "A semitone lower (Down)",
        NoteAction::Raise(-1),
    ),
    (
        Lucide::Repeat,
        "Repeat what is selected (Ctrl+D)",
        NoteAction::Repeat,
    ),
];
/// The place of the button for step entry.
const ENTRY: usize = NOTES.len();

pub(super) struct PieceView<M: 'static> {
    /// What the project is made for.
    project: Shared<Project>,
    tracks: Handle<Surface<M, Tracks>>,
    song: Handle<Surface<M, Fields>>,
    settings: Handle<Surface<M, Fields>>,
    track_tools: Handle<Toolbar<M>>,
    note_tools: Handle<Toolbar<M>>,
    instruments: Handle<ListView<M>>,
    roll: Handle<Surface<M, RollFace>>,
    shown: RefCell<Option<Arc<Piece>>>,
    /// The instruments in the list: none, and then all there are.
    band: RefCell<Vec<Arc<Instrument>>>,
    /// The track that is edited.
    track: Shared<usize>,
    heard: Shared<Heard>,
    /// Whether the list of instruments is where the notes are.
    choosing: Shared<bool>,
}

impl<M: 'static> Default for PieceView<M> {
    fn default() -> PieceView<M> {
        PieceView {
            project: Shared::default(),
            tracks: Handle::new(),
            song: Handle::new(),
            settings: Handle::new(),
            track_tools: Handle::new(),
            note_tools: Handle::new(),
            instruments: Handle::new(),
            roll: Handle::new(),
            shown: RefCell::new(None),
            band: RefCell::default(),
            track: Shared::new(0),
            heard: Shared::default(),
            choosing: Shared::new(false),
        }
    }
}

impl<M: Clone + 'static> PieceView<M> {
    pub fn layout(&self, map: impl Fn(SoundMsg) -> M + Clone + 'static) -> Layout<M> {
        let (of_track, of_notes) = (map.clone(), map.clone());
        let (choose, close) = (map.clone(), map.clone());
        let mut track_tools = toolbar();
        for (icon, tip, _) in TRACKS {
            track_tools = track_tools.item(icon, tip);
        }
        let mut note_tools = toolbar();
        for (icon, tip, _) in NOTES {
            note_tools = note_tools.item(icon, tip);
        }
        let act = move |at: usize| of_track(SoundMsg::Do(Action::Track(TRACKS[at].2)));
        let note = move |at: usize| match NOTES.get(at) {
            Some((.., action)) => of_notes(SoundMsg::Do(Action::Notes(*action))),
            None if at == ENTRY => of_notes(SoundMsg::Look(Look::StepEntry)),
            None => of_notes(SoundMsg::Ask(Question::Bars)),
        };
        let entry = "Step entry: the piano and the letters write notes at the cursor";
        let tools = row().align(Align::Center).children((
            track_tools.on_click(act).bind(&self.track_tools).fill(5),
            note_tools
                .toggle_item(Lucide::Pencil, entry)
                .item(Lucide::WrapText, "Lay out again: new bar lines")
                .on_click(note)
                .bind(&self.note_tools)
                .fill(5),
        ));
        let settings = row().children((
            surface(&self.song, map.clone()).width(74),
            surface(&self.settings, map.clone()).fill(1),
        ));
        column().padding(4).gap(4).children((
            surface(&self.tracks, map.clone()).height(24),
            settings.height(FIELDS),
            tools,
            stack()
                .children((
                    surface(&self.roll, map).fill(1),
                    list()
                        .column("Instrument of the track", Fill)
                        .on_select(move |row| choose(SoundMsg::Do(Action::Play(row))))
                        .on_activate(move |_| close(SoundMsg::Look(Look::Instruments)))
                        .bind(&self.instruments)
                        .fill(1),
                ))
                .fill(1),
        ))
    }

    /// Shows `piece`, which may use `band`.
    pub fn show(
        &self,
        ui: &Ui<M>,
        project: Project,
        piece: Option<&Arc<Piece>>,
        band: Vec<Arc<Instrument>>,
    ) {
        self.project.set(project);
        let old = self.shown.replace(piece.cloned());
        let name = |piece: Option<&Arc<Piece>>| piece.map(|piece| piece.name.clone());
        if name(old.as_ref()) != name(piece) {
            self.track.set(0);
            self.heard.set(Heard::default());
            self.choosing.set(false);
        }
        let names = |band: &[Arc<Instrument>]| -> Vec<String> {
            band.iter().map(|i| i.name.clone()).collect()
        };
        if names(&self.band.borrow()) != names(&band) {
            self.instruments.get().set_model(Names::new(&band));
        }
        self.band.replace(band);
        self.refresh(ui);
    }

    fn refresh(&self, ui: &Ui<M>) {
        let piece = self.shown.borrow().clone();
        let (choosing, there) = (self.choosing.get(), piece.is_some());
        let song = piece.as_ref().is_some_and(|p| p.kind == Kind::Song);
        ui.set_visible(self.tracks.get().id(), there);
        ui.set_visible(self.settings.get().id(), there);
        ui.set_visible(self.note_tools.get().id(), there);
        ui.set_visible(self.song.get().id(), song);
        ui.set_visible(self.track_tools.get().id(), song);
        ui.set_visible(self.instruments.get().id(), choosing);
        ui.set_visible(self.roll.get().id(), !choosing);
        let band = self.band.borrow();
        let last = piece
            .as_ref()
            .map_or(0, |p| p.tracks.len().saturating_sub(1));
        let track = self.track.get().min(last);
        self.track.set(track);
        if let Some(piece) = &piece {
            let heard = self.heard.get();
            self.tracks
                .get()
                .with(|face| face.show(piece, track, heard));
            self.song
                .get()
                .with(|face| face.show(cells::piece(piece), false));
            let cells = cells::track(self.project.get(), piece, track);
            self.settings.get().with(|face| face.show(cells, false));
            let row = piece.tracks.get(track).and_then(|track| {
                let name = track.instrument.as_ref().filter(|_| track.named)?;
                band.iter().position(|i| i.name == *name)
            });
            self.instruments
                .get()
                .select(Some(row.map_or(0, |row| row + 1)));
        }
        self.roll.get().with(|face| face.show(piece, track, &band));
    }

    /// Looks at another track, or changes who is heard.
    pub fn look(&self, ui: &Ui<M>, look: Look) {
        let mut heard = self.heard.get();
        match look {
            Look::Track(track) => self.track.set(track),
            Look::Mute(track) => heard.mute(track),
            Look::Solo(track) => heard.solo(track),
            Look::Instruments => {
                self.choosing.set(!self.choosing.get());
                self.refresh(ui);
                return match self.choosing.get() {
                    true => ui.focus(self.instruments.get().id()),
                    false => self.focus(ui),
                };
            }
            Look::StepEntry => {
                let on = self.note_tools.get().is_checked(ENTRY) == Some(true);
                self.roll.get().with(|roll| roll.entry = on);
                self.focus(ui);
            }
            _ => return,
        }
        self.heard.set(heard);
        self.refresh(ui);
    }

    /// Gives the keyboard to the notes.
    pub fn focus(&self, ui: &Ui<M>) {
        ui.focus(self.roll.get().id());
    }

    pub fn play(&self, frame: Option<u32>) {
        self.roll.get().with(|roll| roll.play(frame));
    }

    /// Whether each track is silent.
    pub fn silent(&self) -> [bool; MAX_TRACKS] {
        self.heard.get().silent()
    }

    /// The number of the track that is edited, and the track.
    pub fn track(&self) -> Option<(usize, Track)> {
        let piece = self.shown.borrow();
        let at = self.track.get();
        Some((at, piece.as_ref()?.tracks.get(at)?.clone()))
    }

    /// The name of the instrument in a row of the list: none in the first.
    pub fn instrument(&self, row: usize) -> Option<String> {
        let band = self.band.borrow();
        Some(band.get(row.checked_sub(1)?)?.name.clone())
    }

    /// Does something with the notes.
    pub fn notes<T>(&self, change: impl FnOnce(&mut RollFace) -> T) -> T {
        self.roll.get().with(change)
    }

    /// Follows what has become of the tracks.
    pub fn follow(&self, ui: &Ui<M>, action: TrackAction) {
        let (track, mut heard) = (self.track.get(), self.heard.get());
        let count = self.shown.borrow().as_ref().map_or(0, |p| p.tracks.len());
        match action {
            TrackAction::Add | TrackAction::Copy => self.track.set(count.saturating_sub(1)),
            TrackAction::Left => {
                heard.swap(track, track.saturating_sub(1));
                self.track.set(track.saturating_sub(1));
            }
            TrackAction::Right => {
                heard.swap(track, track + 1);
                self.track.set(track + 1);
            }
            TrackAction::Remove => heard.remove(track),
        }
        self.heard.set(heard);
        self.refresh(ui);
    }
}

/// The rows of the list of instruments.
struct Names(Vec<(String, Lucide)>);

impl Names {
    fn new(band: &[Arc<Instrument>]) -> Names {
        let none = (format!("none, which is {DEFAULT_INSTRUMENT}"), Lucide::Disc);
        let row = |i: &Arc<Instrument>| match i.builtin {
            true => (i.name.clone(), Lucide::Lock),
            false => (i.name.clone(), Lucide::Settings),
        };
        Names(std::iter::once(none).chain(band.iter().map(row)).collect())
    }
}

impl ListModel for Names {
    fn rows(&self) -> usize {
        self.0.len()
    }

    fn cell(&self, row: usize, column: usize) -> Option<&str> {
        let (name, _) = self.0.get(row)?;
        (column == 0).then_some(name)
    }

    fn icon(&self, row: usize) -> Option<IconRef> {
        Some(IconRef::Lucide(self.0.get(row)?.1))
    }
}
