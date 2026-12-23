//! What the window remembers, and building it.

use super::form::Form;
use super::layout::{Widgets, mount, target_command};
use super::msg::{Cmd, Msg};
use super::{chrome, documents::Tab, running::Running};
use crate::assets::{AssetEditors, EditorWindows};
use crate::jobs::{CheckResult, Checker};
use crate::model::complete::Index;
use crate::model::debounce::Debounce;
use crate::model::files::Node;
use crate::model::settings::{Settings, SettingsStore, ThemeChoice};
use crate::report::Report;
use rivet_project::{Problem, Project, Target};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;
use xui::backend::Result;
use xui::message::Key;
use xui::widget::FileDialog;
use xui::{Theme, Ui};

/// How long typing pauses before the project is checked.
const PAUSE: Duration = Duration::from_millis(300);
/// How often the pause is looked for.
const TICK_MS: u32 = 100;

/// What the window is started with.
pub struct Config {
    /// Where settings are kept.
    pub settings: SettingsStore,
    /// A project to open at once.
    pub open: Option<PathBuf>,
    /// The player program exported PC games are made of.
    pub player: Option<PathBuf>,
    /// Where new projects are suggested to go.
    pub projects_folder: PathBuf,
    /// The editors of pictures and maps.
    pub editors: Box<dyn AssetEditors>,
}

impl Config {
    /// What the `mdstudio` program uses: the user's settings and home folder
    /// and the player next to the program.
    pub fn user() -> Config {
        let home = ["USERPROFILE", "HOME"]
            .iter()
            .find_map(std::env::var_os)
            .map(PathBuf::from)
            .unwrap_or_default();
        let player = std::env::current_exe()
            .ok()
            .map(|exe| exe.with_file_name(rivet_project::player_name()));
        Config {
            settings: SettingsStore::user(),
            open: None,
            player,
            projects_folder: home.join("rivet-games"),
            editors: Box::new(EditorWindows::default()),
        }
    }
}

/// The application.
pub struct Studio {
    pub(super) widgets: Widgets,
    pub(super) ui: Ui<Msg>,
    pub(super) store: SettingsStore,
    pub(super) settings: Settings,
    pub(super) player: Option<PathBuf>,
    pub(super) projects_folder: PathBuf,
    pub(super) asset_editors: Box<dyn AssetEditors>,
    pub(super) open_dialog: FileDialog<Msg>,
    pub(super) project: Option<Project>,
    pub(super) entries: Vec<Node>,
    pub(super) collapsed: BTreeSet<String>,
    pub(super) selected: Option<String>,
    pub(super) tabs: Vec<Tab>,
    pub(super) next_tab: u64,
    pub(super) index: Rc<RefCell<Index>>,
    pub(super) checker: Checker,
    pub(super) generation: u64,
    pub(super) checked_generation: u64,
    pub(super) checks: u64,
    pub(super) debounce: Debounce,
    pub(super) problems: Vec<Problem>,
    pub(super) console: Vec<String>,
    /// Whether the explorer could not list every file.
    pub(super) truncated: bool,
    /// The text last searched for.
    pub(super) sought: String,
    pub(super) form: Option<Form>,
    pub(super) form_open: Rc<Cell<bool>>,
    pub(super) running: Running,
    pub(super) report: Report,
}

impl Studio {
    /// Creates the widgets in the window and the state behind them.
    ///
    /// # Errors
    ///
    /// When a widget cannot be created.
    pub fn build(ui: &Ui<Msg>, config: Config, report: Report) -> Result<Studio> {
        let mut store = config.settings;
        let (settings, problem) = store.load();
        match settings.theme {
            ThemeChoice::Light => ui.set_theme(Theme::light()),
            ThemeChoice::Dark => ui.set_theme(Theme::dark()),
            ThemeChoice::System => {}
        }
        let widgets = Widgets::default();
        mount(ui, &widgets)?;
        let open_dialog = FileDialog::open_file(ui, "Open a project (rivet.toml)")?
            .require_existing(true)
            .filter("Rivet project", &["toml"])
            .on_accept(|path| Some(Msg::Open(path)));

        let proxy = ui.proxy();
        let checker = Checker::new(move |result: CheckResult| {
            let _ = proxy.send(Msg::Checked(Box::new(result)));
        });
        let form_open = Rc::new(Cell::new(false));
        let asking = form_open.clone();
        ui.on_key(move |key, modifiers| {
            if asking.get() {
                // The last button cancels.
                return (key == Key::ESCAPE).then_some(Msg::FormButton(usize::MAX));
            }
            chrome::shortcut(key, modifiers).map(Msg::Do)
        });
        ui.on_close(|| Some(Msg::Do(Cmd::Exit)));
        ui.every(TICK_MS, Msg::Tick);

        let mut studio = Studio {
            widgets,
            ui: ui.clone(),
            store,
            settings,
            player: config.player,
            projects_folder: config.projects_folder,
            asset_editors: config.editors,
            open_dialog,
            project: None,
            entries: Vec::new(),
            collapsed: BTreeSet::new(),
            selected: None,
            tabs: Vec::new(),
            next_tab: 0,
            index: Rc::default(),
            checker,
            generation: 0,
            checked_generation: 0,
            checks: 0,
            debounce: Debounce::new(PAUSE),
            problems: Vec::new(),
            console: Vec::new(),
            truncated: false,
            sought: String::new(),
            form: None,
            form_open,
            running: Running::default(),
            report,
        };
        studio.show_form(false);
        studio.show_workbench(false);
        studio.show_tabs();
        studio.sync_menu(ui);
        if let Some(path) = config.open {
            ui.emit(Msg::Open(path));
        }
        // Said after the project has opened, so that the message stays on top.
        if let Some(problem) = problem {
            ui.emit(Msg::Notice(problem));
        }
        studio.publish();
        Ok(studio)
    }

    /// The machine chosen in the toolbar.
    pub(super) fn target(&self) -> Target {
        Target::from_id(&self.settings.target).unwrap_or(Target::Pc)
    }

    /// Takes up a target chosen with the arrow keys, which xui's combo box does
    /// not report.
    pub(super) fn adopt_target(&mut self) {
        let row = self.widgets.target.get().selected();
        if let Some(&shown) = Target::ALL.get(row).filter(|t| **t != self.target()) {
            self.choose_target(shown);
        }
    }

    pub(super) fn choose_target(&mut self, target: Target) {
        self.settings.target = target.id().to_owned();
        self.sync_menu(&self.ui.clone());
        self.keep_settings();
        self.request_check();
    }

    /// Shows the theme, the target and the sound setting in the menu and the
    /// toolbar.
    pub(super) fn sync_menu(&self, ui: &Ui<Msg>) {
        let menu = self.widgets.menu.get();
        let dark = ui.theme().is_dark;
        menu.set_checked(chrome::menu_id(Cmd::Light), !dark);
        menu.set_checked(chrome::menu_id(Cmd::Dark), dark);
        menu.set_checked(chrome::menu_id(Cmd::Sound), self.settings.sound);
        let target = self.target();
        for (index, other) in Target::ALL.into_iter().enumerate() {
            menu.set_checked(chrome::menu_id(target_command(index)), other == target);
            if other == target {
                self.widgets.target.get().select(index);
            }
        }
        self.widgets.status.get().set_text(3, target.title());
    }

    pub(super) fn keep_settings(&mut self) {
        if let Err(error) = self.store.save(&self.settings) {
            self.log(format!("cannot save the settings: {error}"));
        }
    }

    pub(super) fn publish(&self) {
        let mut state = self.report.borrow_mut();
        state.project = self.project.as_ref().map(|p| p.manifest.title.clone());
        state.files = self.entries.iter().map(|n| n.name.clone()).collect();
        state.tabs = self
            .tabs
            .iter()
            .map(|t| (t.document.name.clone(), t.document.dirty()))
            .collect();
        state.current = self.current_tab().map(|t| t.document.name.clone());
        state.problems = self.problems.iter().map(ToString::to_string).collect();
        state.checks = self.checks;
        state.checking = self.checked_generation != self.generation || self.debounce.pending();
        state.console.clone_from(&self.console);
        state.form = self.form.as_ref().map(|f| f.title.clone());
        state.building = self.running.building;
        state.frames = self.running.session.as_ref().map(|s| s.frames());
    }
}
