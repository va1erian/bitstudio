//! What a page has in place of the desktop: downloads, uploads and links.

use js_sys::{Array, Uint8Array};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use web_sys::{Blob, BlobPropertyBag, File, HtmlAnchorElement, HtmlInputElement, Url};

fn document() -> Result<web_sys::Document, String> {
    let document = web_sys::window().and_then(|window| window.document());
    document.ok_or_else(|| "there is no page".into())
}

fn text(error: JsValue) -> String {
    format!("{error:?}")
}

/// Has the browser download `bytes` as the file `name`.
///
/// # Errors
///
/// When the browser refuses.
pub fn download(name: &str, bytes: &[u8]) -> Result<(), String> {
    let kind = BlobPropertyBag::new();
    // Any other would have some browsers change the name or show the file.
    kind.set_type("application/octet-stream");
    let parts = Array::of1(&Uint8Array::from(bytes));
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &kind).map_err(text)?;
    let address = Url::create_object_url_with_blob(&blob).map_err(text)?;
    let link = document()?.create_element("a").map_err(text)?;
    let link: HtmlAnchorElement = link.unchecked_into();
    link.set_href(&address);
    link.set_download(name);
    link.click();
    // The browser still reads it for a while.
    let done = Closure::once_into_js(move || Url::revoke_object_url(&address));
    let window = web_sys::window().ok_or("there is no page")?;
    let done = done.unchecked_ref();
    let planned = window.set_timeout_with_callback_and_timeout_and_arguments_0(done, 60_000);
    planned.map(drop).map_err(text)
}

/// Opens a web address in a tab of its own.
///
/// # Errors
///
/// When the browser refuses.
pub fn visit(address: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or("there is no page")?;
    let opened = window.open_with_url_and_target_and_features(address, "_blank", "noopener");
    opened.map(drop).map_err(text)
}

/// Says whether something would be lost now, or `None` once nothing more can be.
type Unsaved = Box<dyn Fn() -> Option<bool>>;

thread_local! {
    static UNSAVED: RefCell<Vec<Unsaved>> = const { RefCell::new(Vec::new()) };
}

/// Has the browser ask before the page is left when `unsaved` says that something would
/// be lost. It is asked at that moment, and no more after it has said `None`.
pub fn guard(unsaved: impl Fn() -> Option<bool> + 'static) {
    thread_local! {
        static ASK: Closure<dyn Fn(web_sys::Event)> = Closure::new(|event: web_sys::Event| {
            if lost() {
                event.prevent_default();
            }
        });
    }
    UNSAVED.with_borrow_mut(|all| {
        all.retain(|unsaved| unsaved().is_some());
        all.push(Box::new(unsaved));
    });
    if let Some(window) = web_sys::window() {
        ASK.with(|ask| window.set_onbeforeunload(Some(ask.as_ref().unchecked_ref())));
    }
}

fn lost() -> bool {
    UNSAVED.with_borrow(|all| all.iter().any(|unsaved| unsaved() == Some(true)))
}

/// A field for a file, and what is called when it is filled in.
type Field = (HtmlInputElement, Closure<dyn FnMut()>);

thread_local! {
    /// What asks for a file: only the newest may be answered.
    static ASKING: RefCell<Option<Field>> = const { RefCell::new(None) };
}

/// Lets the user choose a file whose name ends as in `accept`, and gives `chosen` its
/// name and contents. It is not called if they choose none.
///
/// # Errors
///
/// When the browser refuses.
pub fn choose(accept: &str, chosen: impl Fn(String, Vec<u8>) + 'static) -> Result<(), String> {
    let input = document()?.create_element("input").map_err(text)?;
    let input: HtmlInputElement = input.unchecked_into();
    input.set_type("file");
    input.set_accept(accept);
    let from = input.clone();
    let mut chosen = Some(chosen);
    let change = Closure::<dyn FnMut()>::new(move || {
        let file = from.files().and_then(|files| files.get(0));
        if let (Some(file), Some(chosen)) = (file, chosen.take()) {
            read(&file, chosen);
        }
    });
    input.set_onchange(Some(change.as_ref().unchecked_ref()));
    input.click();
    ASKING.set(Some((input, change)));
    Ok(())
}

fn read(file: &File, chosen: impl Fn(String, Vec<u8>) + 'static) {
    let name = file.name();
    let contents = Closure::once_into_js(move |buffer: JsValue| {
        chosen(name, Uint8Array::new(&buffer).to_vec());
    });
    let refused = Closure::once_into_js(|why: JsValue| web_sys::console::error_1(&why));
    let reading: js_sys::Promise = file.array_buffer().unchecked_into();
    let then: js_sys::Function = js_sys::Reflect::get(&reading, &"then".into())
        .map(JsCast::unchecked_into)
        .unwrap_or_default();
    let _ = then.call2(&reading, &contents, &refused);
}
