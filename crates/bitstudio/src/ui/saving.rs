//! Saving, noticing files that changed underneath, and asking before changes
//! are lost.

use super::documents::show_text;
use super::form::{Form, Pending, Purpose};
use super::msg::Msg;
use super::state::Studio;
use super::tab::{Page, Tab};
use xui::Ui;

impl Studio {
    /// Takes up what something else wrote to files that have no changes here.
    pub(super) fn reload_clean_tabs(&mut self) {
        let Some(root) = self.project.as_ref().map(|p| p.root().to_owned()) else {
            return;
        };
        let mut reloaded = Vec::new();
        for page in self.tabs.iter_mut().filter_map(Tab::text_mut) {
            let document = &mut page.document;
            if document.dirty() || !document.changed_on_disk(&root) {
                continue;
            }
            let before = document.text().to_owned();
            // A file that is gone or no longer text keeps what was read.
            if document.reload(&root).is_ok() {
                self.breakpoints
                    .edited(&document.name, &before, document.text());
                self.debugger
                    .text_edited(&document.name, &before, document.text());
                reloaded.push(document.name.clone());
                show_text(page);
            }
        }
        for name in &reloaded {
            self.code_changed(name);
        }
        if !reloaded.is_empty() {
            self.show_markers();
            self.sounds_reloaded();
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
        self.tabs.iter().for_each(Tab::settle);
        let changed: Vec<usize> = indices
            .iter()
            .copied()
            .filter(|&i| self.tabs.get(i).is_some_and(Tab::dirty))
            .collect();
        let clash = changed.iter().find_map(|&i| {
            let document = &self.tabs[i].text()?.document;
            let clashes = document.changed_on_disk(&root);
            clashes.then(|| document.name.clone())
        });
        if let Some(name) = clash {
            self.ask_conflict(name, ui);
            return false;
        }
        for &index in &changed {
            let saved = match &mut self.tabs[index].page {
                Page::Text(text) => text.document.save(&root),
                // These never have changes.
                Page::Wave(_) | Page::Guide(_) | Page::Library(_) => Ok(()),
                Page::Asset(asset) if asset.editor.get().save() => Ok(()),
                // Its editor says why, or asks what to do.
                Page::Asset(_) => {
                    self.select_tab(index);
                    return false;
                }
            };
            if let Err(problem) = saved {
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
        // An open map shows the things that the code declares.
        self.reload_assets();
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
        let index = self.tabs.iter().position(|t| t.name() == name);
        let (Some(root), Some(index)) = (root, index) else {
            return;
        };
        let Some(page) = self.tabs[index].text_mut() else {
            return;
        };
        let outcome = if reload {
            let before = page.document.text().to_owned();
            page.document.reload(&root).map(|()| {
                let document = &page.document;
                self.breakpoints
                    .edited(&document.name, &before, document.text());
                self.debugger
                    .text_edited(&document.name, &before, document.text());
                show_text(page);
            })
        } else {
            page.document.save(&root)
        };
        match outcome {
            Ok(()) => {
                self.retitle(index);
                if reload {
                    self.code_changed(name);
                    self.show_markers();
                    self.sounds_reloaded();
                    self.request_check();
                } else {
                    self.saved_files();
                }
            }
            Err(problem) => self.open_form(Form::message("Changed on disk", &problem), ui),
        }
    }

    /// Closes the tab at `index`, asking about unsaved changes first.
    pub(super) fn ask_to_close_tab(&mut self, index: usize, ui: &Ui<Msg>) {
        let Some(tab) = self.tabs.get(index) else {
            return;
        };
        let then = Pending::CloseTab(tab.id);
        if self.asks_about_losses(Some(index), then, ui) {
            // It is easier to decide about what one can see.
            self.select_tab(index);
        } else {
            self.close_tab(index);
        }
    }

    /// Asks before `then` when closing the tab `only`, or else every tab, loses
    /// something: unsaved changes, or the layers that a file cannot keep. False
    /// when nothing is lost.
    pub(super) fn asks_about_losses(
        &mut self,
        only: Option<usize>,
        then: Pending,
        ui: &Ui<Msg>,
    ) -> bool {
        let closing = match only {
            Some(index) => &self.tabs[index..=index],
            None => &self.tabs,
        };
        closing.iter().for_each(Tab::settle);
        let dirty = closing.iter().any(Tab::dirty);
        let mut lost = Vec::new();
        if dirty {
            lost.push(match only {
                Some(_) => format!("{} has unsaved changes.", closing[0].name()),
                None => "Some files have unsaved changes.".to_owned(),
            });
        }
        let layered = closing.iter().filter(|tab| tab.layered());
        lost.extend(
            layered.map(|tab| format!("The file {} does not keep its layers.", tab.name())),
        );
        if lost.is_empty() {
            return false;
        }
        let (title, accept) = if dirty {
            ("Unsaved changes", "Save")
        } else {
            ("Drop the layers?", "Drop layers")
        };
        let mut form = Form::new(title, accept, Purpose::Unsaved(Box::new(then)));
        if dirty {
            form.buttons.insert(1, "Discard".to_owned());
        }
        self.open_form(form.note(&lost.join(" ")), ui);
        true
    }

    /// Saves what `then` is about to drop: one file, or all of them.
    pub(super) fn save_before(&mut self, then: &Pending, ui: &Ui<Msg>) -> bool {
        match then {
            Pending::CloseTab(id) => {
                let index = self.tabs.iter().position(|t| t.id == *id);
                let indices: Vec<usize> = index.into_iter().collect();
                self.save(&indices, ui)
            }
            _ => self.save_all(ui),
        }
    }
}
