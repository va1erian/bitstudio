//! Work in turns, for want of a thread that could sleep between them.

use js_sys::Function;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen::prelude::*;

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
    ring: RefCell<Option<Closure<dyn FnMut()>>>,
}

impl State {
    fn plan(&self, wait: Option<Duration>) {
        if let Some(timer) = self.timer.take() {
            clear_timeout(timer);
        }
        if let (Some(wait), Some(ring)) = (wait, &*self.ring.borrow()) {
            let ring = ring.as_ref().unchecked_ref();
            // A timer counts whole milliseconds, and rounds down.
            let timer = set_timeout(ring, wait.as_secs_f64() * 1000.0);
            self.timer.set(Some(timer));
        }
    }
}

/// Something that is done in turns until it is dropped.
pub struct Pump(Rc<State>);

impl Pump {
    /// Calls `turn` soon, and then again after as long as it says, until it says
    /// nothing. It must not drop the pump.
    pub fn start(turn: impl FnMut() -> Option<Duration> + 'static) -> Pump {
        let state = Rc::new(State {
            turn: RefCell::new(Box::new(turn)),
            timer: Cell::new(None),
            ring: RefCell::new(None),
        });
        let ringing = Rc::downgrade(&state);
        let ring = Closure::new(move || {
            if let Some(state) = ringing.upgrade() {
                state.timer.set(None);
                let wait = (state.turn.borrow_mut())();
                state.plan(wait);
            }
        });
        *state.ring.borrow_mut() = Some(ring);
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
    }
}
