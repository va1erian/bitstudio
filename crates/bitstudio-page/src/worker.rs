//! One worker, seen from the page.

use crate::host::{self, report};
use crate::message::Message;
use crate::pump::Pump;
use crate::wire;
use serde::Serialize;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen::prelude::*;
use web_sys::{Event, MessageEvent};

/// For how long a worker may finish what it does before it is stopped.
const GRACE: Duration = Duration::from_secs(3);

/// What comes from a worker.
pub enum Heard {
    /// It said this, in the form of [`wire`].
    Said(Vec<u8>),
    /// It is no more, for this reason.
    Died(String),
}

type Hear = Rc<dyn Fn(Heard)>;

/// A running worker with what listens to it.
struct Running {
    id: u64,
    worker: web_sys::Worker,
    _message: Closure<dyn Fn(MessageEvent)>,
    _error: Closure<dyn Fn(Event)>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.worker.set_onmessage(None);
        self.worker.set_onerror(None);
        host::stop(self.id);
    }
}

/// What is to become a worker, or is one.
enum State {
    /// One of the same role still finishes. These are the messages for the new one.
    Waiting(Vec<Vec<u8>>),
    Running(Running),
    Dead,
}

struct Shared {
    role: &'static str,
    hear: Hear,
    state: RefCell<State>,
}

struct Ending {
    role: &'static str,
    id: u64,
    _running: Running,
    /// Stops it if it takes too long.
    _timer: Pump,
}

thread_local! {
    static ENDING: RefCell<Vec<Ending>> = const { RefCell::new(Vec::new()) };
    static WAITING: RefCell<Vec<Rc<Shared>>> = const { RefCell::new(Vec::new()) };
}

/// A worker with a role. Dropping this stops it at once; [`Worker::finish`] does not.
pub struct Worker(Rc<Shared>);

impl Worker {
    /// Starts one in the role `role`, once all others of that role have finished.
    pub fn start(role: &'static str, hear: impl Fn(Heard) + 'static) -> Worker {
        let shared = Rc::new(Shared {
            role,
            hear: Rc::new(hear),
            state: RefCell::new(State::Waiting(Vec::new())),
        });
        let occupied = ENDING.with_borrow(|ending| ending.iter().any(|e| e.role == role));
        if occupied {
            WAITING.with_borrow_mut(|waiting| waiting.push(shared.clone()));
        } else {
            shared.run();
        }
        Worker(shared)
    }

    /// Sends it `message`. It has all files as they are now by then.
    pub fn send<T: Serialize>(&self, message: &T) {
        let bytes = match wire::encode(message) {
            Ok(bytes) => bytes,
            Err(problem) => return report(&problem),
        };
        host::sync();
        match &mut *self.0.state.borrow_mut() {
            State::Waiting(messages) => messages.push(bytes),
            State::Running(running) => host::post(&running.worker, Message::Said(bytes)),
            State::Dead => {}
        }
    }

    /// Lets it finish, without hearing from it any more but for the files it changes.
    pub fn finish(self) {
        let state = self.0.state.replace(State::Dead);
        if let State::Running(running) = state {
            end(self.0.role, running);
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let state = self.0.state.replace(State::Dead);
        if let State::Running(running) = state {
            // It may be what is calling: only the worker itself stops now.
            host::stop(running.id);
            end_now(running);
        }
        WAITING.with_borrow_mut(|waiting| waiting.retain(|w| !Rc::ptr_eq(w, &self.0)));
    }
}

impl Shared {
    fn run(self: &Rc<Shared>) {
        let (id, worker) = match host::start(self.role) {
            Ok(started) => started,
            Err(problem) => return self.die(format!("no worker can be started: {problem}")),
        };
        let shared = Rc::downgrade(self);
        let died = shared.clone();
        let message = Closure::<dyn Fn(MessageEvent)>::new(move |event: MessageEvent| {
            let hear = |heard| shared.upgrade().map(|shared| shared.heard(heard));
            match Message::unpack(&event) {
                Some(Message::Files(changes)) => host::changed(id, &changes),
                Some(Message::Said(bytes)) => {
                    hear(Heard::Said(bytes));
                }
                Some(Message::Speaker(port)) => host::speaker(port),
                Some(Message::Died(why)) => {
                    hear(Heard::Died(why));
                }
                Some(Message::End) => later(id),
                None => report("a worker sent something else"),
            }
        });
        let error = Closure::<dyn Fn(Event)>::new(move |event: Event| {
            if let Some(shared) = died.upgrade() {
                shared.heard(Heard::Died(reason(&event)));
            }
        });
        worker.set_onmessage(Some(message.as_ref().unchecked_ref()));
        worker.set_onerror(Some(error.as_ref().unchecked_ref()));
        let running = State::Running(Running {
            id,
            worker: worker.clone(),
            _message: message,
            _error: error,
        });
        if let State::Waiting(messages) = self.state.replace(running) {
            for bytes in messages {
                host::post(&worker, Message::Said(bytes));
            }
        }
    }

    fn heard(&self, heard: Heard) {
        match heard {
            Heard::Died(why) => self.die(why),
            // It may have been dropped while a message was on its way.
            Heard::Said(_) if matches!(*self.state.borrow(), State::Dead) => {}
            Heard::Said(_) => (self.hear)(heard),
        }
    }

    /// Of a panic that is told, the browser tells once more.
    fn die(&self, why: String) {
        let state = self.state.replace(State::Dead);
        if matches!(state, State::Dead) {
            return;
        }
        // Not now: this is called by what is dropped with it.
        if let State::Running(running) = state {
            end_now(running);
        }
        (self.hear)(Heard::Died(why));
    }
}

/// Why a worker is no more. The event has no message when it could not be loaded.
fn reason(event: &Event) -> String {
    let message = js_sys::Reflect::get(event, &"message".into());
    let message = message.ok().and_then(|message| message.as_string());
    message.unwrap_or_else(|| "a part of BitStudio could not be loaded".into())
}

/// Drops `running` after what is being done now.
fn end_now(running: Running) {
    retire("", running, Duration::ZERO);
}

fn end(role: &'static str, running: Running) {
    host::post(&running.worker, Message::End);
    retire(role, running, GRACE);
}

fn retire(role: &'static str, running: Running, after: Duration) {
    let id = running.id;
    let mut due = false;
    let timer = Pump::start(move || {
        if !std::mem::replace(&mut due, true) {
            return Some(after);
        }
        later(id);
        None
    });
    let ending = Ending {
        role,
        id,
        _running: running,
        _timer: timer,
    };
    ENDING.with_borrow_mut(|all| all.push(ending));
}

thread_local! {
    static GONE: RefCell<Option<Pump>> = const { RefCell::new(None) };
    static NUMBERS: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

/// Forgets the ending worker `id` once whatever calls this, which goes with it, is
/// done. Then those that wait for it start.
fn later(id: u64) {
    NUMBERS.with_borrow_mut(|numbers| numbers.push(id));
    GONE.with_borrow_mut(|gone| {
        let pump = gone.get_or_insert_with(|| {
            Pump::start(|| {
                clear();
                None
            })
        });
        pump.plan(Some(Duration::ZERO));
    });
}

fn clear() {
    let numbers = NUMBERS.take();
    let ended: Vec<Ending> = ENDING.with_borrow_mut(|all| {
        let ended = all.extract_if(.., |ending| numbers.contains(&ending.id));
        ended.collect()
    });
    drop(ended);
    let free = |shared: &mut Rc<Shared>| {
        ENDING.with_borrow(|ending| ending.iter().all(|e| e.role != shared.role))
    };
    let ready: Vec<Rc<Shared>> =
        WAITING.with_borrow_mut(|waiting| waiting.extract_if(.., free).collect());
    for shared in ready {
        shared.run();
    }
}
