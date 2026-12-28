//! One run of a game, the same for a plain and a debugged one: commands, frames at 60
//! a second, sound, pads, log and pictures.
//!
//! It goes in turns, each of a frame or less, so that a thread's loop can drive it on a
//! PC and a timer in a worker of a web page, which cannot wait for anything.

use super::debug::{DebugCommand, Snapshot};
use super::program::{Command, Options};
use super::shared::{Frame, Shared, Signal};
use rivet_files::time::{Duration, Instant};
use rivet_machine::audio::Audio;
use rivet_machine::gamepad::Gamepads;
use rivet_machine::pace::Pacer;
use rivet_machine::{SaveFile, encode_png};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{Receiver, TryRecvError};

/// What the game is asked, in the order it was asked.
#[derive(Clone, Debug, Serialize, Deserialize)]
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

/// How often the speed is measured.
const MEASURED: Duration = Duration::from_millis(500);

/// One run of an engine.
pub(super) struct Runner {
    engine: Box<dyn Engine>,
    sound: Option<Audio>,
    /// Nothing in a page, which reads them itself.
    gamepads: Option<Gamepads>,
    saves: Option<SaveFile>,
    shared: Arc<Shared>,
    notify: Rc<dyn Fn(Signal)>,
    frames: u64,
    pacer: Pacer,
    /// When the speed was last measured, and the frames run by then.
    measured: (Instant, u64),
    samples: Vec<[f32; 2]>,
    /// Whether the last frame is still to be reported. That waits until the next one is
    /// due: a program that is stopped by it is then never shown running in between.
    unreported: bool,
}

impl Runner {
    pub(super) fn new(
        mut engine: Box<dyn Engine>,
        options: Options,
        shared: Arc<Shared>,
        notify: Rc<dyn Fn(Signal)>,
    ) -> Runner {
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
            gamepads: (!cfg!(target_arch = "wasm32")).then(Gamepads::open),
            saves,
            shared,
            notify,
            frames: 0,
            pacer: Pacer::new(Instant::now()),
            measured: (Instant::now(), 0),
            samples: Vec::new(),
            unreported: false,
        }
    }

    /// Obeys `orders` and runs frames until the channel is closed.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn run(mut self, orders: &Receiver<Order>) {
        let mut wait = Some(Duration::ZERO);
        loop {
            // The channel tells of orders too coarsely to keep 60 frames a second.
            std::thread::sleep(wait.unwrap_or_default());
            self.shared.settle();
            let order = match wait {
                Some(_) => orders.try_recv(),
                None => orders.recv().map_err(|_| TryRecvError::Disconnected),
            };
            wait = match order {
                Ok(order) => self.asked(order),
                Err(TryRecvError::Empty) => self.turn(),
                Err(TryRecvError::Disconnected) => break,
            };
        }
        self.end();
    }

    /// Obeys an order. The answer is that of [`Runner::turn`].
    pub(super) fn asked(&mut self, order: Order) -> Option<Duration> {
        self.after_frame();
        self.obey(order);
        self.report();
        // A frame stepped or a stop left starts a new schedule, so that the time spent
        // standing is not caught up.
        self.pacer = Pacer::new(Instant::now());
        self.measured = (Instant::now(), self.frames);
        self.until(Duration::ZERO)
    }

    /// Runs on, for a frame at most. Says after how long the next turn is due, or that
    /// none is until something is asked.
    pub(super) fn turn(&mut self) -> Option<Duration> {
        self.after_frame();
        match self.frame() {
            Ran::Frame => {
                self.unreported = true;
                return Some(self.pacer.wait(Instant::now()));
            }
            Ran::Stopped | Ran::Failed(_) => self.report(),
            Ran::Interrupted => {}
        }
        self.until(Duration::ZERO)
    }

    /// Reports the last frame and the speed.
    fn after_frame(&mut self) {
        if !std::mem::take(&mut self.unreported) {
            return;
        }
        self.report();
        let elapsed = self.measured.0.elapsed();
        if elapsed >= MEASURED {
            let run = self.frames - self.measured.1;
            self.shared.set_speed(run as f32 / elapsed.as_secs_f32());
            self.measured = (Instant::now(), self.frames);
        }
    }

    /// `wait`, unless the engine stands.
    fn until(&self, wait: Duration) -> Option<Duration> {
        if self.engine.halted() {
            self.shared.set_speed(0.0);
            return None;
        }
        Some(wait)
    }

    /// Keeps the last of what was saved, which some machines hand over only now.
    pub(super) fn end(&mut self) {
        self.engine.reset();
        let saved = self.engine.take_save();
        let kept = self.saves.as_mut().map(|saves| saves.finish(saved));
        self.tell_unsaved(kept);
    }

    fn obey(&mut self, order: Order) {
        match order {
            Order::Debug(command) => self.engine.debug(command),
            Order::Game(Command::Pause(paused)) => self.engine.pause(paused),
            Order::Game(Command::Step) => {
                if self.engine.step() {
                    self.frame();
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
                let outcome = save(self.engine.as_ref(), &path).map(|()| path);
                (self.notify)(Signal::Saved(outcome));
            }
        }
        self.engine.obeyed();
    }

    fn frame(&mut self) -> Ran {
        if let Some(gamepads) = &mut self.gamepads {
            self.shared.set_gamepads(gamepads.pads());
        }
        let ran = self.engine.run(&self.shared);
        if self.shared.put_log(self.engine.take_log()) {
            (self.notify)(Signal::Log);
        }
        self.keep_save();
        match &ran {
            Ran::Frame => {
                self.frames += 1;
                self.shared.set_frames(self.frames);
                self.engine.take_audio(&mut self.samples);
                if let Some(sound) = &self.sound {
                    sound.push(&self.samples);
                }
                self.samples.clear();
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
