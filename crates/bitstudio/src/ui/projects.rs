//! Opening, creating and closing projects, and what the forms do.

use super::form::{Form, Input, Pending, Purpose};
use super::msg::Msg;
use super::state::Studio;
use crate::model::{files, new_files};
use bitstudio_sound::Book;
use rivet_project::{Project, TEMPLATES};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use xui::Ui;

/// Hands a folder or a web address to the program the desktop has for it.
pub(super) fn open_outside(what: impl AsRef<OsStr>) -> Result<(), String> {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let started = std::process::Command::new(program).arg(what).spawn();
    started.map_err(|error| format!("cannot start {program}: {error}"))?;
    Ok(())
}

impl Studio {
    /// Opens a project, asking about unsaved changes first.
    pub(super) fn ask_to_open(&mut self, path: PathBuf, ui: &Ui<Msg>) {
        if self.editors_hold_changes() {
            return;
        }
        if self.any_dirty() {
            let question = "Some files have unsaved changes.";
            self.ask_unsaved(question, Pending::Open(path), ui);
        } else {
            self.open_project(&path, ui);
        }
    }

    /// Whether a picture or map editor still has to be answered.
    fn editors_hold_changes(&mut self) -> bool {
        let holding = self.asset_editors.close_unsaved();
        if holding {
            self.say("Answer the picture and map editors first");
        }
        holding
    }

    pub(super) fn ask_to_close_project(&mut self, ui: &Ui<Msg>) {
        if self.editors_hold_changes() {
            return;
        }
        if self.any_dirty() {
            let question = "Some files have unsaved changes.";
            self.ask_unsaved(question, Pending::CloseProject, ui);
        } else {
            self.close_project();
        }
    }

    pub(super) fn ask_to_exit(&mut self, ui: &Ui<Msg>) {
        if self.editors_hold_changes() {
            return;
        }
        if self.any_dirty() {
            let question = "Some files have unsaved changes.";
            self.ask_unsaved(question, Pending::Exit, ui);
        } else {
            self.stop_game();
            ui.quit();
        }
    }

    fn open_project(&mut self, path: &Path, ui: &Ui<Msg>) {
        let project = match Project::open(path) {
            Ok(project) => project,
            Err(problem) => {
                let text = problem.to_string();
                self.open_form(Form::message("Cannot open the project", &text), ui);
                return;
            }
        };
        self.close_project();
        let root = std::path::absolute(project.root()).unwrap_or_else(|_| project.root().into());
        self.say(&format!("{}: {}", project.manifest.title, root.display()));
        ui.set_window_title(&format!("{} - BitStudio", project.manifest.title));
        self.project = Some(project);
        self.show_target();
        self.settings.remember(&root);
        self.keep_settings();
        self.refresh_tree();
        self.show_workbench(true);
        let main = "src/main.rv";
        if rivet_files::is_file(&root.join(main)) {
            self.open_text(main);
        }
        self.request_check();
    }

    pub(super) fn close_project(&mut self) {
        self.stop_game();
        self.widgets.game.get().clear();
        self.project = None;
        self.show_target();
        self.close_all_tabs();
        self.breakpoints.clear();
        self.forget_debugging();
        self.set_book(Book::default());
        self.selected = None;
        self.collapsed.clear();
        self.refresh_tree();
        self.set_problems(Vec::new());
        self.show_memory(Vec::new());
        self.console.clear();
        self.show_console();
        self.ui.set_window_title("BitStudio");
        self.say("");
        self.show_workbench(false);
        self.request_check();
    }

    pub(super) fn show_workbench(&mut self, open: bool) {
        self.ui.set_visible(self.widgets.workbench.get().id(), open);
        self.ui.set_visible(self.widgets.start.get().id(), !open);
        if !open {
            let recent: Vec<String> = self
                .settings
                .recent
                .iter()
                .map(|p| p.display().to_string())
                .collect();
            let recent: Vec<&str> = recent.iter().map(String::as_str).collect();
            let list = self.widgets.recent.get();
            list.set_items(&recent);
            list.select(None);
        }
    }

    /// Takes over the manifest after it was edited as text.
    pub(super) fn reload_manifest(&mut self) {
        let Some(root) = self.project.as_ref().map(|p| p.root().to_owned()) else {
            return;
        };
        match Project::open(&root) {
            Ok(project) => {
                self.project = Some(project);
                self.show_target();
            }
            Err(problem) => self.log(problem.to_string()),
        }
    }

    pub(super) fn open_folder(&mut self, ui: &Ui<Msg>) {
        let Some(project) = &self.project else {
            return;
        };
        let folder = std::path::absolute(project.root()).unwrap_or_default();
        if let Err(text) = open_outside(folder) {
            self.open_form(Form::message("Open folder", &text), ui);
        }
    }

    pub(super) fn open_form(&mut self, form: Form, ui: &Ui<Msg>) {
        self.form = Some(form);
        // Raised before its content is made: later nodes are drawn on top,
        // and editors opened since the window was built are later ones.
        self.show_form(true);
        self.build_form(ui);
        self.ui.invalidate_layout();
    }

    fn build_form(&mut self, ui: &Ui<Msg>) {
        let Some(form) = &self.form else {
            return;
        };
        let card = self.widgets.form.get();
        let built = form.layout(ui).and_then(|layout| card.set_layout(layout));
        if let Err(error) = built {
            self.form = None;
            self.log(format!("cannot show the dialog: {error}"));
        }
    }

    pub(super) fn show_form(&mut self, show: bool) {
        let was_open = self.form_open.replace(show);
        let scrim = self.widgets.scrim.get().0.id();
        let card = self.widgets.form.get().id();
        self.ui.set_visible(scrim, show);
        self.ui.set_visible(card, show);
        if show {
            self.raise_form();
            // Keys must not reach the editor or the game behind the form.
            self.ui.focus(card);
        } else if was_open {
            self.focus_editor();
        }
        self.ui.invalidate_layout();
    }

    /// Puts an open form above everything made since.
    pub(super) fn raise_form(&self) {
        if self.form_open.get() {
            // Floating panels go back above anything new in the area when it is
            // laid out, so that has to happen before the form is raised.
            self.ui.relayout();
            self.ui.raise(self.widgets.scrim.get().0.id());
            self.ui.raise(self.widgets.form.get().id());
        }
    }

    pub(super) fn field_text(&mut self, field: usize, value: String) {
        if let Some((_, Input::Text(text))) =
            self.form.as_mut().and_then(|f| f.fields.get_mut(field))
        {
            *text = value;
        }
    }

    pub(super) fn field_choice(&mut self, field: usize, choice: usize) {
        if let Some(form) = &mut self.form {
            form.choose(field, choice);
        }
    }

    pub(super) fn form_button(&mut self, button: usize, ui: &Ui<Msg>) {
        let Some(mut form) = self.form.take() else {
            return;
        };
        let cancel = form.buttons.len() > 1 && button >= form.buttons.len() - 1;
        self.show_form(false);
        if cancel {
            return;
        }
        if let Purpose::Conflict(name) = &form.purpose {
            self.settle_conflict(name, button == 1, ui);
            return;
        }
        if let Purpose::Unsaved(then) = &form.purpose {
            let discard = button == 1;
            if discard || self.save_before(then, ui) {
                self.carry_on(then.as_ref().clone(), ui);
            }
            return;
        }
        if let Err(problem) = self.accept(&form, ui) {
            // Ask again, keeping what was typed.
            form.error = Some(problem);
            self.open_form(form, ui);
        }
    }

    fn carry_on(&mut self, then: Pending, ui: &Ui<Msg>) {
        // The question did not hold up the editors' windows.
        if !matches!(then, Pending::CloseTab(_)) && self.editors_hold_changes() {
            return;
        }
        match then {
            Pending::CloseTab(name) => {
                if let Some(index) = self.tabs.iter().position(|t| t.name() == name) {
                    self.close_tab(index);
                }
            }
            Pending::Open(path) => self.open_project(&path, ui),
            Pending::CloseProject => self.close_project(),
            Pending::Exit => {
                self.stop_game();
                ui.quit();
            }
        }
    }

    fn accept(&mut self, form: &Form, ui: &Ui<Msg>) -> Result<(), String> {
        let root = self.project.as_ref().map(|p| p.root().to_owned());
        let root = root.as_deref();
        match &form.purpose {
            Purpose::Message | Purpose::Unsaved(_) | Purpose::Conflict(_) => Ok(()),
            Purpose::NewProject => self.create_project(form, ui),
            Purpose::Settings => self.write_settings(form),
            Purpose::Find => {
                self.sought = form.value(0).to_owned();
                if !self.sought.is_empty() {
                    self.find_next(ui);
                }
                Ok(())
            }
            Purpose::Emulators => self.write_emulators(form),
            Purpose::Rename(from) => self.rename(from, form.value(0)),
            Purpose::RenameSound(item) => self.rename_sound(item, form.value(0)),
            Purpose::LayOut(place) => self.lay_out(place, form),
            Purpose::Delete(name) => self.delete(name),
            Purpose::BreakpointCondition(file, line) => {
                self.set_condition(file, *line, form.value(0))
            }
            Purpose::NewFile => {
                let Some(root) = root else { return Ok(()) };
                let name = files::clean_name(form.value(0))?;
                files::create(root, &name, b"")?;
                self.created(&name, ui);
                Ok(())
            }
            Purpose::NewLevel => {
                let Some(root) = root else { return Ok(()) };
                let name = files::clean_name(form.value(0))?;
                new_files::level(root, &name)?;
                self.created(&name, ui);
                Ok(())
            }
            Purpose::NewPicture | Purpose::NewMap => {
                let Some(root) = root else { return Ok(()) };
                let name = files::clean_name(form.value(0))?;
                let number = |field: usize| {
                    let value = form.value(field).trim();
                    value
                        .parse::<u32>()
                        .map_err(|_| format!("`{value}` is not a number"))
                };
                let (width, height) = (number(1)?, number(2)?);
                if form.purpose == Purpose::NewPicture {
                    new_files::picture(root, &name, width, height)?;
                } else {
                    let tiles = if form.chosen(3) == 0 {
                        ""
                    } else {
                        form.value(3)
                    };
                    new_files::map(root, &name, width, height, tiles)?;
                }
                self.created(&name, ui);
                Ok(())
            }
        }
    }

    fn created(&mut self, name: &str, ui: &Ui<Msg>) {
        self.refresh_tree();
        self.select_name(name);
        self.open_file(name, ui);
        self.request_check();
    }

    pub(super) fn new_project_form(&mut self, ui: &Ui<Msg>) {
        let folder = self.projects_folder.join("my-game").display().to_string();
        let templates = TEMPLATES
            .iter()
            .map(|t| format!("{}: {}", t.title, t.about))
            .collect();
        let form = Form::new("New project", "Create", Purpose::NewProject)
            .text("Folder", &folder)
            .text("Title", "My game")
            .choice("Template", templates, 0);
        self.open_form(form, ui);
    }

    fn create_project(&mut self, form: &Form, ui: &Ui<Msg>) -> Result<(), String> {
        let folder = form.value(0).trim();
        if folder.is_empty() {
            return Err("name a folder for the project".into());
        }
        let folder = PathBuf::from(folder);
        let template = TEMPLATES.get(form.chosen(2)).unwrap_or(&TEMPLATES[0]);
        template
            .create(&folder, form.value(1).trim())
            .map_err(|e| e.to_string())?;
        self.ask_to_open(folder, ui);
        Ok(())
    }
}
