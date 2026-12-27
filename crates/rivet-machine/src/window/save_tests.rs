//! Saves that fail while a game runs in the window.

use super::game::{Game, QUIET_FRAMES};
use super::message;
use super::notice::READING_FRAMES;
use crate::{Button, Machine, MachineError, Pad, SaveFile};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const RELEASED: [Pad; 2] = [Pad(0); 2];

fn start() -> [Pad; 2] {
    let mut pad = Pad::default();
    pad.set(Button::Start, true);
    // The second player's, as a controller can be.
    [Pad::default(), pad]
}

/// Saves the number of the frame whenever it is told to.
struct Saver {
    frame: u8,
    saves: Arc<AtomicBool>,
    pending: Option<Vec<u8>>,
    picture: Vec<u8>,
}

impl Machine for Saver {
    fn size(&self) -> (u32, u32) {
        (320, 224)
    }

    fn step(&mut self, _: [Pad; 2]) -> Result<(), MachineError> {
        self.frame = self.frame.wrapping_add(1);
        if self.saves.load(Ordering::Relaxed) {
            self.pending = Some(vec![self.frame]);
        }
        Ok(())
    }

    fn picture(&self) -> &[u8] {
        &self.picture
    }

    fn take_audio(&mut self, _: &mut Vec<[f32; 2]>) {}

    fn reset(&mut self) {}

    fn take_save(&mut self) -> Option<Vec<u8>> {
        self.pending.take()
    }
}

/// A game with a save file in a folder of its own, and the switch that makes it
/// save in every frame.
fn game(name: &str) -> (Game, Arc<AtomicBool>, PathBuf) {
    let root = std::env::temp_dir().join(format!("rivet-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("game.sav");
    let saves = Arc::new(AtomicBool::new(false));
    let machine = Saver {
        frame: 0,
        saves: saves.clone(),
        pending: None,
        picture: vec![7; 320 * 224 * 4],
    };
    let game = Game::new(Box::new(machine), None, Some(SaveFile::at(&path)));
    (game, saves, path)
}

/// Lets the closing screen be up for long enough.
fn read(game: &mut Game) {
    for _ in 0..READING_FRAMES {
        game.step(RELEASED);
    }
}

/// A folder where the file goes: nothing can be written there.
fn block(path: &Path) {
    std::fs::create_dir(path).unwrap();
}

fn remove(path: &Path) {
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

fn answer(game: &mut Game) {
    for pads in [RELEASED, start(), RELEASED] {
        assert!(game.shows_message());
        game.step(pads);
    }
    assert!(!game.shows_message());
}

#[test]
fn a_save_that_fails_during_play_is_shown_and_play_goes_on() {
    let (mut game, saves, path) = game("fails");
    block(&path);
    saves.store(true, Ordering::Relaxed);
    game.step(RELEASED);
    assert!(game.shows_message());
    let shown = game.picture().to_vec();
    assert!(shown.chunks(4).any(|p| p == [255, 255, 255, 255]));
    saves.store(false, Ordering::Relaxed);
    answer(&mut game);

    std::fs::remove_dir(&path).unwrap();
    saves.store(true, Ordering::Relaxed);
    game.step(RELEASED);
    assert!(!game.shows_message(), "a save that works is not reported");
    // The three frames of the answer are not run: this is the second.
    assert_eq!(std::fs::read(&path).unwrap(), [2]);
    assert!(game.leave());
    remove(&path);
}

#[test]
fn start_held_since_before_the_failure_does_not_end_the_message() {
    let (mut game, saves, path) = game("held");
    block(&path);
    saves.store(true, Ordering::Relaxed);
    game.step(start());
    for pads in [start(), start(), RELEASED, RELEASED] {
        game.step(pads);
        assert!(game.shows_message());
    }
    game.step(start());
    game.step(RELEASED);
    assert!(!game.shows_message());
    remove(&path);
}

#[test]
fn saving_all_the_time_is_reported_once_and_again_after_a_pause() {
    let (mut game, saves, path) = game("often");
    block(&path);
    saves.store(true, Ordering::Relaxed);
    game.step(RELEASED);
    answer(&mut game);
    for _ in 0..3 * QUIET_FRAMES {
        game.step(RELEASED);
        assert!(!game.shows_message());
    }
    saves.store(false, Ordering::Relaxed);
    for _ in 0..QUIET_FRAMES {
        game.step(RELEASED);
    }
    saves.store(true, Ordering::Relaxed);
    game.step(RELEASED);
    assert!(game.shows_message());
    remove(&path);
}

#[test]
fn a_failure_after_a_save_that_worked_is_shown_at_once() {
    let (mut game, saves, path) = game("again");
    block(&path);
    saves.store(true, Ordering::Relaxed);
    game.step(RELEASED);
    answer(&mut game);
    std::fs::remove_dir(&path).unwrap();
    game.step(RELEASED);
    assert!(!game.shows_message());
    std::fs::remove_file(&path).unwrap();
    block(&path);
    game.step(RELEASED);
    assert!(game.shows_message());
    remove(&path);
}

#[test]
fn a_last_save_that_fails_keeps_the_window_open_once() {
    let (mut game, saves, path) = game("closing");
    block(&path);
    saves.store(true, Ordering::Relaxed);
    game.step(RELEASED);
    saves.store(false, Ordering::Relaxed);

    assert!(!game.leave());
    let leaving = game.picture().to_vec();
    // Start does not go back to a game that has been reset.
    for pads in [RELEASED, start(), RELEASED] {
        game.step(pads);
        assert_eq!(game.picture(), leaving);
    }
    assert!(!game.leave(), "a double press does not pass the screen by");
    read(&mut game);
    assert!(game.leave(), "the second time it closes");
    assert!(path.is_dir());
    remove(&path);
}

#[test]
fn a_last_save_is_tried_again_when_the_window_is_closed_again() {
    let (mut game, saves, path) = game("retry");
    block(&path);
    saves.store(true, Ordering::Relaxed);
    game.step(RELEASED);
    assert!(!game.leave());
    std::fs::remove_dir(&path).unwrap();
    read(&mut game);
    assert!(game.leave());
    assert_eq!(std::fs::read(&path).unwrap(), [1]);
    remove(&path);
}

#[test]
fn the_screens_say_why() {
    let size = (320, 224);
    for screen in [message::unsaved, message::leaving] {
        assert_ne!(screen(size, "disk full"), screen(size, "read-only"));
    }
}
