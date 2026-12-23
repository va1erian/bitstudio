//! The machine being played: its steps, its sound and why it stopped.

use super::message;
use crate::audio::Audio;
use crate::{Machine, MachineError, Pad};

/// A machine and what becomes of its output, independent of any window.
pub(super) struct Game {
    machine: Box<dyn Machine>,
    sound: Option<Audio>,
    samples: Vec<[f32; 2]>,
    /// Why the machine stopped, and the picture that says so.
    stopped: Option<(MachineError, Vec<u8>)>,
}

impl Game {
    pub(super) fn new(machine: Box<dyn Machine>, sound: Option<Audio>) -> Game {
        Game {
            machine,
            sound,
            samples: Vec::new(),
            stopped: None,
        }
    }

    pub(super) fn size(&self) -> (u32, u32) {
        self.machine.size()
    }

    /// Runs one frame unless the machine has stopped. Returns the reason if it
    /// stopped just now.
    pub(super) fn step(&mut self, pads: [Pad; 2]) -> Option<&MachineError> {
        if self.stopped.is_some() {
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
        let error = outcome.err()?;
        let shown = message::picture(self.machine.size(), &error.to_string());
        Some(&self.stopped.insert((error, shown)).0)
    }

    /// Starts the program again; a stopped machine stays stopped.
    pub(super) fn reset(&mut self) {
        if self.stopped.is_none() {
            self.machine.reset();
        }
    }

    pub(super) fn stopped(&self) -> bool {
        self.stopped.is_some()
    }

    /// The machine's picture, or the one saying why it stopped.
    pub(super) fn picture(&self) -> &[u8] {
        match &self.stopped {
            Some((_, message)) => message,
            None => self.machine.picture(),
        }
    }

    /// The machine's failure, if it had one.
    pub(super) fn into_result(self) -> Result<(), MachineError> {
        self.stopped.map_or(Ok(()), |(error, _)| Err(error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let mut game = Game::new(Box::new(machine), None);
        assert_eq!(game.step([Pad::default(); 2]), None);
        assert_eq!(game.picture(), picture);
        let reason = game.step([Pad::default(); 2]).cloned();
        assert_eq!(reason, Some(MachineError("broke in frame 2".into())));
        assert_ne!(game.picture(), picture);
        game.reset();
        assert_eq!(game.step([Pad::default(); 2]), None);
        assert!(game.stopped());
        assert_eq!(game.into_result().err(), reason);
    }
}
