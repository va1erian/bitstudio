//! Setting breakpoints, and what the editors mark in their margins and text.

use super::form::{Form, Purpose};
use super::msg::Msg;
use super::state::Studio;
use super::tab::{Page, Tab, TextPage};
use crate::model::breakpoints::takes_breakpoints;
use crate::model::marks;
use rivet_pc::debug::Condition;
use rivet_project::{Problem, Severity};
use xui::Ui;
use xui_code_editor::{Marker, MarkerKind};

/// What one editor marks: the problems of its file, its breakpoints and the
/// line a debugged game is stopped at.
fn markers(
    page: &TextPage,
    problems: &[Problem],
    lines: impl Iterator<Item = usize>,
    stopped: Option<(&str, usize)>,
) -> Vec<Marker> {
    let name = &page.document.name;
    let places = problems.iter().filter_map(|p| Some((p, p.place.as_ref()?)));
    let places = places.filter(|(_, place)| &place.file == name);
    let found = places.map(|(problem, place)| {
        let span = marks::span(page.document.text(), place);
        // `Warning` would paint the line like the one a game is stopped at.
        let kind = match problem.severity {
            Severity::Error => MarkerKind::Error,
            Severity::Warning => MarkerKind::Info,
        };
        Marker::new(span.line, span.start, span.end, kind)
    });
    let stops = lines.map(|line| Marker::line(line.saturating_sub(1), MarkerKind::Breakpoint));
    // `Warning` is not used for problems, so this tint is the debugger's own.
    // It comes last, to be painted over the others.
    let stopped = stopped.filter(|&(file, _)| file == name);
    let current =
        stopped.map(|(_, line)| Marker::line(line.saturating_sub(1), MarkerKind::Warning));
    found.chain(stops).chain(current).collect()
}

impl Studio {
    /// Shows every editor's marks. An editor's marks are replaced as a whole,
    /// and do not move with its text.
    pub(super) fn show_markers(&self) {
        let stopped = self.stop_mark();
        let stopped = stopped.as_ref().map(|(file, line)| (file.as_str(), *line));
        for page in self.tabs.iter().filter_map(Tab::text) {
            let lines = self.breakpoints.lines(&page.document.name);
            let all = markers(page, &self.problems, lines, stopped);
            page.editor.get().set_markers(all);
        }
        // Every change of the breakpoints ends up here.
        self.sync_breakpoints();
    }

    /// The file and line of the current editor's caret, if code is shown.
    /// Otherwise says why nothing can be done.
    fn caret_place(&self) -> Option<(String, usize)> {
        let page = self.current_text();
        let Some(page) = page.filter(|page| takes_breakpoints(&page.document.name)) else {
            self.say("Breakpoints are set in the project's .rv files");
            return None;
        };
        let (line, _) = page.editor.get().caret_line_col();
        Some((page.document.name.clone(), line + 1))
    }

    /// A click in the margin of the editor with number `id`; `line` counts
    /// from 0.
    pub(super) fn gutter_clicked(&mut self, id: u64, line: usize) {
        let tab = self.tabs.iter().find(|tab| tab.id == id);
        let name = tab.map(|tab| tab.name().to_owned());
        if let Some(name) = name.filter(|name| takes_breakpoints(name)) {
            self.toggle_at(&name, line + 1);
        }
    }

    /// Makes or removes a breakpoint on the caret's line.
    pub(super) fn toggle_breakpoint(&mut self) {
        if let Some((file, line)) = self.caret_place() {
            self.toggle_at(&file, line);
        }
    }

    fn toggle_at(&mut self, file: &str, line: usize) {
        let old = self.breakpoints.get(file, line).map(|b| b.to_string());
        self.breakpoints.toggle(file, line);
        match old {
            Some(old) => self.say(&format!("Breakpoint removed: {old}")),
            None => self.say_set(file, line),
        }
        self.show_markers();
    }

    fn say_set(&self, file: &str, line: usize) {
        if let Some(breakpoint) = self.breakpoints.get(file, line) {
            self.say(&format!("Breakpoint set: {breakpoint}"));
        }
    }

    /// Asks when to stop on the caret's line.
    pub(super) fn condition_form(&mut self, ui: &Ui<Msg>) {
        let Some((file, line)) = self.caret_place() else {
            return;
        };
        let now = self.breakpoints.get(&file, line).and_then(|b| b.condition);
        let now = now.unwrap_or_default().to_owned();
        let note =
            format!("{file}:{line} stops only when this is true. Leave it empty to always stop.");
        let purpose = Purpose::BreakpointCondition(file, line);
        let form = Form::new("Breakpoint condition", "Set", purpose)
            .note(&note)
            .text("Condition", &now);
        self.open_form(form, ui);
    }

    /// Takes what was typed into the condition form.
    ///
    /// # Errors
    ///
    /// When the debugger could not read it.
    pub(super) fn set_condition(
        &mut self,
        file: &str,
        line: usize,
        condition: &str,
    ) -> Result<(), String> {
        if !condition.trim().is_empty() {
            Condition::parse(condition)?;
        }
        self.breakpoints.set_condition(file, line, condition);
        self.say_set(file, line);
        self.show_markers();
        Ok(())
    }

    pub(super) fn remove_breakpoints(&mut self) {
        self.breakpoints.clear();
        self.say("All breakpoints removed");
        self.show_markers();
    }

    /// Puts breakpoints back where they are in the file, when the changes of
    /// the tab at `index` are about to be dropped.
    pub(super) fn drop_unsaved_moves(&mut self, index: usize) {
        if let Some(Page::Text(page)) = self.tabs.get(index).map(|tab| &tab.page) {
            let document = &page.document;
            let name = &document.name;
            self.breakpoints
                .edited(name, document.text(), document.saved_text());
            self.debugger
                .text_edited(name, document.text(), document.saved_text());
        }
    }
}
