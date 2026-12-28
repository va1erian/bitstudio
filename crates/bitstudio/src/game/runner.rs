//! The loop of a game thread, the same for a plain and a debugged game:
//! commands, frames at 60 a second, sound, pads, log and pictures.

use super::debug::{DebugCommand, Snapshot};
use super::session::{Command, Options};
use super::shared::{Frame, Shared, Signal};
use crate::jobs::panic_message;
use rivet_files::time::{Duration, Instant};
use rivet_machine::audio::Audio;
use rivet_machine::gamepad::Gamepads;
use rivet_machine::pace::Pacer;
use rivet_machine::{SaveFile, encode_png};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};

/// What the thread is asked, in the order it was asked.
pub(super) enum Order {
    Game(Command),
    Debug(DebugCommand),
}

/// How far an [`Engine::run`] got.
pub(super) enum Ran {
    /// To the end of a frame, whose picture and sound are ready.
    Frame,
    /// To a stop of the debugger.
    Stopped,
    /// The program failed.
    Failed(String),
    /// Only until something was asked of the thread.
    Interrupted,
}

/// A program that the [`Runner`] drives.
pub(super) trait Engine {
    /// Runs on towards the end of the frame.
    fn run(&mut self, shared: &Shared) -> Ran;
    /// Whether no frame is to run until a command says so.
    fn halted(&self) -> bool;
    /// Stops or goes on.
    fn pause(&mut self, paused: bool);
    /// Asks for one frame; true when it is to be run now although halted.
    fn step(&mut self) -> bool;
    /// Starts the program again.
    fn reset(&mut self);
    /// Obeys a debugger's command; a plain game has no debugger.
    fn debug(&mut self, command: DebugCommand);
    /// A command of either kind was obeyed.
    fn obeyed(&mut self);
    /// A snapshot that is due; `waits` when the last one was not taken.
    fn snapshot(&mut self, frames: u64, waits: bool) -> Option<Snapshot>;
    /// The picture's size.
    fn size(&self) -> (u32, u32);
    /// The picture of the last whole frame.
    fn picture(&self) -> &[u8];
    /// Whether it lacks something for which the machine had no room.
    fn left_out(&self) -> bool;
    /// Moves out what the program logged.
    fn take_log(&mut self) -> Vec<String>;
    /// Moves out the sound made.
    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>);
    /// Starts the program again, with what it saved before.
    fn insert_save(&mut self, bytes: &[u8]);
    /// Moves out what the program saved, if that changed.
    fn take_save(&mut self) -> Option<Vec<u8>>;
}

/// Runs `work`, reporting a panic of the machine as a failure of the game.
pub(super) fn contained(notify: &dyn Fn(Signal), work: impl FnOnce()) {
    if let Err(panic) = catch_unwind(AssertUnwindSafe(work)) {
        let message = panic_message(panic.as_ref());
        notify(Signal::Failed(format!("the machine crashed: {message}")));
    }
}

/// One run of an engine on the thread it is called on.
pub(super) struct Runner<'a> {
    engine: &'a mut dyn Engine,
    sound: Option<Audio>,
    gamepads: Gamepads,
    saves: Option<SaveFile>,
    shared: Arc<Shared>,
    notify: &'a dyn Fn(Signal),
    frames: u64,
}

impl<'a> Runner<'a> {
    pub(super) fn new(
        engine: &'a mut dyn Engine,
        options: Options,
        shared: Arc<Shared>,
        notify: &'a dyn Fn(Signal),
    ) -> Runner<'a> {
        let mut saves = options.saves.map(SaveFile::at);
        let found = saves.as_mut().map(SaveFile::read).unwrap_or_default();
        if let Some(bytes) = &found.saved {
            engine.insert_save(bytes);
        }
        if let Some(problem) = found.problem {
            notify(Signal::Unread(problem));
        }
        Runner {
            engine,
            sound: options.sound.then(Audio::open).flatten(),
            gamepads: Gamepads::open(),
            saves,
            shared,
            notify,
            frames: 0,
        }
    }

    /// Obeys `orders` and runs frames until the channel is closed.
    pub(super) fn run(mut self, orders: &Receiver<Order>) {
        self.play(orders);
        // Some machines hand over the last of what was saved only now.
        self.engine.reset();
        let saved = self.engine.take_save();
        let kept = self.saves.as_mut().map(|saves| saves.finish(saved));
        self.tell_unsaved(kept);
    }

    fn play(&mut self, orders: &Receiver<Order>) {
        let mut pacer = Pacer::new(Instant::now());
        let mut samples = Vec::new();
        let mut measured = (Instant::now(), 0_u64);
        loop {
            self.shared.settle();
            let order = if self.engine.halted() {
                match orders.recv_timeout(Duration::from_millis(100)) {
                    Ok(order) => Some(order),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            } else {
                match orders.try_recv() {
                    Ok(order) => Some(order),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => return,
                }
            };
            if let Some(order) = order {
                self.obey(order, &mut samples);
                self.report();
                // A frame stepped or a stop left starts a new schedule, so
                // that the time spent standing is not caught up.
                pacer = Pacer::new(Instant::now());
                measured = (Instant::now(), self.frames);
                continue;
            }
            if self.engine.halted() {
                self.shared.set_speed(0.0);
                continue;
            }
            match self.frame(&mut samples) {
                Ran::Frame => std::thread::sleep(pacer.wait(Instant::now())),
                Ran::Stopped | Ran::Failed(_) => self.shared.set_speed(0.0),
                Ran::Interrupted => continue,
            }
            self.report();
            let elapsed = measured.0.elapsed();
            if !self.engine.halted() && elapsed >= Duration::from_millis(500) {
                let run = self.frames - measured.1;
                self.shared.set_speed(run as f32 / elapsed.as_secs_f32());
                measured = (Instant::now(), self.frames);
            }
        }
    }

    fn obey(&mut self, order: Order, samples: &mut Vec<[f32; 2]>) {
        match order {
            Order::Debug(command) => self.engine.debug(command),
            Order::Game(Command::Pause(paused)) => self.engine.pause(paused),
            Order::Game(Command::Step) => {
                if self.engine.step() {
                    self.frame(samples);
                }
            }
            Order::Game(Command::Reset) => {
                self.engine.reset();
                self.frames = 0;
                self.shared.set_frames(0);
                if self.engine.halted() {
                    self.publish();
                }
            }
            Order::Game(Command::Screenshot(path)) => {
                let outcome = save(self.engine, &path).map(|()| path);
                (self.notify)(Signal::Saved(outcome));
            }
        }
        self.engine.obeyed();
    }

    fn frame(&mut self, samples: &mut Vec<[f32; 2]>) -> Ran {
        self.shared.set_gamepads(self.gamepads.pads());
        let ran = self.engine.run(&self.shared);
        if self.shared.put_log(self.engine.take_log()) {
            (self.notify)(Signal::Log);
        }
        self.keep_save();
        match &ran {
            Ran::Frame => {
                self.frames += 1;
                self.shared.set_frames(self.frames);
                self.engine.take_audio(samples);
                if let Some(sound) = &self.sound {
                    sound.push(samples);
                }
                samples.clear();
                self.publish();
            }
            Ran::Failed(message) => (self.notify)(Signal::Failed(message.clone())),
            Ran::Stopped | Ran::Interrupted => {}
        }
        ran
    }

    fn keep_save(&mut self) {
        let saved = self.engine.take_save();
        let kept = self.saves.as_mut().map(|saves| saves.keep(saved));
        self.tell_unsaved(kept);
    }

    fn tell_unsaved(&self, kept: Option<Result<(), String>>) {
        if let Some(Err(problem)) = kept
            && self.shared.put_log(vec![problem])
        {
            (self.notify)(Signal::Log);
        }
    }

    fn publish(&self) {
        let (width, height) = self.engine.size();
        let frame = Frame {
            width,
            height,
            rgba: self.engine.picture().to_vec(),
            left_out: self.engine.left_out(),
        };
        if self.shared.put_frame(frame) {
            (self.notify)(Signal::Frame);
        }
    }

    fn report(&mut self) {
        let waits = self.shared.snapshot_waits();
        if let Some(snapshot) = self.engine.snapshot(self.frames, waits)
            && self.shared.put_snapshot(snapshot)
        {
            (self.notify)(Signal::Debug);
        }
    }
}

fn save(engine: &dyn Engine, path: &Path) -> Result<(), String> {
    let (width, height) = engine.size();
    let png = encode_png(width, height, engine.picture()).map_err(|e| e.to_string())?;
    if let Some(folder) = path.parent() {
        rivet_files::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    rivet_files::fs::write(path, png).map_err(|e| format!("cannot write {}: {e}", path.display()))
}
