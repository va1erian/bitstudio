//! What a Sound face asks for: another name, and the length of bars.

use std::collections::BTreeSet;

use super::super::form::{Form, Purpose};
use super::super::state::Studio;
use super::super::tab::Tab;
use bitstudio_sound::text::{Edit, Item, Place, Reach, Splice, renamed};
use bitstudio_sound::{Book, Question};
use rivet_compiler::Source;
use rivet_project::Unsaved;

/// The longest bar and the most bars in a line.
const MOST: usize = 256;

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
        pages
            .filter(|page| page.document.dirty())
            .map(bytes)
            .collect()
    }

    /// Gives `item` the name that was typed, in every file. It is only done if
    /// the program stays the same.
    pub(in crate::ui) fn rename_sound(&mut self, item: &Item, typed: &str) -> Result<(), String> {
        let (old, new) = (item.name(), typed.trim());
        if new == old {
            return Ok(());
        }
        let (sources, reach) = self.renamed_sources(item, new)?;
        self.apply_renamed(&sources, reach)?;
        if let Some(playing) = &mut self.listening.playing
            && playing.name == old
        {
            new.clone_into(&mut playing.name);
        }
        let item = match item {
            Item::Piece(_) => Item::Piece(new.to_owned()),
            Item::Instrument(_) => Item::Instrument(new.to_owned()),
        };
        self.listening.set_book(Book::read(&sources));
        self.refresh_sounds();
        if let Some((_, view)) = self.sound_view() {
            view.find(&self.ui, &item);
        }
        Ok(())
    }

    /// What the sources say with the new name, and what else had to get it.
    fn renamed_sources(&self, item: &Item, new: &str) -> Result<(Vec<Source>, Reach), String> {
        let project = self.project.as_ref().ok_or("No project is open")?;
        let mut texts = self.open_texts();
        let sources = project.sources(&texts).map_err(|p| p.message)?;
        Book::read(&sources).can_name(new)?;
        let target = self.target();
        let before = project
            .check(target, &texts)
            .map_err(|_| "The program has a mistake. Correct it first: only then can it be seen that the new name changes nothing else")?;
        for reach in [Reach::Uses, Reach::Words] {
            let mut changed = sources.clone();
            for source in &mut changed {
                source.text = renamed(&source.text, item, new, reach);
                texts.insert(source.name.clone(), source.text.clone().into_bytes());
            }
            if project
                .check(target, &texts)
                .is_ok_and(|after| after == before)
            {
                return Ok((changed, reach));
            }
        }
        Err(format!(
            "With the name `{new}` the program would not be the same"
        ))
    }

    /// Writes the sources that have changed into their editors, each as one step
    /// to undo. Files that are not open are opened for it.
    fn apply_renamed(&mut self, sources: &[Source], reach: Reach) -> Result<(), String> {
        let shown = self.current_tab().map(|tab| tab.id);
        let open: BTreeSet<u64> = self.tabs.iter().map(|tab| tab.id).collect();
        let texts = self.open_texts();
        let project = self.project.as_ref().ok_or("No project is open")?;
        let old = project.sources(&texts).map_err(|p| p.message)?;
        let mut files = 0;
        for (old, new) in old.iter().zip(sources) {
            let Some(splice) = Splice::between(&old.text, &new.text) else {
                continue;
            };
            files += 1;
            let tab = |studio: &Studio| studio.tabs.iter().position(|t| t.name() == new.name);
            if tab(self).is_none() {
                self.open_text(&new.name);
            }
            let page = tab(self).and_then(|at| Some((self.tabs[at].id, self.tabs[at].text()?)));
            let Some((id, page)) = page else {
                return Err(format!("{} cannot be opened", new.name));
            };
            super::replace(page, &splice);
            self.edited(id);
        }
        let more = self.tabs.iter().any(|tab| !open.contains(&tab.id));
        if let Some(at) = self.tabs.iter().position(|tab| Some(tab.id) == shown)
            && more
        {
            self.select_tab(at);
        }
        let files = match files {
            1 => "1 file".to_owned(),
            count => format!("{count} files"),
        };
        let others = match reach {
            Reach::Uses => "",
            Reach::Words => ", with the variables and fields of the same name",
        };
        self.say(&format!("Renamed in {files}{others}"));
        Ok(())
    }
}
