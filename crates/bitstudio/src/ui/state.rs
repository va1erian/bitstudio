//! What the window remembers, and building it.

use super::clipboard::Clipboard;
use super::debugger::{Debugger, DebuggerMsg};
use super::form::Form;
use super::layout::{Widgets, mount, target_command};
use super::msg::{Cmd, Msg};
use super::pictures::Moving;
use super::sound::Listening;
use super::tab::Tab;
use super::{chrome, guide, running::Running};
use crate::assets::{AssetEditors, EditorWindows};
use crate::jobs::{self, CheckRequest, Worker};
use crate::model::breakpoints::Breakpoints;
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
use xui::widget::HasText;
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
    /// The folder with the players that exported games are made of.
    pub players: Option<PathBuf>,
    /// Where new projects are suggested to go.
    pub projects_folder: PathBuf,
    /// The editors of pictures and maps.
    pub editors: Box<dyn AssetEditors>,
    /// Where notes are copied to.
    pub clipboard: Clipboard,
}

impl Config {
    /// What the `bitstudio` program uses: the user's settings and home folder
    /// and the players next to the program.
    pub fn user() -> Config {
        let home = ["USERPROFILE", "HOME"]
            .iter()
            .find_map(std::env::var_os)
            .map(PathBuf::from)
            .unwrap_or_default();
        let players = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(PathBuf::from));
        Config {
            settings: SettingsStore::user(),
            open: None,
            players,
            projects_folder: home.join("rivet-games"),
            editors: Box::new(EditorWindows::default()),
            clipboard: Clipboard::System,
        }
    }
}

/// The application.
pub struct Studio {
    pub(super) widgets: Widgets,
    pub(super) ui: Ui<Msg>,
    pub(super) store: SettingsStore,
    pub(super) settings: Settings,
    pub(super) players: Option<PathBuf>,
    pub(super) projects_folder: PathBuf,
    pub(super) asset_editors: Box<dyn AssetEditors>,
    pub(super) clipboard: Clipboard,
    pub(super) open_dialog: FileDialog<Msg>,
    pub(super) project: Option<Project>,
    pub(super) entries: Vec<Node>,
    pub(super) collapsed: BTreeSet<String>,
    pub(super) selected: Option<String>,
    pub(super) tabs: Vec<Tab>,
    pub(super) next_tab: u64,
    /// Pictures on their way between a tab and a window.
    pub(super) moving: Moving,
    pub(super) index: Rc<RefCell<Index>>,
    pub(super) checker: Worker<CheckRequest>,
    pub(super) measurer: Worker<CheckRequest>,
    pub(super) generation: u64,
    pub(super) checked_generation: u64,
    pub(super) checks: u64,
    pub(super) debounce: Debounce,
    pub(super) problems: Vec<Problem>,
    /// Where the program is to stop.
    pub(super) breakpoints: Breakpoints,
    /// The rows of the memory page.
    pub(super) memory: Vec<[String; 4]>,
    pub(super) console: Vec<String>,
    /// Whether the explorer could not list every file.
    pub(super) truncated: bool,
    /// The text last searched for.
    pub(super) sought: String,
    pub(super) form: Option<Form>,
    pub(super) form_open: Rc<Cell<bool>>,
    /// Where the guide was left, and its window.
    pub(super) guide: guide::Guide,
    pub(super) running: Running,
    pub(super) listening: Listening,
    pub(super) debugger: Debugger,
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
        let checker = Worker::new(move |request| {
            let _ = proxy.send(Msg::Checked(Box::new(jobs::check(&request))));
        });
        let proxy = ui.proxy();
        let measurer = Worker::new(move |request| {
            let _ = proxy.send(Msg::Measured(jobs::measure(&request)));
        });
        let form_open = Rc::new(Cell::new(false));
        let asking = form_open.clone();
        ui.on_key(move |key, modifiers| {
            if asking.get() {
                // The last button cancels.
                return (key == Key::ESCAPE).then_some(Msg::FormButton(usize::MAX));
            }
            // Edits have no message of their own for Return.
            if key == Key::RETURN && !modifiers.ctrl && !modifiers.alt {
                return Some(Msg::Debugger(DebuggerMsg::Enter));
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
            players: config.players,
            projects_folder: config.projects_folder,
            asset_editors: config.editors,
            clipboard: config.clipboard,
            open_dialog,
            project: None,
            entries: Vec::new(),
            collapsed: BTreeSet::new(),
            selected: None,
            tabs: Vec::new(),
            next_tab: 0,
            moving: Moving::default(),
            index: Rc::default(),
            checker,
            measurer,
            generation: 0,
            checked_generation: 0,
            checks: 0,
            debounce: Debounce::new(PAUSE),
            problems: Vec::new(),
            breakpoints: Breakpoints::default(),
            memory: Vec::new(),
            console: Vec::new(),
            truncated: false,
            sought: String::new(),
            form: None,
            form_open,
            guide: guide::Guide::default(),
            running: Running::default(),
            listening: Listening::new(Target::Pc),
            debugger: Debugger::default(),
            report,
        };
        studio.listening = Listening::new(studio.target());
        studio.show_form(false);
        studio.show_workbench(false);
        studio.show_tabs();
        studio.restore_panels();
        studio.sync_menu(ui);
        studio.draw_debugger();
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

    pub(super) fn choose_target(&mut self, target: Target) {
        self.settings.target = target.id().to_owned();
        self.sync_menu(&self.ui.clone());
        self.hear(target);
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
            .map(|t| (t.name().to_owned(), t.dirty()))
            .collect();
        state.current = self.current_tab().map(|t| t.name().to_owned());
        state.caret = self.current_editor().map(|editor| {
            let (line, column) = editor.get().caret_line_col();
            (line + 1, column + 1)
        });
        state.guide = self.guide_shown();
        state.guide_detached = self.guide_detached();
        state.panels = self.open_panels();
        state.problems = self.problems.iter().map(ToString::to_string).collect();
        state.breakpoints = self.breakpoints.iter().map(|b| b.to_string()).collect();
        state.memory.clone_from(&self.memory);
        state.checks = self.checks;
        state.debugger = self.debug_report();
        state.game_status = self.widgets.game_status.get().text();
        state.status = self.widgets.status.get().text(0).unwrap_or_default();
        state.pause_button = self.widgets.pause.get().text();
        state.form_error = self.form.as_ref().and_then(|f| f.error.clone());
        state.checking = self.checked_generation != self.generation || self.debounce.pending();
        state.console.clone_from(&self.console);
        state.form = self.form.as_ref().map(|f| f.title.clone());
        state.building = self.running.building;
        state.pieces = self.shown_pieces();
        state.sound = self.shown_sound();
        state.remark = self.sound_remark();
        state.playing = self.listening.state();
        state.frames = self.running.session.as_ref().map(|s| s.frames());
    }
}
