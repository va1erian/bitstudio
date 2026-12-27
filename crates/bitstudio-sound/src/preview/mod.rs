//! Hearing a piece or an instrument: a thread that runs every machine and gives
//! the sound of one of them to the speakers.

mod builder;
mod fade;
mod keys;
mod machines;
mod player;

use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use rivet_project::Target;

use crate::model::Script;
use builder::Builder;
pub use builder::Levels;
pub(crate) use fade::faded;
pub use machines::Machines;
use player::Player;

/// How far a preview has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Progress {
    /// It is being built.
    #[default]
    Preparing,
    /// It has come to this frame of the piece.
    Playing(u32),
    /// It is over: an effect has ended, nobody plays the keyboard any more, or
    /// no machine can play.
    Over,
}

/// News of the preview with the number `run`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct News {
    /// What [`Preview::play`] or [`Preview::change`] returned.
    pub run: u64,
    /// How far it is.
    pub progress: Progress,
    /// The machines that cannot play it, and why.
    pub problems: Vec<(Target, String)>,
    /// Whether it was to be heard but there is no usable sound device.
    pub no_device: bool,
    /// How loud each machine was in the last frame, in the order of
    /// [`Target::FLAT`].
    pub levels: [f32; Target::FLAT.len()],
    /// What the machine that is heard played in the last frame.
    pub wave: Vec<f32>,
    /// For a keyboard, how loud a note is on each machine, once that is known.
    pub balance: Option<Levels>,
}

/// Something to play.
#[derive(Clone, Debug)]
pub struct Request {
    run: u64,
    /// Its program.
    pub script: Script,
    /// The frame of the piece from which on it is heard.
    pub from: u32,
    /// The key that shows what a changed instrument sounds like, from 0.
    pub key: u8,
    /// Whether to use the speakers.
    pub aloud: bool,
}

impl Request {
    /// Plays `script` from the frame `from`.
    pub fn piece(script: Script, from: u32, aloud: bool) -> Request {
        Request {
            run: 0,
            script,
            from,
            key: 0,
            aloud,
        }
    }

    /// Lets the keys of `script` be played.
    pub fn keyboard(script: Script, key: u8, aloud: bool) -> Request {
        Request {
            run: 0,
            script,
            from: 0,
            key,
            aloud,
        }
    }
}

enum Command {
    Play(Request),
    Change(Request),
    Key(Option<u8>),
    Stop,
    Hear(Target),
    Quit,
    /// From the builder: the program of a request.
    Ready(u64, Box<Machines>),
    /// From the builder: how loud its keyboard is.
    Measured(u64, Levels),
}

/// The newest news, and whether the host was told that there are some.
type Shared = Arc<Mutex<(News, bool)>>;

fn lock(shared: &Shared) -> MutexGuard<'_, (News, bool)> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The thread that plays. Dropping it ends the sound and waits for it.
pub struct Preview {
    commands: Sender<Command>,
    shared: Shared,
    thread: Option<JoinHandle<()>>,
    runs: u64,
}

impl Preview {
    /// Starts the thread, which lets `heard` be heard. It calls `notify` when
    /// [`Preview::news`] has something new, and then not again until it is
    /// asked for.
    pub fn new(heard: Target, notify: impl Fn() + Send + 'static) -> Preview {
        let (commands, inbox) = mpsc::channel();
        let shared = Shared::default();
        let (told, done) = (shared.clone(), commands.clone());
        let thread = std::thread::spawn(move || {
            let builder = Builder::new(done);
            Player::new(inbox, builder, told, Box::new(notify), heard).run();
        });
        Preview {
            commands,
            shared,
            thread: Some(thread),
            runs: 0,
        }
    }

    /// Plays `request` in place of what is playing, and returns its number. A
    /// song goes on until it is stopped.
    pub fn play(&mut self, request: Request) -> u64 {
        self.ask(request, Command::Play)
    }

    /// Goes on with `request` where what is playing has come to, without a break.
    /// If nothing plays any more, it is played.
    pub fn change(&mut self, request: Request) -> u64 {
        self.ask(request, Command::Change)
    }

    fn ask(&mut self, mut request: Request, command: impl Fn(Request) -> Command) -> u64 {
        self.runs += 1;
        request.run = self.runs;
        self.send(command(request));
        self.runs
    }

    /// Holds a key of the keyboard, or none.
    pub fn key(&self, key: Option<u8>) {
        self.send(Command::Key(key));
    }

    /// Ends what is playing.
    pub fn stop(&self) {
        self.send(Command::Stop);
    }

    /// Lets `target` be heard from the next frame on.
    pub fn hear(&self, target: Target) {
        self.send(Command::Hear(target));
    }

    /// The newest news.
    pub fn news(&self) -> News {
        let mut shared = lock(&self.shared);
        shared.1 = false;
        shared.0.clone()
    }

    /// How far the newest preview is, without counting as asked for.
    pub fn progress(&self) -> Progress {
        lock(&self.shared).0.progress
    }

    fn send(&self, command: Command) {
        // The thread only ends early if `notify` panics.
        let _ = self.commands.send(command);
    }
}

impl Drop for Preview {
    fn drop(&mut self) {
        self.send(Command::Quit);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
