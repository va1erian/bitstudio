//! Checking while typing, the problems list and the console.

use super::msg::Msg;
use super::state::Studio;
use super::tab::Tab;
use crate::jobs::{CheckRequest, CheckResult, MeasureRequest, Measured};
use crate::model::files::FileKind;
use rivet_project::{Problem, Unsaved};
use xui::Ui;
use xui::icon::{IconRef, Lucide};
use xui::widget::ListModel;

/// The most lines the console keeps.
const CONSOLE: usize = 1000;

/// The rows of the list, and whether each is an error.
struct Rows(Vec<([String; 3], bool)>);

impl ListModel for Rows {
    fn rows(&self) -> usize {
        self.0.len()
    }

    fn cell(&self, row: usize, column: usize) -> Option<&str> {
        self.0.get(row)?.0.get(column).map(String::as_str)
    }

    fn icon(&self, row: usize) -> Option<IconRef> {
        let (_, is_error) = self.0.get(row)?;
        let icon = if *is_error {
            Lucide::CircleX
        } else {
            Lucide::TriangleAlert
        };
        Some(IconRef::Lucide(icon))
    }
}

/// The file, line and column a line of output starts with.
fn location(line: &str) -> Option<(&str, usize, usize)> {
    let mut parts = line.splitn(4, ':');
    let file = parts.next()?;
    let number = parts.next()?.parse().ok()?;
    let column = parts.next().and_then(|c| c.parse().ok()).unwrap_or(1);
    file.contains('.').then_some((file, number, column))
}

impl Studio {
    /// Checks the project as it is in the editors now.
    pub(super) fn request_check(&mut self) {
        self.generation += 1;
        self.reload_clean_tabs();
        match self.project_now() {
            Some(request) => {
                self.checked_for = Some(request.target);
                self.checker.request(request);
            }
            None => {
                self.checked_for = None;
                self.checked_generation = self.generation;
            }
        }
    }

    /// The project as it is in the editors, for the machine of the current file.
    pub(super) fn project_now(&self) -> Option<CheckRequest> {
        let project = self.project.as_ref()?;
        let unsaved: Unsaved = self
            .tabs
            .iter()
            .filter_map(Tab::text)
            .filter(|page| page.document.dirty())
            .map(|page| (page.document.name.clone(), page.document.bytes()))
            .collect();
        Some(CheckRequest {
            generation: self.generation,
            root: project.root().to_owned(),
            target: self.shown_target(),
            unsaved,
        })
    }

    pub(super) fn checked(&mut self, result: CheckResult) {
        if result.generation != self.generation {
            return;
        }
        self.checked_generation = result.generation;
        self.checks += 1;
        *self.index.borrow_mut() = result.index;
        self.set_book(result.book);
        self.set_problems(result.problems);
        // With errors, the sizes from before them stay.
        if !self.problems.iter().any(Problem::is_error) && !self.debounce.pending() {
            self.request_sizes();
        }
    }

    /// Has the game measured for the consoles, which takes a while.
    fn request_sizes(&self) {
        if let Some(request) = self.project_now() {
            self.measurer.request(MeasureRequest(request));
        }
    }

    pub(super) fn measured(&mut self, measured: Measured) {
        if measured.generation == self.generation {
            self.show_memory(measured.rows);
        }
    }

    pub(super) fn show_memory(&mut self, rows: Vec<[String; 4]>) {
        let model: Vec<Vec<String>> = rows.iter().map(|row| row.to_vec()).collect();
        self.widgets.memory.get().refresh_model(model);
        self.memory = rows;
    }

    pub(super) fn set_problems(&mut self, problems: Vec<Problem>) {
        self.problems = problems;
        let rows = self
            .problems
            .iter()
            .map(|p| {
                let mut message = p.message.clone();
                if let Some(help) = &p.help {
                    message = format!("{message} ({help})");
                }
                let place = p.place.as_ref();
                let cells = [
                    message,
                    place.map_or(String::new(), |p| p.file.clone()),
                    place.map_or(String::new(), |p| p.line.to_string()),
                ];
                (cells, p.is_error())
            })
            .collect();
        self.widgets.problems.get().set_model(Rows(rows));
        self.show_markers();
        let count = match self.problems.len() {
            0 => "No problems".to_owned(),
            1 => "1 problem".to_owned(),
            n => format!("{n} problems"),
        };
        let title = match self.problems.len() {
            0 => "Problems".to_owned(),
            n => format!("Problems ({n})"),
        };
        self.widgets.bottom.get().rename_page(0, &title);
        self.widgets.status.get().set_text(2, &count);
    }

    /// Opens what a problem or a line of output names: code at the place, a
    /// map, a level or a mesh with what is on that line chosen.
    fn go_to_place(&mut self, file: &str, line: usize, column: usize, ui: &Ui<Msg>) {
        let is_text = self.tabs.iter().any(|tab| tab.name() == file);
        let has_places = matches!(
            FileKind::of(file),
            FileKind::Map | FileKind::Level | FileKind::Mesh
        );
        if has_places && !is_text {
            let root = self.project.as_ref().map(|project| project.root());
            let open = root.is_some_and(|root| self.asset_editors.is_open(&root.join(file)));
            self.open_file_at(file, Some(line), ui);
            // Its window cannot be brought to the front from here.
            if open {
                self.say(&format!("{file}: line {line} is shown in its own window"));
            }
        } else {
            self.go_to(file, line, column);
        }
    }

    pub(super) fn go_to_problem(&mut self, row: usize, ui: &Ui<Msg>) {
        let Some(place) = self.problems.get(row).and_then(|p| p.place.clone()) else {
            return;
        };
        self.go_to_place(&place.file, place.line, place.column, ui);
    }

    /// Adds a line to the console.
    pub(super) fn log(&mut self, line: impl Into<String>) {
        self.log_lines(vec![line.into()]);
    }

    pub(super) fn log_lines(&mut self, lines: Vec<String>) {
        for line in lines {
            self.console.extend(line.lines().map(str::to_owned));
        }
        let excess = self.console.len().saturating_sub(CONSOLE);
        self.console.drain(..excess);
        self.show_console();
    }

    pub(super) fn show_console(&self) {
        let list = self.widgets.console.get();
        let rows: Vec<Vec<String>> = self.console.iter().map(|l| vec![l.clone()]).collect();
        list.refresh_model(rows);
        if let Some(last) = self.console.len().checked_sub(1) {
            list.ensure_visible(last);
        }
    }

    pub(super) fn go_to_console_line(&mut self, row: usize, ui: &Ui<Msg>) {
        let Some((file, line, column)) = self
            .console
            .get(row)
            .and_then(|l| location(l))
            .map(|(f, l, c)| (f.to_owned(), l, c))
        else {
            return;
        };
        self.go_to_place(&file, line, column, ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_lines_name_places() {
        assert_eq!(location("src/a.rv:3:7: bad"), Some(("src/a.rv", 3, 7)));
        assert_eq!(location("src/a.rv:3: index 7"), Some(("src/a.rv", 3, 1)));
        assert_eq!(location("Built: ok"), None);
        assert_eq!(location("plain"), None);
    }
}
