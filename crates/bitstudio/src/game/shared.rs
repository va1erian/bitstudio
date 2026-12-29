//! What the game thread and the window share. Nothing queues up: the window
//! gets the newest picture, and is signalled once until it takes it.

use super::debug::Snapshot;
use rivet_machine::Pad;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The most log lines kept while the window is busy; older ones are dropped.
const MOST_LINES: usize = 500;

/// A picture of the game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frame {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `width * height` RGBA pixels.
    pub rgba: Vec<u8>,
    /// Whether it lacks something for which the machine had no room.
    pub left_out: bool,
}

/// News from the game thread.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Signal {
    /// A new picture waits in [`GameSession::take_frame`](super::GameSession::take_frame).
    Frame,
    /// Log lines wait in [`GameSession::take_log`](super::GameSession::take_log).
    Log,
    /// The program failed; only a reset goes on.
    Failed(String),
    /// A saved game is there and could not be read.
    Unread(String),
    /// A screenshot was written, or why not.
    Saved(Result<PathBuf, String>),
    /// A snapshot of the debugged program waits in
    /// [`GameSession::take_snapshot`](super::GameSession::take_snapshot).
    Debug,
}

#[derive(Default)]
pub(super) struct Shared {
    frame: Mutex<Option<Frame>>,
    log: Mutex<Vec<String>>,
    /// Held by the keyboard, as the window says.
    pads: AtomicU64,
    /// Held by game controllers, as the game thread reads them.
    gamepads: AtomicU64,
    /// Buttons pressed since the last step, so that the game sees a tap
    /// shorter than a frame.
    pressed: AtomicU64,
    frames: AtomicU64,
    /// Frames per second, in tenths.
    speed: AtomicU32,
    snapshot: Mutex<Option<Snapshot>>,
    /// Up while something waits for the thread, which may be deep in a frame
    /// of a debugged program.
    interrupt: Arc<AtomicBool>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Two pads as one number, which threads can pass on whole.
fn both(pads: [Pad; 2]) -> u64 {
    u64::from(pads[0].0) | u64::from(pads[1].0) << 32
}

fn each(bits: u64) -> [Pad; 2] {
    [Pad(bits as u32), Pad((bits >> 32) as u32)]
}

impl Shared {
    /// Keeps `frame` as the newest; true when the window must be told.
    pub(super) fn put_frame(&self, frame: Frame) -> bool {
        lock(&self.frame).replace(frame).is_none()
    }

    pub(super) fn take_frame(&self) -> Option<Frame> {
        lock(&self.frame).take()
    }

    /// Adds log lines; true when the window must be told.
    pub(super) fn put_log(&self, mut lines: Vec<String>) -> bool {
        if lines.is_empty() {
            return false;
        }
        let mut log = lock(&self.log);
        let empty = log.is_empty();
        log.append(&mut lines);
        let excess = log.len().saturating_sub(MOST_LINES);
        log.drain(..excess);
        empty
    }

    pub(super) fn take_log(&self) -> Vec<String> {
        std::mem::take(&mut lock(&self.log))
    }

    /// Keeps `snapshot` as the newest; true when the window must be told.
    pub(super) fn put_snapshot(&self, snapshot: Snapshot) -> bool {
        lock(&self.snapshot).replace(snapshot).is_none()
    }

    pub(super) fn take_snapshot(&self) -> Option<Snapshot> {
        lock(&self.snapshot).take()
    }

    /// Whether a snapshot has not been taken yet.
    pub(super) fn snapshot_waits(&self) -> bool {
        lock(&self.snapshot).is_some()
    }

    /// The flag a debugger stops running for.
    pub(super) fn interrupt_flag(&self) -> Arc<AtomicBool> {
        self.interrupt.clone()
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn interrupt(&self) {
        self.interrupt.store(true, Ordering::Release);
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// Lowers the flag; to be done before looking for what raised it.
    pub(super) fn settle(&self) {
        self.interrupt.swap(false, Ordering::AcqRel);
    }

    pub(super) fn set_pads(&self, pads: [Pad; 2]) {
        self.hold(&self.pads, pads);
    }

    pub(super) fn set_gamepads(&self, pads: [Pad; 2]) {
        self.hold(&self.gamepads, pads);
    }

    /// Notes what one source of input holds; each leaves the other's alone.
    fn hold(&self, source: &AtomicU64, pads: [Pad; 2]) {
        source.store(both(pads), Ordering::Relaxed);
        // A stick is where it is now, and not where it was between two steps. Its directions
        // would be a push all the way, once it rests.
        let buttons = pads.map(Pad::without_stick);
        self.pressed.fetch_or(both(buttons), Ordering::Relaxed);
    }

    pub(super) fn pads(&self) -> [Pad; 2] {
        let pressed = each(self.pressed.swap(0, Ordering::Relaxed));
        let keys = each(self.pads.load(Ordering::Relaxed));
        let gamepads = each(self.gamepads.load(Ordering::Relaxed));
        [0, 1].map(|player| pressed[player] | keys[player] | gamepads[player])
    }

    /// Frames run since the game was started or reset.
    pub(super) fn frames(&self) -> u64 {
        self.frames.load(Ordering::Relaxed)
    }

    pub(super) fn set_frames(&self, frames: u64) {
        self.frames.store(frames, Ordering::Relaxed);
    }

    pub(super) fn speed(&self) -> f32 {
        self.speed.load(Ordering::Relaxed) as f32 / 10.0
    }

    pub(super) fn set_speed(&self, fps: f32) {
        self.speed.store((fps * 10.0) as u32, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_newest_picture_waits() {
        let shared = Shared::default();
        let frame = |width| Frame {
            width,
            height: 0,
            rgba: Vec::new(),
            left_out: false,
        };
        assert!(shared.put_frame(frame(1)));
        assert!(!shared.put_frame(frame(2)));
        assert_eq!(shared.take_frame().map(|f| f.width), Some(2));
        assert_eq!(shared.take_frame(), None);
        assert!(shared.put_frame(frame(3)));
    }

    #[test]
    fn a_tap_between_two_frames_is_seen_once() {
        let shared = Shared::default();
        shared.set_pads([Pad(8), Pad(1)]);
        shared.set_pads([Pad(0), Pad(1)]);
        assert_eq!(shared.pads(), [Pad(8), Pad(1)]);
        assert_eq!(shared.pads(), [Pad(0), Pad(1)]);
    }

    #[test]
    fn the_keyboard_and_controllers_do_not_let_go_for_each_other() {
        let shared = Shared::default();
        shared.set_gamepads([Pad(16), Pad(0)]);
        shared.set_pads([Pad(8), Pad(0)]);
        shared.set_pads([Pad(0), Pad(0)]);
        assert_eq!(shared.pads(), [Pad(24), Pad(0)]);
        assert_eq!(shared.pads(), [Pad(16), Pad(0)]);
        shared.set_gamepads([Pad(0), Pad(0)]);
        assert_eq!(shared.pads(), [Pad(0), Pad(0)]);
    }

    #[test]
    fn a_stick_is_where_it_was_last() {
        let shared = Shared::default();
        let at = |x| {
            let mut pad = Pad(0);
            pad.push(x, 0.0);
            pad
        };
        for x in [0.55, -0.3, 0.0] {
            shared.set_gamepads([Pad(0), at(0.55)]);
            shared.set_gamepads([Pad(0), at(x)]);
            shared.set_pads([Pad(1), Pad(2)]);
            assert_eq!(shared.pads(), [Pad(1), Pad(2) | at(x)], "{x}");
            assert_eq!(shared.pads(), [Pad(1), Pad(2) | at(x)], "{x}");
        }
    }

    #[test]
    fn a_flood_of_log_lines_is_cut() {
        let shared = Shared::default();
        assert!(shared.put_log(vec!["first".into()]));
        assert!(!shared.put_log((0..1000).map(|i| i.to_string()).collect()));
        let log = shared.take_log();
        assert_eq!(log.len(), MOST_LINES);
        assert_eq!(log.last().map(String::as_str), Some("999"));
    }
}
