//! BitStudio, the IDE for the Rivet game language.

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
    run_with(open, report::Report::default())
}

/// The same, telling in `report` what the window shows.
///
/// # Errors
///
/// When the window or a widget cannot be created.
pub fn run_with(open: Option<PathBuf>, report: report::Report) -> xui::backend::Result<()> {
    #[cfg(target_arch = "wasm32")]
    {
        let shown = report.clone();
        bitstudio_page::guard(move || {
            Some(shown.borrow().tabs.iter().any(|(_, unsaved)| *unsaved))
        });
    }
    let mut config = Config::user();
    config.open = open;
    on_the_gpu(xui::app("BitStudio"))
        .size(1440, 900)
        .run(move |ui| Studio::build(ui, config, report))
}

/// Draws with Direct2D. xui's own choice is its software renderer, which
/// cannot enlarge a game to a maximized 4K window 60 times a second.
#[cfg(windows)]
fn on_the_gpu(app: xui::Launch) -> xui::Launch {
    // A backend chosen here would override the headless one of `XUI_SNAPSHOT`.
    if xui::xui_canvas::snapshot::Gallery::from_env().offscreen() {
        return app;
    }
    app.backend(std::rc::Rc::new(xui_d2d::D2dBackend::new()))
}

/// xui draws on the GPU only on Windows.
#[cfg(not(windows))]
fn on_the_gpu(app: xui::Launch) -> xui::Launch {
    app
}

/// What a web worker does that is started in the role `name`, if there is one.
#[cfg(target_arch = "wasm32")]
pub fn role(name: &str) -> Option<Box<dyn bitstudio_page::Role>> {
    jobs::role(name)
        .or_else(|| game::role(name))
        .or_else(|| (name == bitstudio_sound::ROLE).then(bitstudio_sound::role))
}
