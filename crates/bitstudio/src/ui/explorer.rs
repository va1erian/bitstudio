//! The tree of the project's files and the changes made to them.

use super::debugger::is_code;
use super::form::{Form, Purpose};
use super::msg::Msg;
use super::state::Studio;
use crate::assets::AssetFile;
use crate::model::files::{self, FileKind, Node};
use crate::model::new_files::{mistake_in_figure, mistake_in_level, mistake_in_mesh};
use rivet_compiler::is_sound_file;
use rivet_project::Kind;
use std::path::Path;
use std::sync::Arc;
use xui::Ui;
use xui::icon::Lucide;
use xui::widget::TreeRow;

fn icon(node: &Node) -> Lucide {
    if node.folder {
        return Lucide::Folder;
    }
    match FileKind::of(&node.name) {
        FileKind::Picture => Lucide::Image,
        FileKind::Map => Lucide::Grid3x3,
        FileKind::Level => Lucide::Box,
        FileKind::Mesh => Lucide::Package,
        FileKind::Figure => Lucide::Users,
        FileKind::Wave => Lucide::Volume2,
        FileKind::Text if node.name.ends_with(".rv") => Lucide::FileCode,
        FileKind::Text if is_sound_file(&node.name) => Lucide::Disc,
        FileKind::Text => Lucide::FileText,
    }
}

impl Studio {
    /// Reads the project's folder again.
    pub(super) fn refresh_tree(&mut self) {
        let scanned = self.project.as_ref().map(|p| files::scan(p.root()));
        self.entries = match scanned {
            Some(Ok((entries, more))) => {
                if more && !self.truncated {
                    self.log(format!("only the first {} files are listed", files::MOST));
                }
                self.truncated = more;
                entries
            }
            Some(Err(error)) => {
                self.log(format!("cannot read the project's folder: {error}"));
                Vec::new()
            }
            None => {
                self.truncated = false;
                Vec::new()
            }
        };
        let rows: Vec<TreeRow> = self
            .entries
            .iter()
            .map(|node| {
                TreeRow::new(node.label.clone(), node.depth)
                    .expandable(node.folder)
                    .expanded(node.folder && !self.collapsed.contains(&node.name))
                    .icon(xui::icon::IconRef::Lucide(icon(node)))
            })
            .collect();
        let tree = self.widgets.tree.get();
        tree.refresh_rows(&rows);
        let selected = self.selected.clone();
        if let Some(name) = selected {
            self.select_name(&name);
        }
    }

    pub(super) fn select_name(&mut self, name: &str) {
        let row = self.entries.iter().position(|n| n.name == name);
        self.selected = row.map(|_| name.to_owned());
        self.widgets.tree.get().select(row);
    }

    pub(super) fn select_entry(&mut self, row: usize) {
        self.selected = self.entries.get(row).map(|n| n.name.clone());
    }

    pub(super) fn toggle_folder(&mut self, row: usize, open: bool) {
        if let Some(node) = self.entries.get(row) {
            if open {
                self.collapsed.remove(&node.name);
            } else {
                self.collapsed.insert(node.name.clone());
            }
        }
    }

    pub(super) fn activate_entry(&mut self, row: usize, ui: &Ui<Msg>) {
        self.select_entry(row);
        let Some(node) = self.entries.get(row).filter(|n| !n.folder) else {
            return;
        };
        let name = node.name.clone();
        self.open_file(&name, ui);
    }

    /// Opens a file of the project with the editor for its kind.
    pub(super) fn open_file(&mut self, name: &str, ui: &Ui<Msg>) {
        self.open_file_at(name, None, ui);
    }

    /// Opens a file of the project and, in a map, a level or a mesh, shows what is on `line`.
    pub(super) fn open_file_at(&mut self, name: &str, line: Option<usize>, ui: &Ui<Msg>) {
        if FileKind::of(name) == FileKind::Text {
            self.open_text(name);
        } else if !self.select_asset(name, line)
            && let Err(problem) = self.open_in_editor(name, line, ui)
        {
            self.open_form(Form::message("Cannot open the file", &problem), ui);
        }
    }

    /// Opens a file that has another editor than that of the code, and no tab with it yet.
    fn open_in_editor(
        &mut self,
        name: &str,
        line: Option<usize>,
        ui: &Ui<Msg>,
    ) -> Result<(), String> {
        let Some(project) = &self.project else {
            return Ok(());
        };
        let path = project.root().join(name);
        if !rivet_files::is_file(&path) {
            self.refresh_tree();
            return Err(format!("{name} is no longer there."));
        }
        let kind = FileKind::of(name);
        if kind == FileKind::Wave {
            return self.open_wave(name);
        }
        if self.asset_editors.is_open(&path) {
            return self.show_in_window(name, &path, line);
        }
        // Only as text can what is wrong be seen and put right.
        let mistake = match kind {
            FileKind::Level => mistake_in_level(&path),
            FileKind::Mesh => mistake_in_mesh(&path),
            FileKind::Figure => mistake_in_figure(&path),
            _ => None,
        };
        if let Some(line) = mistake {
            self.go_to(name, line, 1);
            return Ok(());
        }
        let proxy = ui.proxy();
        let file = AssetFile {
            project: project.root().to_owned(),
            name: name.to_owned(),
            // A picture may be there for other machines than the chosen one.
            target: project.machine_of(name, self.target()),
            saved: Arc::new(move || {
                let _ = proxy.send(Msg::AssetSaved);
            }),
        };
        let asset = file.open()?;
        // It is in one tab, as text or in its editor.
        if let Some(index) = self.tabs.iter().position(|tab| tab.name() == name) {
            if self.tabs[index].dirty() {
                self.select_tab(index);
                self.say(&format!("Save {name} first to see it in its editor"));
                return Ok(());
            }
            self.close_tab(index);
        }
        self.show_asset(name, &asset)?;
        if line.is_some() {
            self.select_asset(name, line);
        }
        Ok(())
    }

    /// Shows what is on `line` of a file in the window that has its editor. The window cannot
    /// be brought to the front from here.
    fn show_in_window(
        &mut self,
        name: &str,
        path: &Path,
        line: Option<usize>,
    ) -> Result<(), String> {
        let Some(line) = line else {
            return Err(format!(
                "{name} is open in its own window. Attach it as a tab there to have it here."
            ));
        };
        self.asset_editors.show_line(path, line);
        self.say(&format!("{name}: line {line} is shown in its own window"));
        Ok(())
    }

    pub(super) fn asset_saved(&mut self) {
        self.reload_assets();
        self.refresh_tree();
        self.request_check();
    }

    /// The folder new files are suggested in: the selected one, or the one the
    /// selected file is in, else `fallback`, which also stands in for `src/`.
    fn folder_for(&self, fallback: &str) -> String {
        let selected = self.selected.as_deref();
        let node = self
            .entries
            .iter()
            .find(|n| Some(n.name.as_str()) == selected);
        let folder = match node {
            Some(node) if node.folder => format!("{}/", node.name),
            Some(node) => node
                .name
                .rsplit_once('/')
                .map_or(String::new(), |(folder, _)| format!("{folder}/")),
            None => return fallback.to_owned(),
        };
        // The open source file is usually the selected one; pictures and maps
        // do not belong beside it.
        if folder == "src/" {
            return fallback.to_owned();
        }
        folder
    }

    pub(super) fn new_file_form(&mut self, ui: &Ui<Msg>) {
        if self.project.is_some() {
            // Beside a sound file another one is likely wanted.
            let sounds = self.selected.as_deref().is_some_and(is_sound_file);
            let extension = if sounds { "snd" } else { "rv" };
            let name = format!("{}new.{extension}", self.folder_for("src/"));
            let form = Form::new("New file", "Create", Purpose::NewFile)
                .note("Code goes in a .rv file, sounds and music in a .snd file.")
                .text("Name", &name);
            self.open_form(form, ui);
        }
    }

    pub(super) fn new_picture_form(&mut self, ui: &Ui<Msg>) {
        if self.project.is_some() {
            let name = format!("{}picture.png", self.folder_for("gfx/"));
            let form = Form::new("New picture", "Create", Purpose::NewPicture)
                .text("Name", &name)
                .text("Width in pixels", "16")
                .text("Height in pixels", "16");
            self.open_form(form, ui);
        }
    }

    pub(super) fn new_map_form(&mut self, ui: &Ui<Msg>) {
        if self.project.is_none() {
            return;
        }
        let name = format!("{}level.map", self.folder_for("maps/"));
        let mut sets: Vec<String> = self
            .entries
            .iter()
            .filter(|n| !n.folder && FileKind::of(&n.name) == FileKind::Picture)
            .map(|n| n.name.clone())
            .collect();
        sets.insert(0, "(none)".to_owned());
        let form = Form::new("New map", "Create", Purpose::NewMap)
            .text("Name", &name)
            .text("Width in cells", "40")
            .text("Height in cells", "28")
            .choice("Tile set", sets, 0);
        self.open_form(form, ui);
    }

    pub(super) fn new_level_form(&mut self, ui: &Ui<Msg>) {
        let Some(is_space) = self.is_space() else {
            return;
        };
        let form = if is_space {
            let name = format!("{}new.level", self.folder_for("levels/"));
            Form::new("New level", "Create", Purpose::NewLevel).text("Name", &name)
        } else {
            let text = "Levels are for 3D projects. In a 2D one, make a map.";
            Form::message("No level here", text)
        };
        self.open_form(form, ui);
    }

    pub(super) fn new_mesh_form(&mut self, ui: &Ui<Msg>) {
        let Some(is_space) = self.is_space() else {
            return;
        };
        let form = if is_space {
            let name = format!("{}new.mesh", self.folder_for("models/"));
            Form::new("New mesh", "Create", Purpose::NewMesh).text("Name", &name)
        } else {
            let text = "Meshes are for 3D projects. In a 2D one, make a picture.";
            Form::message("No mesh here", text)
        };
        self.open_form(form, ui);
    }

    /// Whether the project is one for 3D, if there is one.
    fn is_space(&self) -> Option<bool> {
        let project = self.project.as_ref()?;
        Some(project.manifest.targets.kind() == Kind::Space)
    }

    /// Opens the selected file in the code editor, whatever kind it is.
    pub(super) fn open_as_text(&mut self) {
        match self.selected.clone() {
            Some(name) => {
                self.open_text(&name);
            }
            None => self.say("Select a file in the explorer first"),
        }
    }

    pub(super) fn rename_form(&mut self, ui: &Ui<Msg>) {
        let Some(name) = self.selected.clone() else {
            self.say("Select a file in the explorer first");
            return;
        };
        let form =
            Form::new("Rename", "Rename", Purpose::Rename(name.clone())).text("New name", &name);
        self.open_form(form, ui);
    }

    pub(super) fn delete_form(&mut self, ui: &Ui<Msg>) {
        let Some(name) = self.selected.clone() else {
            self.say("Select a file in the explorer first");
            return;
        };
        let unsaved = self.tabs.iter().any(|tab| {
            tab.settle();
            tab.name() == name && tab.dirty()
        });
        let mut form = Form::new("Delete", "Delete", Purpose::Delete(name.clone()))
            .note(&format!("Delete {name}? This cannot be undone."));
        if unsaved {
            form = form.note("Its unsaved changes are lost too.");
        }
        self.open_form(form, ui);
    }

    /// The window of a picture, a map or a level would go on writing to the old path, and that of a
    /// figure would wait for it.
    fn refuse_while_edited(&self, root: &Path, name: &str) -> Result<(), String> {
        if self.asset_editors.is_open(&root.join(name)) {
            return Err(format!("Close the window of {name} first."));
        }
        Ok(())
    }

    /// Renames a file or folder and carries its open tabs along.
    pub(super) fn rename(&mut self, from: &str, typed: &str) -> Result<(), String> {
        let Some(root) = self.project.as_ref().map(|p| p.root().to_owned()) else {
            return Ok(());
        };
        let to = files::clean_name(typed)?;
        if to == from {
            return Ok(());
        }
        self.refuse_while_edited(&root, from)?;
        if self.asset_open_in(from) {
            return Err(format!("Close the tab editing {from} first."));
        }
        let code = holds_code(&root, from) || is_code(&to);
        files::rename(&root, from, &to)?;
        self.breakpoints.renamed(from, &to);
        self.debugger.renamed(from, &to);
        if code {
            self.code_is_newer();
        }
        for index in 0..self.tabs.len() {
            let Some(name) = self.tabs[index].movable_name() else {
                continue;
            };
            if name == from {
                name.clone_from(&to);
            } else if let Some(rest) = name.strip_prefix(&format!("{from}/")) {
                *name = format!("{to}/{rest}");
            }
            self.retitle(index);
        }
        self.show_markers();
        self.selected = Some(to);
        self.refresh_tree();
        self.request_check();
        Ok(())
    }

    pub(super) fn delete(&mut self, name: &str) -> Result<(), String> {
        let Some(root) = self.project.as_ref().map(|p| p.root().to_owned()) else {
            return Ok(());
        };
        self.refuse_while_edited(&root, name)?;
        let itself = self.tabs.iter().any(|t| t.name() == name);
        if !itself && self.asset_open_in(name) {
            return Err(format!("Close the tabs of the files in {name} first."));
        }
        files::delete(&root, name)?;
        while let Some(index) = self.tabs.iter().position(|t| t.name() == name) {
            self.close_tab(index);
        }
        self.breakpoints.removed(name);
        self.code_changed(name);
        self.show_markers();
        self.selected = None;
        self.refresh_tree();
        self.request_check();
        Ok(())
    }
}

/// Whether `name` is a file of the program, or a folder with one in it.
fn holds_code(root: &Path, name: &str) -> bool {
    if !rivet_files::is_folder(&root.join(name)) {
        return is_code(name);
    }
    // What cannot be listed to the end may hold some.
    files::scan_folder(root, name).map_or(true, |(nodes, more)| {
        more || nodes.iter().any(|n| !n.folder && is_code(&n.name))
    })
}
