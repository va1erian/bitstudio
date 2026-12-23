//! Saving, noticing files that changed underneath, and asking before changes
//! are lost.

use super::documents::show_text;
use super::form::{Form, Pending, Purpose};
use super::msg::Msg;
use super::state::Studio;
use xui::Ui;

impl Studio {
    /// Takes up what something else wrote to files that have no changes here.
    pub(super) fn reload_clean_tabs(&mut self) {
        let Some(root) = self.project.as_ref().map(|p| p.root().to_owned()) else {
            return;
        };
        for tab in &mut self.tabs {
            let document = &mut tab.document;
            // A file that is gone or no longer text keeps what was read.
            if !document.dirty()
                && document.changed_on_disk(&root)
                && document.reload(&root).is_ok()
            {
                show_text(tab);
            }
        }
    }

    /// Saves the current file; false when that failed.
    pub(super) fn save_current(&mut self, ui: &Ui<Msg>) -> bool {
        let indices: Vec<usize> = self.current_index().into_iter().collect();
        self.save(&indices, ui)
    }

    /// Saves every changed file; false when one failed.
    pub(super) fn save_all(&mut self, ui: &Ui<Msg>) -> bool {
        let indices: Vec<usize> = (0..self.tabs.len()).collect();
        self.save(&indices, ui)
    }

    /// Saves the changed files among `indices`. Nothing is written when one of
    /// them changed on disk too: that is asked about first.
    fn save(&mut self, indices: &[usize], ui: &Ui<Msg>) -> bool {
        self.reload_clean_tabs();
        let Some(root) = self.project.as_ref().map(|p| p.root().to_owned()) else {
            return true;
        };
        let changed: Vec<usize> = indices
            .iter()
            .copied()
            .filter(|&i| self.tabs.get(i).is_some_and(|t| t.document.dirty()))
            .collect();
        let clash = changed
            .iter()
            .find(|&&i| self.tabs[i].document.changed_on_disk(&root));
        if let Some(&index) = clash {
            let name = self.tabs[index].document.name.clone();
            self.ask_conflict(name, ui);
            return false;
        }
        for &index in &changed {
            if let Err(problem) = self.tabs[index].document.save(&root) {
                self.open_form(Form::message("Cannot save", &problem), ui);
                return false;
            }
            self.retitle(index);
        }
        if !changed.is_empty() {
            self.saved_files();
        }
        true
    }

    fn saved_files(&mut self) {
        self.say("Saved");
        self.reload_manifest();
        self.refresh_tree();
        self.request_check();
    }

    fn ask_conflict(&mut self, name: String, ui: &Ui<Msg>) {
        let note = format!("{name} was changed by something else since it was opened.");
        let mut form = Form::new("Changed on disk", "Overwrite", Purpose::Conflict(name));
        form.buttons.insert(1, "Reload".to_owned());
        self.open_form(form.note(&note), ui);
    }

    /// Writes the editor's text over the file, or reads the file again.
    pub(super) fn settle_conflict(&mut self, name: &str, reload: bool, ui: &Ui<Msg>) {
        let root = self.project.as_ref().map(|p| p.root().to_owned());
        let index = self.tabs.iter().position(|t| t.document.name == name);
        let (Some(root), Some(index)) = (root, index) else {
            return;
        };
        let tab = &mut self.tabs[index];
        let outcome = if reload {
            tab.document.reload(&root).map(|()| show_text(tab))
        } else {
            tab.document.save(&root)
        };
        match outcome {
            Ok(()) => {
                self.retitle(index);
                if reload {
                    self.request_check();
                } else {
                    self.saved_files();
                }
            }
            Err(problem) => self.open_form(Form::message("Changed on disk", &problem), ui),
        }
    }

    pub(super) fn ask_to_close_tab(&mut self, ui: &Ui<Msg>) {
        let Some(index) = self.current_index() else {
            return;
        };
        let document = &self.tabs[index].document;
        if document.dirty() {
            let name = document.name.clone();
            let question = format!("{name} has unsaved changes.");
            self.ask_unsaved(&question, Pending::CloseTab(name), ui);
        } else {
            self.close_tab(index);
        }
    }

    pub(super) fn any_dirty(&self) -> bool {
        self.tabs.iter().any(|t| t.document.dirty())
    }

    /// Asks what to do with unsaved changes before `then`.
    pub(super) fn ask_unsaved(&mut self, question: &str, then: Pending, ui: &Ui<Msg>) {
        let mut form = Form::new("Unsaved changes", "Save", Purpose::Unsaved(Box::new(then)));
        form.buttons.insert(1, "Discard".to_owned());
        self.open_form(form.note(question), ui);
    }

    /// Saves what `then` is about to drop: one file, or all of them.
    pub(super) fn save_before(&mut self, then: &Pending, ui: &Ui<Msg>) -> bool {
        match then {
            Pending::CloseTab(name) => {
                let index = self.tabs.iter().position(|t| &t.document.name == name);
                let indices: Vec<usize> = index.into_iter().collect();
                self.save(&indices, ui)
            }
            _ => self.save_all(ui),
        }
    }
}
