//! WAV files in the tabs: seen, and heard.

use super::msg::Msg;
use super::state::Studio;
use super::tab::{Page, WavePage, title};
use bitstudio_sound::{Clip, Playback, WaveMsg, WaveView};
use xui::arrange::{LayoutExt, column};

/// The recording that plays, and the tab it is in.
pub(super) struct PlayingWave {
    tab: u64,
    playback: Playback,
    /// The sample it was last heard at.
    sample: usize,
}

impl Studio {
    /// What the report says of the recording that plays.
    pub(super) fn wave_state(&self) -> Option<(String, usize)> {
        let playing = self.playing_wave.as_ref()?;
        let name = self.wave_page(playing.tab)?.name.clone();
        Some((name, playing.sample))
    }

    /// Opens a WAV file of the project in a tab, or selects its tab and reads
    /// the file again.
    pub(super) fn open_wave(&mut self, name: &str) -> Result<(), String> {
        let Some(project) = &self.project else {
            return Ok(());
        };
        let file = rivet_files::fs::read(project.root().join(name))
            .map_err(|error| format!("cannot read {name}: {error}"))?;
        let clip = Clip::parse(&file).map_err(|problem| format!("{name}: {problem}"))?;
        if let Some(index) = self.tabs.iter().position(|t| t.name() == name) {
            self.select_tab(index);
            if let Page::Wave(page) = &mut self.tabs[index].page
                && page.clip != clip
            {
                page.clip = clip;
                page.view.show(&page.clip);
                self.stop_wave();
            }
            return Ok(());
        }
        let id = self.new_tab_id();
        let view = WaveView::default();
        let layout = column().child(view.layout(move |message| Msg::Wave(id, message)).fill(1));
        let page = WavePage {
            name: name.to_owned(),
            view,
            clip,
        };
        self.add_tab(id, title(name, false), layout, || {
            page.view.show(&page.clip);
            Page::Wave(Box::new(page))
        })
        .map_err(|error| error.to_string())
    }

    /// Something was done in the preview in the tab numbered `id`.
    pub(super) fn wave_message(&mut self, id: u64, message: WaveMsg) {
        let playing = self.playing_wave.as_ref().is_some_and(|p| p.tab == id);
        match message {
            WaveMsg::Toggle if playing => self.stop_wave(),
            WaveMsg::Toggle => self.play_wave(id, 0),
            WaveMsg::From(sample) => self.play_wave(id, sample),
        }
    }

    fn wave_page(&self, id: u64) -> Option<&WavePage> {
        let tab = self.tabs.iter().find(|tab| tab.id == id)?;
        match &tab.page {
            Page::Wave(page) => Some(page),
            _ => None,
        }
    }

    fn play_wave(&mut self, id: u64, from: usize) {
        // Two things at once cannot be told apart.
        self.stop_sound();
        if !self.running.paused {
            self.pause_game();
        }
        let aloud = self.settings.sound;
        let proxy = self.ui.proxy();
        let Some(page) = self.wave_page(id) else {
            return;
        };
        let playback = Playback::start(&page.clip, from, aloud, move || {
            let _ = proxy.send(Msg::WaveNews);
        });
        page.view.playing(Some(from));
        self.playing_wave = Some(PlayingWave {
            tab: id,
            playback,
            sample: from,
        });
        if !aloud {
            self.say("Sound is turned off in the Run menu");
        }
    }

    /// Shows how far the recording is.
    pub(super) fn wave_news(&mut self) {
        let Some(playing) = &mut self.playing_wave else {
            return;
        };
        let news = playing.playback.position();
        playing.sample = news.sample;
        let id = playing.tab;
        if let Some(page) = self.wave_page(id) {
            page.view.playing((!news.over).then_some(news.sample));
        }
        if news.over {
            self.playing_wave = None;
        }
        if news.no_device {
            self.say("There is no sound device to play on");
        }
    }

    pub(super) fn stop_wave(&mut self) {
        let Some(playing) = self.playing_wave.take() else {
            return;
        };
        if let Some(page) = self.wave_page(playing.tab) {
            page.view.playing(None);
        }
    }

    /// Stops a recording whose tab is no longer the one in sight.
    pub(super) fn leave_wave(&mut self) {
        let shown = self.current_tab().map(|tab| tab.id);
        if (self.playing_wave.as_ref()).is_some_and(|playing| Some(playing.tab) != shown) {
            self.stop_wave();
        }
    }
}
