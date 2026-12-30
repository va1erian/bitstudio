//! The editor tabs.

use super::form::{Form, Purpose};
use super::msg::{Cmd, Msg};
use super::pointing;
use super::sound::Faces;
use super::state::Studio;
use super::tab::{Page, Tab, TextPage, title};
use crate::model::complete::{self, Index};
use crate::model::document::Document;
use crate::model::highlight::{RivetHighlighter, SoundHighlighter};
use bitstudio_editors::EditorCommand;
use rivet_compiler::is_sound_file;
use rivet_files::time::Instant;
use std::cell::RefCell;
use std::rc::Rc;
use xui::arrange::{Handle, Layout, LayoutExt, build, column};
use xui::{Dip, Ui};
use xui_code_editor::{Completion, CompletionItem, Editor, FontConfig, Options, Query};

/// The lines to show below one that is gone to.
const FOLLOWING: usize = 12;

/// Puts the document's text in its editor, leaving the caret about where it was.
pub(super) fn show_text(page: &TextPage) {
    let editor = page.editor.get();
    let caret = editor.caret();
    editor.set_text(page.document.text());
    editor.set_caret(caret.min(page.document.text().chars().count()));
}

/// How the text of a file is coloured and completed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Language {
    Code,
    Sounds,
    Plain,
}

impl Language {
    pub(super) fn of(name: &str) -> Language {
        if is_sound_file(name) {
            Language::Sounds
        } else if name.ends_with(".rv") {
            Language::Code
        } else {
            Language::Plain
        }
    }
}

/// An editor that colours the text of a file, for the tab numbered `id`.
pub(super) fn plain_editor(
    ui: &Ui<Msg>,
    id: u64,
    language: Language,
) -> xui::backend::Result<Editor<Msg>> {
    let options = Options {
        font: FontConfig {
            family: Some("monospace".to_owned()),
            size: Dip(13.0),
        },
        smart_indent: language != Language::Plain,
        ..Options::default()
    };
    let editor = Editor::with_options(ui, Default::default(), options)?
        .on_change(move |_| Some(Msg::Edited(id)));
    Ok(match language {
        Language::Plain => editor,
        // Only in these is there anywhere for a name to lead.
        Language::Code => pointing::report_names(editor.with_highlighter(RivetHighlighter), id),
        Language::Sounds => pointing::report_names(editor.with_highlighter(SoundHighlighter), id),
    })
}

/// The same, offering the names of `index` while one writes.
fn new_editor(
    ui: &Ui<Msg>,
    id: u64,
    language: Language,
    index: Rc<RefCell<Index>>,
) -> xui::backend::Result<Editor<Msg>> {
    let editor = plain_editor(ui, id, language)?;
    // Only the project's code can have breakpoints; elsewhere, also in the
    // sources of the language, the margin places the caret.
    let editor = match language {
        Language::Plain => return Ok(editor),
        Language::Sounds => editor,
        Language::Code => editor.on_gutter_click(move |line| Some(Msg::GutterClicked(id, line))),
    };
    let sounds = language == Language::Sounds;
    Ok(editor.with_completer(move |text: &str, caret: usize| {
        let offer = complete::offer(&index.borrow(), text, caret, sounds)?;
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

/// What a command of the Edit menu is to the editor of an asset.
fn asset_command(command: Cmd) -> EditorCommand {
    match command {
        Cmd::Undo => EditorCommand::Undo,
        Cmd::Redo => EditorCommand::Redo,
        Cmd::Cut => EditorCommand::Cut,
        Cmd::Copy => EditorCommand::Copy,
        Cmd::Paste => EditorCommand::Paste,
        _ => EditorCommand::SelectAll,
    }
}

impl Studio {
    pub(super) fn current_tab(&self) -> Option<&Tab> {
        let selected = self.widgets.editors.try_get()?.selected();
        self.tabs.get(selected)
    }

    /// The current tab's text, if it has one.
    pub(super) fn current_text(&self) -> Option<&TextPage> {
        self.current_tab()?.text()
    }

    pub(super) fn current_index(&self) -> Option<usize> {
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

    /// Opens a file of the project as text in a tab, or selects its tab. The editor for its
    /// kind makes room, as a file is in one tab; with unsaved changes it stays, and is shown.
    pub(super) fn open_text(&mut self, name: &str) -> bool {
        let shows_it = |tab: &Tab| tab.name() == name && tab.asset().is_none();
        if let Some(index) = self.tabs.iter().position(shows_it) {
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
        if let Some(index) = self.asset_tab(name) {
            self.tabs[index].settle();
            if self.tabs[index].dirty() {
                self.select_tab(index);
                self.say(&format!("Save {name} first to see it as text"));
                return false;
            }
            self.close_tab(index);
        }
        if let Err(error) = self.add_text(document) {
            self.log(format!("cannot show {name}: {error}"));
            return false;
        }
        true
    }

    pub(super) fn new_tab_id(&mut self) -> u64 {
        let id = self.next_tab;
        self.next_tab += 1;
        id
    }

    fn add_text(&mut self, document: Document) -> xui::backend::Result<()> {
        let id = self.new_tab_id();
        let language = Language::of(&document.name);
        let index = self.index.clone();
        let editor: Handle<Editor<Msg>> = Handle::new();
        let layout = column().child(
            build(move |ui| new_editor(ui, id, language, index))
                .bind(&editor)
                .fill(1),
        );
        let faces = (language == Language::Sounds).then(Faces::default);
        let layout = match &faces {
            Some(faces) => faces.layout(layout),
            None => layout,
        };
        let title = title(&document.name, document.dirty());
        self.add_tab(id, title, layout, || {
            editor.get().set_text(document.text());
            Page::Text(Box::new(TextPage {
                document,
                editor,
                faces,
            }))
        })?;
        self.show_face(false);
        self.refresh_sounds();
        Ok(())
    }

    /// Adds and selects a tab showing `layout`; `page` is called once its
    /// widgets are there.
    pub(super) fn add_tab(
        &mut self,
        id: u64,
        title: String,
        layout: Layout<Msg>,
        page: impl FnOnce() -> Page,
    ) -> xui::backend::Result<()> {
        // The page must be visible while its widgets are created and placed.
        self.ui
            .set_visible(self.widgets.editor_area.get().id(), true);
        let added = self.widgets.editors.get().add_layout_page(&title, layout);
        if let Err(error) = added {
            self.show_tabs();
            return Err(error);
        }
        self.tabs.push(Tab {
            id,
            page: page(),
            title,
        });
        self.show_tabs();
        // What was moved here may have unsaved changes already.
        self.retitle(self.tabs.len() - 1);
        self.select_tab(self.tabs.len() - 1);
        self.show_markers();
        // Another window can send a tab here while a form is open.
        self.raise_form();
        Ok(())
    }

    pub(super) fn select_tab(&mut self, index: usize) {
        self.widgets.editors.get().select(index);
        self.tab_changed();
        self.focus_editor();
    }

    /// Gives the keyboard to the current tab's editor, unless a form has it.
    pub(super) fn focus_editor(&self) {
        if self.form_open.get() {
            return;
        }
        match self.current_tab().map(|tab| &tab.page) {
            Some(Page::Text(text)) => match &text.faces {
                Some(faces) if faces.open() => faces.focus(&self.ui),
                _ => text.editor.get().focus(),
            },
            Some(Page::Asset(asset)) => asset.editor.get().focus(&self.ui),
            Some(Page::Wave(wave)) => wave.view.focus(&self.ui),
            Some(Page::Library(library)) => library.editor.get().focus(),
            Some(Page::Guide(guide)) => guide.focus(),
            None => {}
        }
    }

    pub(super) fn tab_changed(&mut self) {
        if let Some(name) = self.current_tab().map(|t| t.name().to_owned()) {
            self.select_name(&name);
        }
        self.return_focus_from_panels();
        self.leave_sound();
        self.leave_wave();
        // Names and sounds are those of the machine that the file is for.
        if self.project.is_some() && self.checked_for.is_some_and(|of| of != self.shown_target()) {
            self.request_check();
        }
    }

    /// Takes the editor's text into the document after it changed.
    pub(super) fn edited(&mut self, id: u64) {
        let Some(index) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        if let Some(library) = self.tabs[index].library() {
            if library.restore() {
                self.say("The sources of the language can only be read");
            }
            return;
        }
        let Some(page) = self.tabs[index].text_mut() else {
            return;
        };
        let text = page.editor.get().text();
        if text == page.document.text() {
            return;
        }
        let before = page.document.text().to_owned();
        page.document.set_text(&text);
        if page.document.text() != text {
            show_text(page);
        }
        let document = &page.document;
        self.breakpoints
            .edited(&document.name, &before, document.text());
        self.debugger
            .text_edited(&document.name, &before, document.text());
        let name = document.name.clone();
        self.code_changed(&name);
        self.show_markers();
        self.retitle(index);
        self.debounce.touch(Instant::now());
        self.sounds_edited();
    }

    /// Updates a tab's title after its file's name or state changed.
    pub(super) fn retitle(&mut self, index: usize) {
        let Some(tab) = self.tabs.get_mut(index) else {
            return;
        };
        let new = tab.wanted_title();
        if new != tab.title {
            tab.title = new;
            self.widgets.editors.get().rename_page(index, &tab.title);
        }
    }

    pub(super) fn edit_command(&mut self, command: Cmd) {
        if self.sound_takes(command) {
            return;
        }
        let Some(tab) = self.current_tab() else {
            return;
        };
        let id = tab.id;
        let editor = match &tab.page {
            Page::Text(text) => text.editor.get(),
            Page::Asset(asset) => {
                asset.editor.get().run(asset_command(command));
                self.focus_editor();
                return;
            }
            // There is nothing to edit in it.
            Page::Wave(_) => return,
            Page::Guide(guide) => {
                guide.edit(command);
                return;
            }
            Page::Library(library) => {
                library.edit(command);
                return;
            }
        };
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
        // The widgets of the Sound face keep the keyboard.
        if !self.sound_shown() {
            self.focus_editor();
        }
        // These do not raise the editor's change message.
        self.edited(id);
    }

    /// Closes the tab at `index` without asking.
    pub(super) fn close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        if let Some(guide) = self.tabs[index].guide() {
            guide.remember();
        }
        self.drop_unsaved_moves(index);
        self.tabs.remove(index);
        // The page's widgets go with it.
        self.widgets.editors.get().remove_page(index);
        self.leave_sound();
        self.leave_wave();
        self.show_tabs();
        if self.tabs.is_empty() && self.project.is_none() {
            // Only the guide was here.
            self.show_workbench(false);
        }
        self.focus_editor();
        self.request_check();
    }

    pub(super) fn close_all_tabs(&mut self) {
        while !self.tabs.is_empty() {
            self.close_tab(self.tabs.len() - 1);
        }
    }

    /// The editor of the current tab, if it has a text.
    pub(super) fn current_editor(&self) -> Option<&Handle<Editor<Msg>>> {
        self.current_tab()?.editor()
    }

    pub(super) fn find_form(&mut self, ui: &Ui<Msg>) {
        if self.current_editor().is_none() {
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
        self.show_face(false);
        let Some(editor) = self.current_editor().map(Handle::get) else {
            return;
        };
        let found = editor.find_next(&Query::parse(&self.sought), false, true);
        editor.focus();
        match found {
            Ok(true) => self.say(""),
            Ok(false) => self.say(&format!("No match for {}", self.sought)),
            Err(problem) => self.say(&problem),
        }
    }

    /// Opens `file` and puts the caret at `line` and `column`, counting from 1.
    pub(super) fn go_to(&mut self, file: &str, line: usize, column: usize) {
        if !self.open_source(file) {
            return;
        }
        self.show_face(false);
        if let Some(editor) = self.current_editor().map(Handle::get) {
            // Scrolls so far that what follows the line can be seen as well.
            editor.goto(line + FOLLOWING, 0);
            editor.goto(line.saturating_sub(1), column.saturating_sub(1));
            editor.focus();
        }
        self.show_caret();
    }
}
