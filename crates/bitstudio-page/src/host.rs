//! The page's side of all workers: starting them, and handing the changes of the files
//! around.

use crate::message::Message;
use crate::wire;
use js_sys::{Array, Function, Uint8Array};
use rivet_files::tree::{self, Change};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use web_sys::MessagePort;

/// What the page's script does for the program.
pub struct Host {
    /// Starts a worker that loads the program and calls [`serve`](crate::serve) for the
    /// role it is given, and returns it.
    pub spawn: Function,
    /// Stores changes in their order. Each is an array of a path and what it is now:
    /// its bytes, `null` for a folder, `undefined` for nothing.
    pub keep: Function,
    /// Plays what comes through a port.
    pub speak: Function,
}

struct Page {
    host: Host,
    running: Vec<(u64, web_sys::Worker)>,
    started: u64,
    /// Tells of changes.
    sync: Closure<dyn Fn()>,
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = queueMicrotask)]
    fn queue_microtask(work: &Function);
}

thread_local! {
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
}

/// Makes this the page that all workers belong to, and stores what has changed in the
/// files so far.
pub fn open(host: Host) {
    rivet_machine::audio::on_open(speaker);
    PAGE.set(Some(Page {
        host,
        running: Vec::new(),
        started: 0,
        sync: Closure::new(sync),
    }));
    sync();
    tree::on_change(|| {
        PAGE.with_borrow(|page| {
            if let Some(page) = page {
                // As soon as the browser has back what called the program, and before
                // it does anything else: a page can be closed right after saving.
                queue_microtask(page.sync.as_ref().unchecked_ref());
            }
        });
    });
}

/// Tells of what has changed in the files of the page.
pub(crate) fn sync() {
    let changes = tree::take_changes();
    if !changes.is_empty() {
        share(&changes, None);
    }
}

/// Takes what the worker numbered `from` has changed.
pub(crate) fn changed(from: u64, changes: &[u8]) {
    match wire::decode::<Vec<Change>>(changes) {
        Ok(changes) => {
            changes.iter().cloned().for_each(tree::apply);
            share(&changes, Some(from));
        }
        Err(problem) => report(&format!("changed files: {problem}")),
    }
}

fn share(changes: &[Change], from: Option<u64>) {
    PAGE.with_borrow(|page| {
        let Some(page) = page else {
            return;
        };
        note(page.host.keep.call1(&JsValue::NULL, &tell(changes)));
        for (id, worker) in &page.running {
            if Some(*id) != from {
                send_files(worker, changes);
            }
        }
    });
}

/// Changes as [`Host::keep`] takes them.
fn tell(changes: &[Change]) -> Array {
    let one = |change: &Change| {
        let (path, now) = match change {
            Change::File(path, bytes) => (path, Uint8Array::from(&bytes[..]).into()),
            Change::Folder(path) => (path, JsValue::NULL),
            Change::Gone(path) => (path, JsValue::UNDEFINED),
        };
        Array::of2(&path.into(), &now)
    };
    changes.iter().map(one).collect()
}

/// Takes what has changed in the files before the page is open, as [`Host::keep`] would.
pub fn unstored() -> Array {
    tell(&tree::take_changes())
}

fn send_files(worker: &web_sys::Worker, changes: &[Change]) {
    match wire::encode(&changes) {
        Ok(changes) => post(worker, Message::Files(changes)),
        Err(problem) => report(&problem),
    }
}

/// Starts a worker, which has all files, and returns its number.
pub(crate) fn start(role: &str) -> Result<(u64, web_sys::Worker), String> {
    sync();
    PAGE.with_borrow_mut(|page| {
        let page = page.as_mut().ok_or("there is no page")?;
        let made = page.host.spawn.call1(&JsValue::NULL, &role.into());
        let made = made.map_err(|error| format!("{error:?}"))?;
        let worker: web_sys::Worker = made.dyn_into().map_err(|_| "it is no worker")?;
        send_files(&worker, &tree::everything());
        page.started += 1;
        page.running.push((page.started, worker.clone()));
        Ok((page.started, worker))
    })
}

/// Stops a worker at once.
pub(crate) fn stop(id: u64) {
    PAGE.with_borrow_mut(|page| {
        let Some(page) = page else {
            return;
        };
        if let Some(at) = page.running.iter().position(|(other, _)| *other == id) {
            page.running.swap_remove(at).1.terminate();
        }
    });
}

pub(crate) fn post(worker: &web_sys::Worker, message: Message) {
    let (message, moved) = message.pack();
    note(worker.post_message_with_transfer(&message, &moved));
}

/// Has the page play what comes through `port`.
pub(crate) fn speaker(port: MessagePort) {
    PAGE.with_borrow(|page| {
        if let Some(page) = page {
            note(page.host.speak.call1(&JsValue::NULL, &port));
        }
    });
}

fn note<T>(result: Result<T, JsValue>) {
    if let Err(error) = result {
        web_sys::console::error_1(&error);
    }
}

pub(crate) fn report(problem: &str) {
    web_sys::console::error_1(&problem.into());
}
