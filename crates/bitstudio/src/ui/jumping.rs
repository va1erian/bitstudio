//! Going to where a name is declared, and the sources of the language that this
//! can open. They are shown in tabs like files, but only to be read.

use super::documents::{Language, plain_editor};
use super::msg::{Cmd, Msg};
use super::state::Studio;
use super::tab::{LibraryPage, Page, title};
use crate::jobs::sources;
use crate::model::symbols::{self, Destination};
use xui::arrange::{Handle, LayoutExt, build, column};
use xui_code_editor::Editor;

impl LibraryPage {
    /// Takes back what was typed, if anything was: the editor has no setting for
    /// a text that is only read.
    pub(super) fn restore(&self) -> bool {
        let editor = self.editor.get();
        if editor.text() == self.text {
            return false;
        }
        editor.undo();
        if editor.text() != self.text {
            let caret = editor.caret();
            editor.set_text(self.text);
            editor.set_caret(caret.min(self.text.chars().count()));
        }
        true
    }

    /// Does what makes sense of the Edit menu in a text that is only read.
    pub(super) fn edit(&self, command: Cmd) {
        let editor = self.editor.get();
        match command {
            Cmd::Copy => {
                editor.copy();
            }
            Cmd::SelectAll => editor.select_all(),
            _ => {}
        }
        editor.focus();
    }
}

impl Studio {
    /// Goes to the declaration of the word at the caret, or to its explanation in
    /// the guide.
    pub(super) fn go_to_definition(&mut self) {
        if let Some(caret) = self.current_editor().map(|editor| editor.get().caret()) {
            self.go_to_definition_at(caret);
        }
    }

    /// The same for the word at the character `offset` of the current text.
    pub(super) fn go_to_definition_at(&mut self, offset: usize) {
        // The other face of a sound file has no caret.
        if self.sound_shown() {
            return;
        }
        let Some(tab) = self.current_tab() else {
            return;
        };
        let Some(editor) = tab.editor().map(Handle::get) else {
            return;
        };
        let kind = self.target().kind();
        let now = self.project_now();
        let mut sources = now.as_ref().map_or(Vec::new(), sources);
        // Of the versions of a file for several machines, the first one is found.
        if let (Some(now), Some(project)) = (now, &self.project)
            && let Ok(names) = project.source_names(now.target)
        {
            sources.sort_by_key(|(name, _)| !names.contains(name));
        }
        let found = symbols::find(kind, &sources, tab.name(), &editor.text(), offset);
        match found {
            Some(Destination::Source(place)) => {
                self.go_to(&place.file, place.line, place.column);
                self.say("");
            }
            Some(Destination::Guide { page, heading }) => {
                self.open_guide_at(page, heading);
                self.say("");
            }
            None => self.say("Nothing is known about what is there"),
        }
    }

    /// Opens a text file of the project or a source of the language.
    pub(super) fn open_source(&mut self, name: &str) -> bool {
        match symbols::library(name) {
            Some(text) => self.open_library(name, text),
            None => self.open_text(name),
        }
    }

    fn open_library(&mut self, name: &str, text: &'static str) -> bool {
        if let Some(index) = self.tabs.iter().position(|t| t.name() == name) {
            self.select_tab(index);
            return true;
        }
        let id = self.new_tab_id();
        let language = Language::of(name);
        let editor: Handle<Editor<Msg>> = Handle::new();
        let made = build(move |ui| plain_editor(ui, id, language));
        let layout = column().child(made.bind(&editor).fill(1));
        let added = self.add_tab(id, title(name, false), layout, || {
            editor.get().set_text(text);
            Page::Library(LibraryPage {
                name: name.to_owned(),
                text,
                editor,
            })
        });
        if let Err(error) = &added {
            self.log(format!("cannot show {name}: {error}"));
        }
        added.is_ok()
    }
}
