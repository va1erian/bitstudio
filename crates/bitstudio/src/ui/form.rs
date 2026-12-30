//! Questions asked inside the window: forms with fields, confirmations and
//! messages, built into the card over a dimmed layer.

use super::msg::Msg;
use bitstudio_sound::text::{Item, Place};
use xui::Ui;
use xui::arrange::Align;
use xui::arrange::{
    Entry, IntoEntry, Layout, LayoutExt, button, column, combo_box, edit, label, row,
};
use xui::backend::Result;

/// One input of a form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    /// A line of text.
    Text(String),
    /// One of several choices.
    Choice(Vec<String>, usize),
}

/// What accepting a form does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Nothing: a message.
    Message,
    /// Create a project from folder, title and template.
    NewProject,
    /// Create a text file.
    NewFile,
    /// Create a picture from name, width and height.
    NewPicture,
    /// Create a map from name, size and tile set.
    NewMap,
    /// Create a level from a name.
    NewLevel,
    /// Create a mesh from a name.
    NewMesh,
    /// Rename this file.
    Rename(String),
    /// Give a song, an effect or an instrument another name.
    RenameSound(Item),
    /// Write the notes of this track with other bars.
    LayOut(Place),
    /// Delete this file.
    Delete(String),
    /// Give the breakpoint on this file's line, counting from 1, a condition.
    BreakpointCondition(String, usize),
    /// Find text in the current editor.
    Find,
    /// Write the manifest.
    Settings,
    /// Keep the emulator command lines.
    Emulators,
    /// Overwrite or reload this file, which changed on disk.
    Conflict(String),
    /// Save, or not, before doing something else; see [`Form::buttons`].
    Unsaved(Box<Pending>),
}

/// What waits for the answer about unsaved changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pending {
    /// Close the tab with this number. A file can be in two, as text and in its editor.
    CloseTab(u64),
    /// Open another project.
    Open(std::path::PathBuf),
    /// Show the start page.
    CloseProject,
    /// Quit.
    Exit,
}

/// An open question.
#[derive(Clone)]
pub struct Form {
    /// What it is about.
    pub title: String,
    /// An explanation, one line per entry.
    pub notes: Vec<String>,
    /// The inputs, with their labels.
    pub fields: Vec<(String, Input)>,
    /// The buttons' texts; the first accepts and the last, when there is more
    /// than one, cancels.
    pub buttons: Vec<String>,
    /// What accepting does.
    pub purpose: Purpose,
    /// Why the last accept was refused.
    pub error: Option<String>,
}

impl Form {
    /// A form with an accept button and Cancel.
    pub fn new(title: &str, accept: &str, purpose: Purpose) -> Form {
        Form {
            title: title.to_owned(),
            notes: Vec::new(),
            fields: Vec::new(),
            buttons: vec![accept.to_owned(), "Cancel".to_owned()],
            purpose,
            error: None,
        }
    }

    /// Something to tell, with only an OK button.
    pub fn message(title: &str, text: &str) -> Form {
        let mut form = Form::new(title, "OK", Purpose::Message);
        form.buttons.truncate(1);
        form.note(text)
    }

    /// Adds an explanation.
    pub fn note(mut self, text: &str) -> Form {
        self.notes
            .extend(text.lines().flat_map(|line| wrap(line, WIDTH)));
        self
    }

    /// Adds a line of text.
    pub fn text(mut self, label: &str, value: &str) -> Form {
        self.fields
            .push((label.to_owned(), Input::Text(value.to_owned())));
        self
    }

    /// Adds a choice.
    pub fn choice(mut self, label: &str, options: Vec<String>, chosen: usize) -> Form {
        self.fields
            .push((label.to_owned(), Input::Choice(options, chosen)));
        self
    }

    /// The text of field `index`, or the chosen option; empty when there is
    /// none.
    pub fn value(&self, index: usize) -> &str {
        match self.fields.get(index) {
            Some((_, Input::Text(value))) => value,
            Some((_, Input::Choice(options, chosen))) => {
                options.get(*chosen).map_or("", String::as_str)
            }
            None => "",
        }
    }

    /// Chooses option `chosen` in field `index`.
    pub fn choose(&mut self, index: usize, chosen: usize) {
        if let Some((_, Input::Choice(_, at))) = self.fields.get_mut(index) {
            *at = chosen;
        }
    }

    /// The index chosen in field `index`.
    pub fn chosen(&self, index: usize) -> usize {
        match self.fields.get(index) {
            Some((_, Input::Choice(_, chosen))) => *chosen,
            _ => 0,
        }
    }

    /// The card's content.
    pub fn layout(&self, _ui: &Ui<Msg>) -> Result<Layout<Msg>> {
        let mut rows: Vec<Entry<Msg>> = vec![label(&self.title).title().into_entry()];
        rows.extend(self.notes.iter().map(|n| label(n).into_entry()));
        for (index, (name, input)) in self.fields.iter().enumerate() {
            rows.push(label(name).caption().into_entry());
            rows.push(match input {
                Input::Text(value) => edit()
                    .text(value)
                    .on_change(move |v| Msg::FieldText(index, v))
                    .into_entry(),
                Input::Choice(options, chosen) => {
                    let names: Vec<&str> = options.iter().map(String::as_str).collect();
                    let chosen = *chosen;
                    combo_box(&names)
                        .on_select(move |v| Msg::FieldChoice(index, v))
                        .then(move |combo| {
                            combo.select(chosen);
                            combo
                        })
                        .into_entry()
                }
            });
        }
        if let Some(error) = &self.error {
            rows.extend(wrap(error, WIDTH).map(|line| label(format!("⚠ {line}")).into_entry()));
        }
        let buttons: Vec<Entry<Msg>> = self
            .buttons
            .iter()
            .enumerate()
            .map(|(index, text)| {
                let button = button(text.as_str()).on_click(Msg::FormButton(index));
                if index == 0 {
                    button.primary().min(90)
                } else {
                    button.min(90)
                }
            })
            .collect();
        rows.push(
            row()
                .gap(8)
                .justify(Align::End)
                .children(buttons)
                .into_entry(),
        );
        Ok(column().padding(20).gap(8).children(rows))
    }
}

/// The characters in a line of a form.
const WIDTH: usize = 62;

/// Splits a long line at spaces into lines of at most `width` characters, and
/// a word wider than a line (a path) within itself, since labels do not wrap.
pub(super) fn wrap(line: &str, width: usize) -> impl Iterator<Item = String> + use<> {
    let mut lines = vec![String::new()];
    for word in line.split(' ') {
        let chars: Vec<char> = word.chars().collect();
        let mut pieces = chars.chunks(width).map(String::from_iter);
        let word = pieces.next_back().unwrap_or_default();
        for piece in pieces {
            lines.push(piece);
        }
        let current = lines.last_mut().expect("one line at least");
        if current.is_empty() {
            current.push_str(&word);
        } else if current.chars().count() + word.chars().count() < width {
            current.push(' ');
            current.push_str(&word);
        } else {
            lines.push(word);
        }
    }
    lines.into_iter().filter(|line| !line.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lines_wrap_and_values_are_found() {
        let form = Form::message("t", &"word ".repeat(30));
        assert!(form.notes.len() == 3 && form.notes.iter().all(|l| l.len() <= 62));
        let path = "p".repeat(100);
        let form = Form::message("t", &format!("in {path}"));
        assert_eq!(form.notes.concat(), format!("in{path}"));
        assert!(form.notes.iter().all(|l| l.len() <= 62));
        let form = Form::new("t", "Go", Purpose::NewFile)
            .text("a", "x")
            .choice("b", vec!["p".into(), "q".into()], 1);
        assert_eq!(
            (form.value(0), form.value(1), form.value(2)),
            ("x", "q", "")
        );
    }
}
