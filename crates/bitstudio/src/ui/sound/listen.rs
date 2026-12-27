//! Hearing what a Sound face shows.

use super::super::msg::Msg;
use super::super::state::Studio;
use super::super::tab::Tab;
use bitstudio_sound::{Book, Entry, Piece, Preview, Progress, Request, Script, SoundView, Struck};
use rivet_compiler::MAX_TRACKS;
use rivet_project::Target;

/// What is being heard.
pub(super) struct Playing {
    /// The number of the preview.
    run: u64,
    /// The tab that shows it.
    tab: u64,
    pub(super) name: String,
    /// What plays: a piece from its beginning, or a keyboard.
    script: Script,
    /// Whether it is an instrument that a note names, and not what is chosen.
    named: bool,
}

/// The sounds of the project and their preview.
pub(crate) struct Listening {
    book: Book,
    /// What the sources would say while the user is still dragging.
    trial: Option<Book>,
    /// Started with the first sound.
    preview: Option<Preview>,
    pub(super) playing: Option<Playing>,
    pub(super) heard: Target,
}

impl Listening {
    pub(crate) fn new(heard: Target) -> Listening {
        Listening {
            book: Book::default(),
            trial: None,
            preview: None,
            playing: None,
            heard,
        }
    }

    /// The name of what plays, and the frames it has played.
    pub(crate) fn state(&self) -> Option<(String, u64)> {
        let playing = self.playing.as_ref()?;
        Some((playing.name.clone(), self.frame().into()))
    }

    /// What is shown and heard.
    pub(super) fn book(&self) -> &Book {
        self.trial.as_ref().unwrap_or(&self.book)
    }

    /// Takes over what the sources say.
    pub(super) fn set_book(&mut self, book: Book) {
        self.book = book;
    }

    pub(super) fn try_book(&mut self, trial: Option<Book>) {
        self.trial = trial;
    }

    pub(super) fn trying(&self) -> bool {
        self.trial.is_some()
    }

    /// The frame that what is heard has come to.
    fn frame(&self) -> u32 {
        match self.preview.as_ref().map(Preview::progress) {
            Some(Progress::Playing(frame)) => frame,
            _ => 0,
        }
    }

    /// Whether a song or an effect plays.
    fn plays_piece(&self) -> bool {
        self.playing.as_ref().is_some_and(|p| !p.script.keys)
    }

    fn plays_keys(&self) -> bool {
        self.playing.as_ref().is_some_and(|p| p.script.keys)
    }
}

/// Whether a request takes the place of what plays or goes on from there.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Start {
    Again,
    GoOn,
}

impl Studio {
    /// What is chosen on the Sound face that is shown, and its tab.
    pub(super) fn chosen_sound(&self) -> Option<(u64, Entry)> {
        let (tab, view) = self.sound_view()?;
        Some((tab, view.chosen()?))
    }

    /// Changes what plays to what the sources say now, if that is not it any
    /// more.
    pub(super) fn keep_playing(&mut self) {
        let Some(playing) = &self.listening.playing else {
            return;
        };
        if playing.named {
            // It is only struck, and ends by itself.
            return;
        }
        if playing.script.keys {
            match self.keyboard() {
                Some((_, script, _)) if script == playing.script => {}
                Some(_) => self.strike(None),
                None => self.stop_sound(),
            }
            return;
        }
        match self.chosen_sound() {
            Some((tab, Entry::Piece(piece))) if piece.name == playing.name => {
                // With a mistake in it, the last good one plays on.
                let good = piece.problems.everywhere().is_none();
                if good && self.whole(&piece) != playing.script {
                    self.play_piece(tab, &piece, self.listening.frame(), Start::GoOn);
                }
            }
            _ => self.play_chosen(),
        }
    }

    /// The program of a piece from its beginning, which tells whether it has
    /// changed.
    fn whole(&self, piece: &Piece) -> Script {
        self.listening.book().script(piece, 0, &self.silent())
    }

    /// Which tracks are not to be heard.
    fn silent(&self) -> [bool; MAX_TRACKS] {
        let view = self.sound_view().map(|(_, view)| view);
        view.map(SoundView::silent).unwrap_or_default()
    }

    /// The keyboard of what is chosen: its name, its program, and the key that
    /// shows best what it sounds like.
    fn keyboard(&self) -> Option<(String, Script, u8)> {
        let (_, view) = self.sound_view()?;
        let (voice, key) = view.voice()?;
        let script = self.listening.book().keyboard(&voice);
        Some((voice.instrument, script, key))
    }

    /// Plays what is chosen: a piece from its beginning, an instrument a note.
    pub(super) fn play_chosen(&mut self) {
        match self.chosen_sound() {
            Some((tab, Entry::Piece(piece))) if piece.problems.everywhere().is_none() => {
                self.play_piece(tab, &piece, 0, Start::Again);
            }
            Some((_, Entry::Instrument(_))) => self.strike(None),
            _ => self.stop_sound(),
        }
    }

    /// Plays the piece from `frame` on, or stops what plays.
    pub(super) fn play_from(&mut self, frame: u32) {
        match self.chosen_sound() {
            _ if self.listening.plays_piece() => self.stop_sound(),
            Some((tab, Entry::Piece(piece))) if piece.problems.everywhere().is_none() => {
                // After its last step there is nothing to hear.
                let from = if frame < piece.frames() { frame } else { 0 };
                self.play_piece(tab, &piece, from, Start::Again);
            }
            _ => {}
        }
    }

    fn play_piece(&mut self, tab: u64, piece: &Piece, from: u32, start: Start) {
        let whole = self.whole(piece);
        let script = match from {
            0 => whole.clone(),
            _ => self.listening.book().script(piece, from, &self.silent()),
        };
        let request = Request::piece(script, from, self.settings.sound);
        self.ask(tab, piece.name.clone(), whole, request, start);
    }

    /// Lets the keyboard of what is chosen sound shortly. What plays already
    /// goes on if it is a keyboard.
    pub(super) fn strike(&mut self, note: Option<Struck>) {
        let Some((_, view)) = self.sound_view() else {
            return;
        };
        let voice = match &note {
            Some(note) => view.struck(note),
            None => view.voice(),
        };
        let Some((voice, key)) = voice else {
            return;
        };
        let named = matches!(note, Some(Struck::Named(_)));
        let script = self.listening.book().keyboard(&voice);
        let playing = self.listening.playing.as_ref();
        if note.is_some() && playing.is_some_and(|playing| playing.script == script) {
            if let Some(preview) = &self.listening.preview {
                preview.key(Some(key));
                preview.key(None);
            }
            return;
        }
        let Some(tab) = self.current_tab().map(|tab| tab.id) else {
            return;
        };
        let start = match self.listening.plays_piece() {
            true => Start::Again,
            false => Start::GoOn,
        };
        let request = Request::keyboard(script.clone(), key, self.settings.sound);
        self.ask(tab, voice.instrument, script, request, start);
        if let Some(playing) = &mut self.listening.playing {
            playing.named = named;
        }
    }

    /// Lets something that was written be heard, unless a piece plays: that
    /// changes by itself.
    pub(super) fn hear_change(&mut self, note: Option<Struck>) {
        if self.listening.plays_piece() || (note.is_none() && self.listening.plays_keys()) {
            return;
        }
        self.strike(note);
    }

    /// Holds a key of the piano, or none.
    pub(super) fn press(&mut self, key: Option<u8>) {
        if key.is_some() {
            let Some((name, script, _)) = self.keyboard() else {
                return;
            };
            let playing = self.listening.playing.as_ref();
            if playing.is_none_or(|playing| playing.script != script) {
                let Some(tab) = self.current_tab().map(|tab| tab.id) else {
                    return;
                };
                let request =
                    Request::keyboard(script.clone(), key.unwrap_or(0), self.settings.sound);
                self.ask(tab, name, script, request, Start::Again);
            }
        }
        if let Some(preview) = &self.listening.preview
            && self.listening.plays_keys()
        {
            preview.key(key);
        }
    }

    fn ask(&mut self, tab: u64, name: String, script: Script, request: Request, start: Start) {
        // Two things at once cannot be told apart.
        self.stop_wave();
        if !self.running.paused {
            self.pause_game();
        }
        let proxy = self.ui.proxy();
        let heard = self.listening.heard;
        let preview = self.listening.preview.get_or_insert_with(|| {
            Preview::new(heard, move || {
                let _ = proxy.send(Msg::SoundNews);
            })
        });
        let run = match start {
            Start::Again => preview.play(request),
            Start::GoOn => preview.change(request),
        };
        if !self.settings.sound {
            self.say("Sound is turned off in the Run menu");
        }
        self.listening.playing = Some(Playing {
            run,
            tab,
            name,
            script,
            named: false,
        });
    }

    pub(in crate::ui) fn stop_sound(&mut self) {
        self.stop_wave();
        let Some(playing) = self.listening.playing.take() else {
            return;
        };
        if let Some(preview) = &self.listening.preview {
            preview.stop();
        }
        let tab = self.tabs.iter().find(|tab| tab.id == playing.tab);
        if let Some(faces) = tab.and_then(|tab| tab.text()?.faces.as_ref()) {
            faces.view.playing(None);
        }
    }

    /// Stops what is heard unless its notes are in sight, where its Stop button
    /// is too.
    pub(in crate::ui) fn leave_sound(&mut self) {
        let shown = self.sound_view().map(|(tab, _)| tab);
        if (self.listening.playing.as_ref()).is_some_and(|playing| Some(playing.tab) != shown) {
            self.stop_sound();
        }
    }

    /// Shows or stops what is chosen.
    pub(super) fn play_or_stop(&mut self) {
        if self.listening.plays_piece() {
            self.stop_sound();
        } else {
            self.play_chosen();
        }
    }

    /// Another entry was chosen: a piece that plays gives way to it.
    pub(super) fn sound_chosen(&mut self) {
        let piece = matches!(self.chosen_sound(), Some((_, Entry::Piece(_))));
        if self.listening.plays_piece() && piece {
            self.play_chosen();
        } else {
            self.stop_sound();
        }
    }

    /// Lets the machine `target` be heard.
    pub(in crate::ui) fn hear(&mut self, target: Target) {
        self.listening.heard = target;
        if let Some(preview) = &self.listening.preview {
            preview.hear(target);
        }
        for page in self.tabs.iter().filter_map(Tab::text) {
            if let Some(faces) = &page.faces {
                faces.view.hear(target);
            }
        }
    }

    /// Shows how far the preview is.
    pub(in crate::ui) fn sound_news(&mut self) {
        let Some(preview) = &self.listening.preview else {
            return;
        };
        let news = preview.news();
        let current = self.listening.playing.as_ref().map(|playing| playing.run);
        // While a change is built, the one before it plays on.
        if current.is_none_or(|run| run < news.run) {
            return;
        }
        if let Some((_, view)) = self.sound_view() {
            view.playing(Some((&news, self.listening.heard)));
        }
        if news.progress == Progress::Over && current == Some(news.run) {
            self.listening.playing = None;
        }
    }
}
