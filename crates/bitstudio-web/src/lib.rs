//! BitStudio as a web page: what `page/studio.js` and `page/worker.js` call.
//!
//! The page and each of its workers load this same program. The page puts the fonts and
//! files in and calls `start`, which returns at once; the browser calls whatever xui
//! waits for. A worker calls `serve` with its role.
#![cfg(target_arch = "wasm32")]

use bitstudio::model::settings::{Settings, SettingsStore};
use bitstudio::report::Report;
use bitstudio_page::{Host, archive};
use js_sys::{Array, Function};
use rivet_files::{fs, tree};
use std::path::{Path, PathBuf};
use wasm_bindgen::prelude::*;

/// Adds a font. This has to come before `start`.
#[wasm_bindgen]
pub fn font(bytes: Vec<u8>) {
    xui::xui_canvas::add_font(bytes);
}

/// Puts a file where it was stored, or a folder without `bytes`.
///
/// # Errors
///
/// When there is something else in its place.
#[wasm_bindgen]
pub fn put(path: &str, bytes: Option<Vec<u8>>) -> Result<(), JsError> {
    let path = Path::new(path);
    let Some(bytes) = bytes else {
        return Ok(fs::create_dir_all(path)?);
    };
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    Ok(fs::write(path, bytes)?)
}

/// Whether there is a file or folder at `path`.
#[wasm_bindgen]
pub fn has(path: &str) -> bool {
    rivet_files::exists(Path::new(path))
}

/// Takes all files that are there now for stored.
#[wasm_bindgen]
pub fn stored() {
    tree::take_changes();
}

/// Takes the changes that are not stored yet, before `start`: arrays of a path and what
/// it is now.
#[wasm_bindgen]
pub fn unstored() -> Array {
    bitstudio_page::unstored()
}

/// Unpacks the ZIP archive of an example into its folder, in place of an older version.
/// What was built of that one stays, with what its games have saved.
///
/// # Errors
///
/// When the archive is damaged. The older version stays then.
#[wasm_bindgen]
pub fn refresh(archive: &[u8], folder: &str) -> Result<(), JsError> {
    // This is not among what is stored.
    let (folder, fresh) = (Path::new(folder), Path::new("/unpacked"));
    if rivet_files::exists(fresh) {
        fs::remove_dir_all(fresh)?;
    }
    archive::unpack(archive, fresh).map_err(|problem| JsError::new(&problem))?;
    fs::create_dir_all(folder)?;
    for entry in fs::read_dir(folder)? {
        let path = folder.join(entry?.file_name());
        match path.ends_with("build") {
            true => {}
            false if rivet_files::is_folder(&path) => fs::remove_dir_all(&path)?,
            false => fs::remove_file(&path)?,
        }
    }
    for entry in fs::read_dir(fresh)? {
        let name = entry?.file_name();
        fs::rename(fresh.join(&name), folder.join(&name))?;
    }
    Ok(())
}

/// Lists `projects` as opened before if this is the first visit.
///
/// # Errors
///
/// When the settings cannot be written.
#[wasm_bindgen]
pub fn first(projects: Vec<String>) -> Result<(), JsError> {
    let store = SettingsStore::user();
    if store.is_new() {
        store.save(&Settings {
            recent: projects.into_iter().map(PathBuf::from).collect(),
            ..Settings::default()
        })?;
    }
    Ok(())
}

/// Opens the IDE in the page, with the project in the folder `open` if there is one.
/// `spawn`, `keep` and `speak` are those of [`Host`], and `died` is told of a crash.
///
/// # Errors
///
/// When the window cannot be made.
#[wasm_bindgen]
pub fn start(
    spawn: Function,
    keep: Function,
    speak: Function,
    died: Function,
    open: Option<String>,
) -> Result<(), JsError> {
    std::panic::set_hook(Box::new(move |panic| {
        let _ = died.call1(&JsValue::NULL, &panic.to_string().into());
    }));
    bitstudio_page::open(Host { spawn, keep, speak });
    let report = REPORT.with(Report::clone);
    let run = bitstudio::run_with(open.map(PathBuf::from), report);
    run.map_err(|error| JsError::new(&error.to_string()))
}

thread_local! {
    static REPORT: Report = Report::default();
}

/// What the window shows, as JSON: the page's tests see only pixels otherwise.
///
/// # Errors
///
/// Never, but JSON could have some.
#[wasm_bindgen]
pub fn report() -> Result<String, JsError> {
    Ok(REPORT.with(|report| serde_json::to_string(&*report.borrow()))?)
}

/// Makes a worker do what `role` says from now on. `waiting` are the messages that it
/// has got already.
///
/// # Errors
///
/// When there is no such role.
#[wasm_bindgen]
pub fn serve(role: &str, waiting: &Array) -> Result<(), JsError> {
    let role = bitstudio::role(role).ok_or_else(|| JsError::new("there is no such role"))?;
    bitstudio_page::serve(role, waiting);
    Ok(())
}
