//! Work in turns, for want of a thread that could sleep between them.

use js_sys::Function;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen::prelude::*;
use web_sys::MessageChannel;

#[wasm_bindgen]
extern "C" {
    // Of the window and of a worker alike, which `web-sys` keeps apart.
    #[wasm_bindgen(js_name = setTimeout)]
    fn set_timeout(work: &Function, milliseconds: f64) -> f64;
    #[wasm_bindgen(js_name = clearTimeout)]
    fn clear_timeout(timer: f64);
}

struct State {
    turn: RefCell<Box<dyn FnMut() -> Option<Duration>>>,
    timer: Cell<Option<f64>>,
    /// Whether a turn is wanted when the message under way arrives.
    soon: Cell<bool>,
    /// Whether a message is under way.
    sent: Cell<bool>,
    /// For messages to itself. Browsers have a timer that is set again and again wait for
    /// 4 ms at least, which a game that is late does not have.
    channel: MessageChannel,
    rings: RefCell<Option<Rings>>,
}

/// What the browser calls.
struct Rings {
    timer: Closure<dyn FnMut()>,
    _message: Closure<dyn FnMut()>,
}

impl State {
    fn plan(&self, wait: Option<Duration>) {
        self.soon.set(false);
        if let Some(timer) = self.timer.take() {
            clear_timeout(timer);
        }
        match wait {
            None => {}
            // A timer counts whole milliseconds, and rounds down.
            Some(wait) if wait < Duration::from_millis(1) => {
                self.soon.set(true);
                if !self.sent.replace(true) {
                    let sent = self.channel.port2().post_message(&JsValue::NULL);
                    // There is nothing in it that could not be sent.
                    sent.unwrap_or_else(|_| self.sent.set(false));
                }
            }
            Some(wait) => {
                if let Some(rings) = &*self.rings.borrow() {
                    let ring = rings.timer.as_ref().unchecked_ref();
                    self.timer
                        .set(Some(set_timeout(ring, wait.as_secs_f64() * 1000.0)));
                }
            }
        }
    }

    fn take_turn(&self) {
        let wait = (self.turn.borrow_mut())();
        self.plan(wait);
    }
}

/// Something that is done in turns until it is dropped.
pub struct Pump(Rc<State>);

impl Pump {
    /// Calls `turn` soon, and then again after as long as it says, until it says
    /// nothing. It must not drop the pump.
    ///
    /// # Panics
    ///
    /// In a browser without `MessageChannel`, where nothing of this program runs.
    pub fn start(turn: impl FnMut() -> Option<Duration> + 'static) -> Pump {
        let state = Rc::new(State {
            turn: RefCell::new(Box::new(turn)),
            timer: Cell::new(None),
            soon: Cell::new(false),
            sent: Cell::new(false),
            channel: MessageChannel::new().expect("every browser has message channels"),
            rings: RefCell::new(None),
        });
        let (rung, told) = (Rc::downgrade(&state), Rc::downgrade(&state));
        let timer = Closure::new(move || {
            if let Some(state) = rung.upgrade() {
                state.timer.set(None);
                state.take_turn();
            }
        });
        let message = Closure::<dyn FnMut()>::new(move || {
            if let Some(state) = told.upgrade() {
                state.sent.set(false);
                if state.soon.take() {
                    state.take_turn();
                }
            }
        });
        let port = state.channel.port1();
        port.set_onmessage(Some(message.as_ref().unchecked_ref()));
        *state.rings.borrow_mut() = Some(Rings {
            timer,
            _message: message,
        });
        state.plan(Some(Duration::ZERO));
        Pump(state)
    }

    /// Has the next turn come after `wait` instead, or not at all.
    pub fn plan(&self, wait: Option<Duration>) {
        self.0.plan(wait);
    }
}

impl Drop for Pump {
    fn drop(&mut self) {
        self.0.plan(None);
        let port = self.0.channel.port1();
        port.set_onmessage(None);
        port.close();
    }
}
