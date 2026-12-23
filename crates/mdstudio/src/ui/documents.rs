//! The editor tabs.

use super::form::{Form, Pending, Purpose};
use super::msg::{Cmd, Msg};
use super::state::Studio;
use crate::model::complete::{self, Index};
use crate::model::document::Document;
use crate::model::highlight::RivetHighlighter;
use crate::model::marks;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;
use xui::arrange::{Handle, LayoutExt, build, column};
use xui::{Dip, Ui};
use xui_code_editor::{
    Completion, CompletionItem, Editor, FontConfig, Marker, MarkerKind, Options, Query,
};

/// An open file.
pub struct Tab {
    pub(super) id: u64,
    pub(super) document: Document,
    pub(super) editor: Handle<Editor<Msg>>,
    title: String,
}

fn title(document: &Document) -> String {
    let label = document.name.rsplit('/').next().unwrap_or(&document.name);
    let dot = if document.dirty() { "● " } else { "" };
    format!("{dot}{label}")
}

fn new_editor(
    ui: &Ui<Msg>,
    id: u64,
    code: bool,
    index: Rc<RefCell<Index>>,
) -> xui::backend::Result<Editor<Msg>> {
    let options = Options {
        font: FontConfig {
            family: Some("monospace".to_owned()),
            size: Dip(13.0),
        },
        smart_indent: code,
        ..Options::default()
    };
    let editor = Editor::with_options(ui, Default::default(), options)?
        .on_change(move |_| Some(Msg::Edited(id)));
    if !code {
        return Ok(editor);
    }
    Ok(editor
        .with_highlighter(RivetHighlighter)
        .with_completer(move |text: &str, caret: usize| {
            let offer = complete::offer(&index.borrow(), text, caret)?;
            let items = offer
                .entries
                .into_iter()
                .map(|e| CompletionItem::new(e.word, e.kind).with_detail(e.detail))
                .collect();
            Some(Completion {
                start: offer.start,
                items,
            })
        }))
}

impl Studio {
    pub(super) fn current_tab(&self) -> Option<&Tab> {
        let selected = self.widgets.editors.try_get()?.selected();
        self.tabs.get(selected)
    }

    fn current_index(&self) -> Option<usize> {
        let selected = self.widgets.editors.get().selected();
        (selected < self.tabs.len()).then_some(selected)
    }

    /// Shows the editors, or the hint when nothing is open.
    pub(super) fn show_tabs(&mut self) {
        let empty = self.tabs.is_empty();
        self.ui
            .set_visible(self.widgets.editor_area.get().id(), !empty);
        self.ui.set_visible(self.widgets.no_file.get().id(), empty);
    }

    /// Opens a text file of the project in a tab, or selects its tab.
    pub(super) fn open_text(&mut self, name: &str) -> bool {
        if let Some(index) = self.tabs.iter().position(|t| t.document.name == name) {
            self.select_tab(index);
            return true;
        }
        let Some(project) = &self.project else {
            return false;
        };
        let document = match Document::open(project.root(), name) {
            Ok(document) => document,
            Err(problem) => {
                self.open_form(
                    Form::message("Cannot open the file", &problem),
                    &self.ui.clone(),
                );
                return false;
            }
        };
        if let Err(error) = self.add_tab(document) {
            self.log(format!("cannot show {name}: {error}"));
            return false;
        }
        true
    }

    fn add_tab(&mut self, document: Document) -> xui::backend::Result<()> {
        let id = self.next_tab;
        self.next_tab += 1;
        let code = document.name.ends_with(".rv");
        let index = self.index.clone();
        let editor: Handle<Editor<Msg>> = Handle::new();
        let layout = column().child(
            build(move |ui| new_editor(ui, id, code, index))
                .bind(&editor)
                .fill(1),
        );
        let title = title(&document);
        // The page must be visible while its widgets are created and placed.
        self.ui
            .set_visible(self.widgets.editor_area.get().id(), true);
        self.widgets.editors.get().add_layout_page(&title, layout)?;
        editor.get().set_text(document.text());
        self.tabs.push(Tab {
            id,
            document,
            editor,
            title,
        });
        self.show_tabs();
        self.select_tab(self.tabs.len() - 1);
        self.mark_problems();
        Ok(())
    }

    fn select_tab(&mut self, index: usize) {
        self.widgets.editors.get().select(index);
        self.tab_changed();
        if let Some(tab) = self.tabs.get(index) {
            tab.editor.get().focus();
        }
    }

    pub(super) fn tab_changed(&mut self) {
        if let Some(name) = self.current_tab().map(|t| t.document.name.clone()) {
            self.select_name(&name);
        }
    }

    /// Takes the editor's text into the document after it changed.
    pub(super) fn edited(&mut self, id: u64) {
        let Some(index) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        let tab = &mut self.tabs[index];
        let text = tab.editor.get().text();
        if text == tab.document.text() {
            return;
        }
        tab.document.set_text(text);
        self.retitle(index);
        self.debounce.touch(Instant::now());
    }

    /// Updates a tab's title after its file's name or state changed.
    pub(super) fn retitle(&mut self, index: usize) {
        let Some(tab) = self.tabs.get_mut(index) else {
            return;
        };
        let new = title(&tab.document);
        if new != tab.title {
            tab.title = new;
            self.widgets.editors.get().rename_page(index, &tab.title);
        }
    }

    pub(super) fn edit_command(&mut self, command: Cmd) {
        let Some(tab) = self.current_tab() else {
            return;
        };
        let (id, editor) = (tab.id, tab.editor.get());
        match command {
            Cmd::Undo => editor.undo(),
            Cmd::Redo => editor.redo(),
            Cmd::Cut => editor.cut(),
            Cmd::Copy => editor.copy(),
            Cmd::Paste => editor.paste(),
            _ => {
                editor.select_all();
                false
            }
        };
        editor.focus();
        // These do not raise the editor's change message.
        self.edited(id);
    }

    fn save_tab(&mut self, index: usize) -> Result<bool, String> {
        let (Some(project), Some(tab)) = (&self.project, self.tabs.get_mut(index)) else {
            return Ok(false);
        };
        if !tab.document.dirty() {
            return Ok(false);
        }
        tab.document.save(project.root())?;
        self.retitle(index);
        Ok(true)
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

    fn save(&mut self, indices: &[usize], ui: &Ui<Msg>) -> bool {
        let mut saved = false;
        for &index in indices {
            match self.save_tab(index) {
                Ok(wrote) => saved |= wrote,
                Err(problem) => {
                    self.open_form(Form::message("Cannot save", &problem), ui);
                    return false;
                }
            }
        }
        if saved {
            self.say("Saved");
            self.reload_manifest();
            self.refresh_tree();
            self.request_check();
        }
        true
    }

    /// Closes the tab at `index` without asking.
    pub(super) fn close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        for id in self
            .widgets
            .editors
            .get()
            .remove_page(index)
            .unwrap_or_default()
        {
            self.ui.destroy(id);
        }
        self.show_tabs();
        if let Some(tab) = self.current_tab() {
            tab.editor.get().focus();
        }
        self.request_check();
    }

    pub(super) fn close_all_tabs(&mut self) {
        while !self.tabs.is_empty() {
            self.close_tab(self.tabs.len() - 1);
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

    /// Underlines each problem in the editor of its file.
    pub(super) fn mark_problems(&self) {
        for tab in &self.tabs {
            let markers = self
                .problems
                .iter()
                .filter_map(|p| p.place.as_ref())
                .filter(|place| place.file == tab.document.name)
                .map(|place| {
                    let span = marks::span(tab.document.text(), place);
                    Marker::new(span.line, span.start, span.end, MarkerKind::Error)
                })
                .collect();
            tab.editor.get().set_markers(markers);
        }
    }

    /// Opens `file` and puts the caret at `line` and `column`, counting from 1.
    pub(super) fn find_form(&mut self, ui: &Ui<Msg>) {
        if self.current_tab().is_none() {
            return;
        }
        let form = Form::new("Find", "Find next", Purpose::Find)
            .note("Put slashes around a regular expression: /x\\d+/")
            .text("Text", &self.sought);
        self.open_form(form, ui);
    }

    /// Selects the next occurrence of the text last asked for.
    pub(super) fn find_next(&mut self, ui: &Ui<Msg>) {
        if self.sought.is_empty() {
            self.find_form(ui);
            return;
        }
        let Some(tab) = self.current_tab() else {
            return;
        };
        let editor = tab.editor.get();
        let found = editor.find_next(&Query::parse(&self.sought), false, true);
        editor.focus();
        match found {
            Ok(true) => self.say(""),
            Ok(false) => self.say(&format!("No match for {}", self.sought)),
            Err(problem) => self.say(&problem),
        }
    }

    pub(super) fn go_to(&mut self, file: &str, line: usize, column: usize) {
        if !self.open_text(file) {
            return;
        }
        if let Some(tab) = self.current_tab() {
            let editor = tab.editor.get();
            editor.goto(line.saturating_sub(1), column.saturating_sub(1));
            editor.focus();
        }
        self.show_caret();
    }
}
