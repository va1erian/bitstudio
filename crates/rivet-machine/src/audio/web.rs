//! The speakers of a web page.
//!
//! Sound is played by an `AudioWorklet`, `page/sound.js` of `rivet-web`. Only the page
//! can start one, so that whoever opens an [`Audio`], maybe in a worker, makes a pair of
//! ports and hands one to the page. What is written into the other goes straight to the
//! browser's audio thread, however busy the page is.

use super::{USUAL, samples};
use js_sys::{Array, Float32Array, Object, Reflect};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen::prelude::*;
use web_sys::{MessageChannel, MessageEvent, MessagePort};

thread_local! {
    static OPEN: RefCell<Option<fn(MessagePort)>> = const { RefCell::new(None) };
}

/// Has `open` hand the port of each [`Audio`] to the page. Without this there is no
/// sound.
pub fn on_open(open: fn(MessagePort)) {
    OPEN.set(Some(open));
}

/// A way to the speakers. They fall silent when this is dropped.
pub struct Audio {
    port: MessagePort,
    missing: Rc<Cell<usize>>,
    _heard: Closure<dyn Fn(MessageEvent)>,
}

impl Audio {
    /// Asks for the speakers, or returns `None` when nothing can hand them out.
    pub fn open() -> Option<Audio> {
        Audio::with_queue(USUAL)
    }

    /// The same, with so much sound waiting to be played. Less is heard sooner, but the
    /// queue runs dry when a turn of the page or worker takes longer;
    /// [`Audio::missing`] tells.
    pub fn with_queue(length: Duration) -> Option<Audio> {
        let open = OPEN.with_borrow(|open| *open)?;
        let channel = MessageChannel::new().ok()?;
        let missing = Rc::new(Cell::new(0));
        let told = missing.clone();
        let heard = Closure::<dyn Fn(MessageEvent)>::new(move |event: MessageEvent| {
            told.set(event.data().as_f64().unwrap_or(0.0) as usize);
        });
        let port = channel.port1();
        port.set_onmessage(Some(heard.as_ref().unchecked_ref()));
        open(channel.port2());
        let audio = Audio {
            port,
            missing,
            _heard: heard,
        };
        audio.set_queue(length);
        Some(audio)
    }

    /// Lets so much sound wait from now on.
    pub fn set_queue(&self, length: Duration) {
        self.tell("target", samples(length).max(1) as f64);
    }

    /// The samples that the speakers wanted while the queue was empty.
    pub fn missing(&self) -> usize {
        self.missing.get()
    }

    /// Queues samples for playing; never waits.
    pub fn push(&self, samples: &[[f32; 2]]) {
        let block = Float32Array::from(samples.as_flattened());
        let moved = Array::of1(&block.buffer());
        // A port only refuses what cannot be copied.
        let _ = self.port.post_message_with_transferable(&block, &moved);
    }

    fn tell(&self, what: &str, value: f64) {
        let message = Object::new();
        let set = Reflect::set(&message, &what.into(), &value.into());
        if set.is_ok() {
            let _ = self.port.post_message(&message);
        }
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.tell("end", 1.0);
        self.port.set_onmessage(None);
    }
}
