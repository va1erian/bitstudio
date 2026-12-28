//! A worker's side.

use crate::host::report;
use crate::message::Message;
use crate::pump::Pump;
use crate::wire;
use js_sys::Array;
use rivet_files::tree::{self, Change};
use serde::Serialize;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen::prelude::*;
use web_sys::{DedicatedWorkerGlobalScope, MessageEvent, MessagePort};

/// What a worker is there for.
pub trait Role {
    /// Hears what the page sent, in the form of [`wire`].
    ///
    /// # Errors
    ///
    /// When it cannot be read. The page is told.
    fn asked(&mut self, message: &[u8]) -> Result<(), String>;

    /// Works for a moment, and says after how long to go on, if there is more to do.
    fn turn(&mut self) -> Option<Duration>;

    /// The page wants no more of it.
    fn end(&mut self) {}
}

fn scope() -> DedicatedWorkerGlobalScope {
    js_sys::global().unchecked_into()
}

fn post(message: Message) {
    let (message, moved) = message.pack();
    if let Err(error) = scope().post_message_with_transfer(&message, &moved) {
        web_sys::console::error_1(&error);
    }
}

/// Tells the page of the files that were changed here.
fn tell_files() {
    let changes = tree::take_changes();
    if changes.is_empty() {
        return;
    }
    match wire::encode(&changes) {
        Ok(changes) => post(Message::Files(changes)),
        Err(problem) => report(&problem),
    }
}

/// Says something to the page, which has what was changed in the files by then.
pub fn say<T: Serialize>(message: &T) {
    tell_files();
    match wire::encode(message) {
        Ok(bytes) => post(Message::Said(bytes)),
        Err(problem) => report(&problem),
    }
}

/// Lets `role` answer the page from now on. `waiting` are the messages that came
/// before the program was there.
pub fn serve(role: Box<dyn Role>, waiting: &Array) {
    std::panic::set_hook(Box::new(|panic| {
        post(Message::Died(panic.to_string()));
    }));
    rivet_machine::audio::on_open(|port: MessagePort| post(Message::Speaker(port)));
    let role = Rc::new(RefCell::new(role));
    let turns = role.clone();
    let pump = Pump::start(move || {
        let wait = turns.borrow_mut().turn();
        tell_files();
        wait
    });
    let hear = move |event: MessageEvent| match Message::unpack(&event) {
        Some(Message::Files(changes)) => match wire::decode::<Vec<Change>>(&changes) {
            Ok(changes) => changes.into_iter().for_each(tree::apply),
            Err(problem) => post(Message::Died(problem)),
        },
        Some(Message::Said(message)) => {
            let heard = role.borrow_mut().asked(&message);
            if let Err(problem) = heard {
                post(Message::Died(problem));
            }
            pump.plan(Some(Duration::ZERO));
        }
        Some(Message::End) => {
            pump.plan(None);
            role.borrow_mut().end();
            tell_files();
            post(Message::End);
        }
        Some(Message::Speaker(_) | Message::Died(_)) | None => report("not for a worker"),
    };
    for event in waiting.iter() {
        hear(event.unchecked_into());
    }
    let hear = Closure::<dyn Fn(MessageEvent)>::new(hear);
    scope().set_onmessage(Some(hear.as_ref().unchecked_ref()));
    // It is there for as long as the worker is.
    hear.forget();
}
