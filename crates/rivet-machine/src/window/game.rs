//! The machine being played: its steps, its sound and why it stopped.

use super::message;
use super::notice::{About, Notice};
use crate::audio::Audio;
use crate::{Machine, MachineError, Pad, SaveFile};

/// How many frames have to pass after a failed save before another is shown, so
/// that a game which saves all the time can still be played.
pub(super) const QUIET_FRAMES: u32 = 60;

/// A machine and what becomes of its output, independent of any window.
pub(super) struct Game {
    machine: Box<dyn Machine>,
    sound: Option<Audio>,
    samples: Vec<[f32; 2]>,
    saves: Option<SaveFile>,
    /// What the player is to read before the game goes on.
    notice: Option<Notice>,
    /// Why the last save was not written, while none has worked since.
    unsaved: Option<String>,
    /// The frames until a failed save is shown again.
    quiet: u32,
    /// The last save has been written: closing has nothing left to do.
    closed: bool,
    /// Why the machine stopped, and the picture that says so.
    stopped: Option<(MachineError, Vec<u8>)>,
}

impl Game {
    /// A game about to start, with what it saved before.
    pub(super) fn new(
        mut machine: Box<dyn Machine>,
        sound: Option<Audio>,
        mut saves: Option<SaveFile>,
    ) -> Game {
        let found = saves.as_mut().map(SaveFile::read).unwrap_or_default();
        if let Some(bytes) = &found.saved {
            machine.insert_save(bytes);
        }
        let notice = found.problem.map(|problem| {
            eprintln!("{problem}");
            Notice::unread(machine.size(), &problem, found.saved.is_some())
        });
        Game {
            machine,
            sound,
            samples: Vec::new(),
            saves,
            notice,
            unsaved: None,
            quiet: 0,
            closed: false,
            stopped: None,
        }
    }

    pub(super) fn size(&self) -> (u32, u32) {
        self.machine.size()
    }

    /// Runs one frame unless the machine has stopped. Returns the reason if it
    /// stopped just now.
    pub(super) fn step(&mut self, pads: [Pad; 2]) -> Option<&MachineError> {
        if self.stopped.is_some() || self.waits(pads) {
            return None;
        }
        let outcome = self.machine.step(pads);
        for line in self.machine.take_log() {
            println!("{line}");
        }
        self.machine.take_audio(&mut self.samples);
        if let Some(sound) = &self.sound {
            sound.push(&self.samples);
        }
        self.samples.clear();
        self.quiet = self.quiet.saturating_sub(1);
        self.keep_save();
        let error = outcome.err()?;
        let mut why = error.to_string();
        if let Some(problem) = &self.unsaved {
            why = format!("{why}\n\nThe game is not saved: {problem}");
        }
        let shown = message::stopped(self.machine.size(), &why);
        Some(&self.stopped.insert((error, shown)).0)
    }

    /// Whether a notice still holds the game back. The press that ends it is not
    /// the game's.
    fn waits(&mut self, pads: [Pad; 2]) -> bool {
        let Some(notice) = &mut self.notice else {
            return false;
        };
        if notice.answered(pads) {
            self.notice = None;
        }
        true
    }

    /// Whether the picture is a message rather than the game's.
    pub(super) fn shows_message(&self) -> bool {
        self.notice.is_some() || self.stopped.is_some()
    }

    fn keep_save(&mut self) {
        let Some(saved) = self.machine.take_save() else {
            return;
        };
        let Some(saves) = &mut self.saves else {
            return;
        };
        let Err(problem) = saves.keep(Some(saved)) else {
            self.unsaved = None;
            // The next failure is news again.
            self.quiet = 0;
            return;
        };
        eprintln!("{problem}");
        if self.quiet == 0 {
            self.notice = Some(Notice::unsaved(self.machine.size(), &problem));
        }
        self.quiet = QUIET_FRAMES;
        self.unsaved = Some(problem);
    }

    /// Starts the program again; a stopped machine stays stopped.
    pub(super) fn reset(&mut self) {
        if self.stopped.is_none() {
            self.machine.reset();
        }
    }

    /// The machine's picture, or the one with what the player has to read.
    pub(super) fn picture(&self) -> &[u8] {
        match (&self.stopped, &self.notice) {
            // Closing has its own to say, also about a machine that has stopped.
            (_, Some(notice)) if notice.about() == About::Leaving => notice.picture(),
            (Some((_, message)), _) => message,
            (None, Some(notice)) => notice.picture(),
            (None, None) => self.machine.picture(),
        }
    }

    /// Asked to close the window: whether it may. It stays open once, to say
    /// that the last save failed.
    pub(super) fn leave(&mut self) -> bool {
        let told = self.about() == Some(About::Leaving);
        if told && !self.notice.as_ref().is_some_and(Notice::seen) {
            return false;
        }
        let Err(problem) = self.close() else {
            return true;
        };
        if !told {
            self.notice = Some(Notice::leaving(self.machine.size(), &problem));
        }
        told
    }

    fn about(&self) -> Option<About> {
        self.notice.as_ref().map(Notice::about)
    }

    /// Ends the game: writes what it saved last, which some machines hand over only
    /// when they are reset.
    ///
    /// # Errors
    ///
    /// When that cannot be written, for people.
    pub(super) fn close(&mut self) -> Result<(), String> {
        // A game that never began has saved nothing, whatever its machine says.
        if self.closed || self.about() == Some(About::Unread) {
            return Ok(());
        }
        self.machine.reset();
        let saved = self.machine.take_save();
        if let Some(saves) = &mut self.saves {
            saves
                .finish(saved)
                .inspect_err(|problem| eprintln!("{problem}"))?;
        }
        self.closed = true;
        Ok(())
    }

    /// The machine's failure, if it had one.
    pub(super) fn into_result(self) -> Result<(), MachineError> {
        self.stopped.map_or(Ok(()), |(error, _)| Err(error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Button;

    /// Counts its starts in what it saves, and like an emulator hands that over late.
    struct Counter {
        saved: Vec<u8>,
        ready: bool,
        picture: Vec<u8>,
    }

    impl Machine for Counter {
        fn size(&self) -> (u32, u32) {
            (64, 32)
        }

        fn step(&mut self, _: [Pad; 2]) -> Result<(), MachineError> {
            self.saved[0] += 1;
            Ok(())
        }

        fn picture(&self) -> &[u8] {
            &self.picture
        }

        fn take_audio(&mut self, _: &mut Vec<[f32; 2]>) {}

        fn reset(&mut self) {
            self.ready = true;
        }

        fn insert_save(&mut self, bytes: &[u8]) {
            self.saved = bytes.to_vec();
        }

        fn take_save(&mut self) -> Option<Vec<u8>> {
            std::mem::take(&mut self.ready).then(|| self.saved.clone())
        }
    }

    #[test]
    fn a_closed_window_leaves_the_last_save_for_the_next() {
        let path = std::env::temp_dir().join(format!("rivet-game-{}.sav", std::process::id()));
        for runs in 1..=3 {
            let machine = Counter {
                saved: vec![0],
                ready: false,
                picture: vec![0; 64 * 32 * 4],
            };
            let saves = Some(SaveFile::at(&path));
            let mut game = Game::new(Box::new(machine), None, saves);
            game.step([Pad::default(); 2]);
            assert!(game.leave());
            assert_eq!(game.into_result(), Ok(()));
            assert_eq!(std::fs::read(&path).unwrap(), [runs]);
        }
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_game_waits_until_an_unread_save_has_been_heard_of() {
        let path = std::env::temp_dir().join(format!("rivet-notice-{}.sav", std::process::id()));
        // A folder in the place of the file cannot be read.
        std::fs::create_dir_all(&path).unwrap();
        let counter = || {
            Box::new(Counter {
                saved: vec![0],
                ready: false,
                picture: vec![0; 64 * 32 * 4],
            })
        };
        let start = {
            let mut pad = Pad::default();
            pad.set(Button::Start, true);
            [pad, Pad::default()]
        };
        let released = [Pad::default(); 2];

        // Closed at the notice, nothing is written or even tried.
        let mut game = Game::new(counter(), None, Some(SaveFile::at(&path)));
        assert!(game.shows_message());
        assert!(game.leave());
        assert!(path.is_dir());

        let mut game = Game::new(counter(), None, Some(SaveFile::at(&path)));
        std::fs::remove_dir(&path).unwrap();
        for pads in [released, start, start] {
            game.step(pads);
            assert!(game.shows_message());
        }
        assert!(!path.exists(), "no frame has run");
        game.step(released);
        assert!(!game.shows_message());
        game.step(released);
        assert_eq!(game.close(), Ok(()));
        assert_eq!(std::fs::read(&path).unwrap(), [1]);
        std::fs::remove_file(&path).unwrap();
    }

    /// Works for one frame, then fails.
    struct Fragile {
        frames: u32,
        picture: Vec<u8>,
    }

    impl Machine for Fragile {
        fn size(&self) -> (u32, u32) {
            (64, 32)
        }

        fn step(&mut self, _: [Pad; 2]) -> Result<(), MachineError> {
            self.frames += 1;
            if self.frames > 1 {
                return Err(MachineError(format!("broke in frame {}", self.frames)));
            }
            Ok(())
        }

        fn picture(&self) -> &[u8] {
            &self.picture
        }

        fn take_audio(&mut self, _: &mut Vec<[f32; 2]>) {}

        fn reset(&mut self) {
            self.frames = 0;
        }
    }

    #[test]
    fn a_failure_is_shown_once_and_returned_at_the_end() {
        let picture = vec![7; 64 * 32 * 4];
        let machine = Fragile {
            frames: 0,
            picture: picture.clone(),
        };
        let mut game = Game::new(Box::new(machine), None, None);
        assert_eq!(game.step([Pad::default(); 2]), None);
        assert_eq!(game.picture(), picture);
        let reason = game.step([Pad::default(); 2]).cloned();
        assert_eq!(reason, Some(MachineError("broke in frame 2".into())));
        assert_ne!(game.picture(), picture);
        game.reset();
        assert_eq!(game.step([Pad::default(); 2]), None);
        assert!(game.shows_message());
        assert_eq!(game.into_result().err(), reason);
    }
}
