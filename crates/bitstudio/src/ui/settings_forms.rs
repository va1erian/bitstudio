//! The project's settings and the external emulators.

use super::form::{Form, Purpose};
use super::msg::Msg;
use super::state::Studio;
use crate::model::command;
use rivet_project::{Manifest, Target};

/// The machines whose programs other emulators can open.
const CONSOLES: [Target; 4] = [
    Target::MegaDrive,
    Target::Snes,
    Target::Ps1,
    Target::Nintendo64,
];
use xui::Ui;

impl Studio {
    pub(super) fn settings_form(&mut self, ui: &Ui<Msg>) {
        let manifest_edited = self
            .tabs
            .iter()
            .any(|t| t.name() == rivet_project::MANIFEST && t.dirty());
        if manifest_edited {
            let text = "rivet.toml has unsaved changes. Save or close its tab first.";
            self.open_form(Form::message("Project settings", text), ui);
            return;
        }
        self.reload_manifest();
        let Some(project) = &self.project else {
            return;
        };
        let manifest = &project.manifest;
        let form = Form::new("Project settings", "Save", Purpose::Settings)
            .text("Title", &manifest.title)
            .text("Author", &manifest.author)
            .text(
                "Entities that can exist at once",
                &manifest.entities.to_string(),
            );
        self.open_form(form, ui);
    }

    pub(super) fn write_settings(&mut self, form: &Form) -> Result<(), String> {
        let Some(project) = &mut self.project else {
            return Ok(());
        };
        let entities = form.value(2).trim();
        let manifest = Manifest {
            title: form.value(0).trim().to_owned(),
            author: form.value(1).trim().to_owned(),
            entities: entities
                .parse()
                .map_err(|_| format!("`{entities}` is not a number of entities"))?,
            // The form has no fields for the rest.
            ..project.manifest.clone()
        };
        Manifest::parse(&manifest.to_text())?;
        let old = std::mem::replace(&mut project.manifest, manifest);
        if let Err(error) = project.save_manifest() {
            project.manifest = old;
            return Err(format!("cannot write the manifest: {error}"));
        }
        self.request_check();
        Ok(())
    }

    pub(super) fn emulators_form(&mut self, ui: &Ui<Msg>) {
        let mut form = Form::new("External emulators", "Save", Purpose::Emulators).note(
            "The command line that opens a ROM. {rom} stands for the file; without it the \
             file is the last argument. Quote paths that have spaces.",
        );
        for target in CONSOLES {
            let line = self.settings.emulators.get(target.id());
            form = form.text(target.title(), line.map_or("", String::as_str));
        }
        self.open_form(form, ui);
    }

    pub(super) fn write_emulators(&mut self, form: &Form) -> Result<(), String> {
        for (field, target) in CONSOLES.into_iter().enumerate() {
            let line = form.value(field).trim();
            if line.is_empty() {
                self.settings.emulators.remove(target.id());
            } else {
                command::split(line).map_err(|e| format!("{}: {e}", target.title()))?;
                self.settings
                    .emulators
                    .insert(target.id().to_owned(), line.to_owned());
            }
        }
        self.keep_settings();
        Ok(())
    }
}
