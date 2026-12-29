//! Hearing a piece or an instrument: a thread that runs every machine and gives
//! the sound of one of them to the speakers. In a web page it is a worker, with the
//! same [`Player`] and [`Builder`].

mod builder;
mod fade;
mod keys;
mod machines;
mod player;
#[cfg(not(target_arch = "wasm32"))]
mod thread;
#[cfg(target_arch = "wasm32")]
mod web;

use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rivet_project::Target;

use crate::model::Script;
use builder::Builder;
pub use builder::Levels;
pub(crate) use fade::faded;
pub use machines::Machines;
use player::Player;
#[cfg(not(target_arch = "wasm32"))]
use thread::Link;
#[cfg(target_arch = "wasm32")]
use web::Link;
#[cfg(target_arch = "wasm32")]
pub use web::{ROLE, role};

/// How far a preview has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct News {
    /// What [`Preview::play`] or [`Preview::change`] returned.
    pub run: u64,
    /// How far it is.
    pub progress: Progress,
    /// The machines that cannot play it, and why.
    pub problems: Vec<(Target, String)>,
    /// Whether it was to be heard but there is no usable sound device.
    pub no_device: bool,
    /// How loud each machine was in the last frame, in the order in which tools list them.
    pub levels: Vec<f32>,
    /// What the machine that is heard played in the last frame.
    pub wave: Vec<f32>,
    /// For a keyboard, how loud a note is on each machine, once that is known.
    pub balance: Option<Levels>,
}

/// Something to play.
#[derive(Clone, Debug, Serialize, Deserialize)]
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

/// What the window asks of a preview.
#[derive(Clone, Debug, Serialize, Deserialize)]
enum Ask {
    Play(Request),
    Change(Request),
    Key(Option<u8>),
    Stop,
    Hear(Target),
}

enum Command {
    Asked(Ask),
    /// No more is wanted.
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

/// Tells the host that there are `news`, unless it knows already that there are some.
fn tell(shared: &Shared, news: News, notify: &dyn Fn()) {
    let told = {
        let mut shared = lock(shared);
        shared.0 = news;
        std::mem::replace(&mut shared.1, true)
    };
    if !told {
        notify();
    }
}

/// Something that plays. Dropping it ends the sound.
pub struct Preview {
    link: Link,
    shared: Shared,
    runs: u64,
}

impl Preview {
    /// Gets ready to play, and lets `heard` be heard. Calls `notify` when
    /// [`Preview::news`] has something new, and then not again until it is
    /// asked for.
    pub fn new(heard: Target, notify: impl Fn() + Send + 'static) -> Preview {
        let shared = Shared::default();
        Preview {
            link: Link::start(heard, shared.clone(), Box::new(notify)),
            shared,
            runs: 0,
        }
    }

    /// Plays `request` in place of what is playing, and returns its number. A
    /// song goes on until it is stopped.
    pub fn play(&mut self, request: Request) -> u64 {
        self.ask(request, Ask::Play)
    }

    /// Goes on with `request` where what is playing has come to, without a break.
    /// If nothing plays any more, it is played.
    pub fn change(&mut self, request: Request) -> u64 {
        self.ask(request, Ask::Change)
    }

    fn ask(&mut self, mut request: Request, ask: impl Fn(Request) -> Ask) -> u64 {
        self.runs += 1;
        request.run = self.runs;
        self.link.send(ask(request));
        self.runs
    }

    /// Holds a key of the keyboard, or none.
    pub fn key(&self, key: Option<u8>) {
        self.link.send(Ask::Key(key));
    }

    /// Ends what is playing.
    pub fn stop(&self) {
        self.link.send(Ask::Stop);
    }

    /// Lets `target` be heard from the next frame on.
    pub fn hear(&self, target: Target) {
        self.link.send(Ask::Hear(target));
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
}
