//! A game in a web worker.

use super::debug::Snapshot;
use super::program::{Options, Program};
use super::runner::{Order, Runner};
use super::shared::{Frame, Shared, Signal};
use bitstudio_page::{Heard, Role, Worker, say, wire};
use rivet_files::time::{Duration, Instant};
use rivet_machine::Pad;
use rivet_machine::gamepad::Gamepads;
use serde::{Deserialize, Serialize};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

/// What a page calls the worker.
const ROLE: &str = "game";

/// What the page sends to the worker.
#[derive(Serialize, Deserialize)]
enum Ask {
    Start(Program, Options),
    Order(Order),
    Pads([Pad; 2]),
    Gamepads([Pad; 2]),
}

/// What the worker tells the page.
#[derive(Serialize, Deserialize)]
enum News {
    /// The frames run and the speed.
    Status(u64, f32),
    Frame(Frame),
    Log(Vec<String>),
    Snapshot(Box<Snapshot>),
    Signal(Signal),
}

/// What the window has of the worker. Dropping it lets the game keep what it saved and
/// then stops it.
pub(super) struct Link(Option<Rc<Worker>>);

impl Link {
    pub(super) fn start(
        program: Program,
        options: Options,
        shared: Arc<Shared>,
        notify: impl Fn(Signal) + 'static,
    ) -> Link {
        let worker = Rc::new_cyclic(|worker: &std::rc::Weak<Worker>| {
            let gamepads = RefCell::new((Gamepads::open(), [Pad::default(); 2]));
            let worker = worker.clone();
            Worker::start(ROLE, move |heard| {
                let news = match heard {
                    Heard::Said(bytes) => wire::decode(&bytes),
                    Heard::Died(why) => Err(format!("the machine crashed: {why}")),
                };
                let news = news.unwrap_or_else(|why| News::Signal(Signal::Failed(why)));
                if let (News::Frame(_), Some(worker)) = (&news, worker.upgrade()) {
                    // Controllers have no events, and only the page can read them.
                    let (gamepads, before) = &mut *gamepads.borrow_mut();
                    let held = gamepads.pads();
                    if std::mem::replace(before, held) != held {
                        worker.send(&Ask::Gamepads(held));
                    }
                }
                if let Some(signal) = take(&shared, news) {
                    notify(signal);
                }
            })
        });
        worker.send(&Ask::Start(program, options));
        Link(Some(worker))
    }

    fn ask(&self, ask: &Ask) {
        if let Some(worker) = &self.0 {
            worker.send(ask);
        }
    }

    pub(super) fn send(&self, order: Order) {
        self.ask(&Ask::Order(order));
    }

    pub(super) fn set_pads(&self, _: &Shared, pads: [Pad; 2]) {
        self.ask(&Ask::Pads(pads));
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        if let Some(worker) = self.0.take().and_then(Rc::into_inner) {
            worker.finish();
        }
    }
}

/// Keeps the news for the window. Says what to tell it, unless it knows.
fn take(shared: &Shared, news: News) -> Option<Signal> {
    let (new, signal) = match news {
        News::Status(frames, speed) => {
            shared.set_frames(frames);
            shared.set_speed(speed);
            return None;
        }
        News::Frame(frame) => (shared.put_frame(frame), Signal::Frame),
        News::Log(lines) => (shared.put_log(lines), Signal::Log),
        News::Snapshot(snapshot) => (shared.put_snapshot(*snapshot), Signal::Debug),
        News::Signal(signal) => (true, signal),
    };
    new.then_some(signal)
}

/// The worker's side.
#[derive(Default)]
struct Playing {
    shared: Arc<Shared>,
    /// What the page was last told of the frames and the speed.
    told: Rc<Cell<(u64, f32)>>,
    /// Nothing before the start, and when it failed.
    runner: Option<Runner>,
    /// When the next turn is due, if there is to be one.
    due: Option<Instant>,
}

/// What the web worker called `name` does, if it is the one that runs a game.
pub(crate) fn role(name: &str) -> Option<Box<dyn Role>> {
    (name == ROLE).then(|| Box::new(Playing::default()) as _)
}

fn tell_status(shared: &Shared, told: &Cell<(u64, f32)>) {
    let now = (shared.frames(), shared.speed());
    if told.replace(now) != now {
        say(&News::Status(now.0, now.1));
    }
}

impl Playing {
    fn start(&mut self, program: Program, options: Options) {
        let (shared, told) = (self.shared.clone(), self.told.clone());
        let notify = move |signal| {
            tell_status(&shared, &told);
            let news = match signal {
                Signal::Frame => shared.take_frame().map(News::Frame),
                Signal::Log => Some(News::Log(shared.take_log())),
                Signal::Debug => {
                    let snapshot = shared.take_snapshot();
                    snapshot.map(|snapshot| News::Snapshot(Box::new(snapshot)))
                }
                other => Some(News::Signal(other)),
            };
            if let Some(news) = news {
                say(&news);
            }
        };
        match program.start(options, self.shared.clone(), Rc::new(notify)) {
            Ok(runner) => self.runner = Some(runner),
            Err(error) => say(&News::Signal(Signal::Failed(error))),
        }
        self.due = Some(Instant::now());
    }
}

impl Role for Playing {
    fn asked(&mut self, message: &[u8]) -> Result<(), String> {
        match wire::decode::<Ask>(message)? {
            Ask::Start(program, options) => self.start(program, options),
            Ask::Order(order) => {
                if let Some(runner) = &mut self.runner {
                    self.due = runner.asked(order).map(|wait| Instant::now() + wait);
                }
            }
            Ask::Pads(pads) => self.shared.set_pads(pads),
            Ask::Gamepads(pads) => self.shared.set_gamepads(pads),
        }
        tell_status(&self.shared, &self.told);
        Ok(())
    }

    fn turn(&mut self) -> Option<Duration> {
        let runner = self.runner.as_mut()?;
        // Any message brings a turn, too. A timer may ring up to a millisecond early.
        let left = self.due?.saturating_duration_since(Instant::now());
        if left >= Duration::from_millis(1) {
            return Some(left);
        }
        let wait = runner.turn();
        self.due = wait.map(|wait| Instant::now() + wait);
        tell_status(&self.shared, &self.told);
        wait
    }

    fn end(&mut self) {
        if let Some(mut runner) = self.runner.take() {
            runner.end();
        }
    }
}
