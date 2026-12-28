//! What a Sound face asks for: another name, and the length of bars.

use super::super::form::{Form, Purpose};
use super::super::state::Studio;
use super::super::tab::Tab;
use bitstudio_sound::text::{Edit, Item, Place, Reach, Splice, renamed};
use bitstudio_sound::{Book, Question};
use rivet_compiler::Source;
use rivet_project::Unsaved;

/// The longest bar and the most bars in a line.
const MOST: usize = 256;

/// A project with a new name in it.
struct Renamed {
    book: Book,
    /// The files that are not as they were.
    changed: Vec<String>,
    reach: Reach,
}

impl Studio {
    /// Opens the form for `question`.
    pub(in crate::ui) fn ask_about_sound(&mut self, question: Question) {
        let ui = self.ui.clone();
        let Some((_, view)) = self.sound_view() else {
            return;
        };
        let form = match question {
            Question::Name => {
                let Some(entry) = view.chosen() else {
                    return;
                };
                let Some(item) = entry.item() else {
                    self.say("It comes with the language: make a copy to give it another name");
                    return;
                };
                let name = item.name().to_owned();
                Form::new(
                    &format!("Rename {name}"),
                    "Rename",
                    Purpose::RenameSound(item),
                )
                .note("Every use in the project is changed too.")
                .text("New name", &name)
            }
            Question::Bars => {
                let Some((place, notes)) = view.bars() else {
                    return;
                };
                let (bar, bars) = notes.layout();
                Form::new("Lay out again", "Lay out", Purpose::LayOut(place))
                    .note("Writes the notes of this track with new bar lines and lines.")
                    .text("Steps in a bar", &bar.to_string())
                    .text("Bars in a line", &bars.to_string())
            }
        };
        self.open_form(form, &ui);
    }

    /// Writes the notes of a track with other bars.
    pub(in crate::ui) fn lay_out(&mut self, place: &Place, form: &Form) -> Result<(), String> {
        let number = |field: usize| {
            let typed = form.value(field).trim();
            let number = typed.parse().ok().filter(|n| (1..=MOST).contains(n));
            number.ok_or_else(|| format!("`{typed}` is not a number from 1 to {MOST}"))
        };
        let (bar, bars) = (number(0)?, number(1)?);
        if self.sound_shown() {
            self.write_sound(&[Edit::LayOut(place.clone(), bar, bars)]);
        }
        Ok(())
    }

    /// The text of the open sources, as it is in the editors.
    fn open_texts(&self) -> Unsaved {
        let pages = self.tabs.iter().filter_map(Tab::text);
        let bytes = |page: &super::TextPage| (page.document.name.clone(), page.document.bytes());
        pages.map(bytes).collect()
    }

    /// Gives `item` the name that was typed, in every file. It is only done if
    /// the program stays the same.
    pub(in crate::ui) fn rename_sound(&mut self, item: &Item, typed: &str) -> Result<(), String> {
        let (old, new) = (item.name(), typed.trim());
        if new == old {
            return Ok(());
        }
        let found = self.renamed_sources(item, new)?;
        // Nothing is changed before every file is open.
        let tabs = self.open_all(&found.changed)?;
        for tab in &tabs {
            self.rename_in(*tab, item, new, found.reach);
        }
        if let Some(playing) = &mut self.listening.playing
            && playing.name == old
        {
            new.clone_into(&mut playing.name);
        }
        let item = match item {
            Item::Piece(_) => Item::Piece(new.to_owned()),
            Item::Instrument(_) => Item::Instrument(new.to_owned()),
        };
        self.set_book(found.book);
        if let Some((_, view)) = self.sound_view() {
            view.find(&self.ui, &item);
        }
        let files = match tabs.len() {
            1 => "1 file".to_owned(),
            count => format!("{count} files"),
        };
        let others = match found.reach {
            Reach::Uses => "",
            Reach::Words => ", with the variables and fields of the same name",
        };
        self.say(&format!("Renamed in {files}{others}"));
        Ok(())
    }

    /// What the sources say with the new name, and what else had to get it.
    fn renamed_sources(&self, item: &Item, new: &str) -> Result<Renamed, String> {
        let project = self.project.as_ref().ok_or("No project is open")?;
        let mut texts = self.open_texts();
        let target = self.shown_target();
        let of = |target, texts: &Unsaved| project.sources(target, texts).map_err(|p| p.message);
        let book = |texts: &Unsaved| -> Result<Book, String> {
            let sources = of(target, texts)?;
            Ok(Book::read(target.kind(), &sources, &project.files(texts)))
        };
        book(&texts)?.can_name(new)?;
        // The name is the same in the files of all machines.
        let machines = project.machines_from(target).map_err(|p| p.message)?;
        let mut sources: Vec<Source> = Vec::new();
        for &machine in &machines {
            let known = |source: &Source| sources.iter().any(|s| s.name == source.name);
            let more: Vec<_> = of(machine, &texts)?
                .into_iter()
                .filter(|s| !known(s))
                .collect();
            sources.extend(more);
        }
        let programs = |texts: &Unsaved| {
            let programs = machines
                .iter()
                .map(|&machine| project.check(machine, texts));
            programs.collect::<Result<Vec<_>, _>>()
        };
        let before = programs(&texts)
            .map_err(|_| "The program has a mistake. Correct it first: only then can it be seen that the new name changes nothing else")?;
        for reach in [Reach::Uses, Reach::Words] {
            let mut changed = Vec::new();
            for source in &sources {
                let text = renamed(&source.text, item, new, reach);
                if text != source.text {
                    changed.push(source.name.clone());
                }
                texts.insert(source.name.clone(), text.into_bytes());
            }
            if programs(&texts).is_ok_and(|after| after == before) {
                return Ok(Renamed {
                    book: book(&texts)?,
                    changed,
                    reach,
                });
            }
        }
        Err(format!(
            "With the name `{new}` the program would not be the same"
        ))
    }

    /// The numbers of the tabs of `files`, which are opened if they are not. The
    /// current tab stays the current one.
    fn open_all(&mut self, files: &[String]) -> Result<Vec<u64>, String> {
        let shown = self.current_tab().map(|tab| tab.id);
        let before = self.tabs.len();
        let mut open = |name: &String| {
            let there = self.tabs.iter().any(|tab| tab.name() == name);
            if !there && !self.open_text(name) {
                return Err(format!("{name} cannot be opened, so nothing was renamed"));
            }
            let tab = self.tabs.iter().find(|tab| tab.name() == name);
            Ok(tab.map(|tab| tab.id))
        };
        let found: Result<Vec<_>, _> = files.iter().filter_map(|f| open(f).transpose()).collect();
        if let Some(at) = self.tabs.iter().position(|tab| Some(tab.id) == shown)
            && self.tabs.len() > before
        {
            self.select_tab(at);
        }
        found
    }

    /// Writes the new name into an editor, as one step to undo. The text there
    /// may have other line ends than the file.
    fn rename_in(&mut self, tab: u64, item: &Item, new: &str, reach: Reach) {
        let page = self.tabs.iter().find(|t| t.id == tab).and_then(Tab::text);
        let Some(page) = page else {
            return;
        };
        let text = page.document.text();
        if let Some(splice) = Splice::between(text, &renamed(text, item, new, reach)) {
            super::replace(page, &splice);
            self.edited(tab);
        }
    }
}
