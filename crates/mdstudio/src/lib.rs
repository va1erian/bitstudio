//! MD Studio, the IDE for the Rivet game language.

pub mod assets;
pub mod game;
pub mod jobs;
pub mod model;
pub mod report;
#[doc(hidden)]
pub mod testing;
pub mod ui;

use std::path::PathBuf;
use ui::{Config, Studio};

/// Opens the window and runs until it is closed.
///
/// xui's `XUI_SNAPSHOT` (render light and dark pictures and exit) and
/// `XUI_DEMO_AUTOCLOSE_MS` (quit after that long) work here.
///
/// # Errors
///
/// When the window or a widget cannot be created.
pub fn run(open: Option<PathBuf>) -> xui::backend::Result<()> {
    let mut config = Config::user();
    config.open = open;
    xui::app("MD Studio")
        .size(1440, 900)
        .run(move |ui| Studio::build(ui, config, report::Report::default()))
}
