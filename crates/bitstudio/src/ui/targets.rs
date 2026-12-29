//! The machine that games are built for: its chooser in the toolbar and its entries
//! in the menu, which show those of the project.

use super::chrome;
use super::msg::{Cmd, Msg};
use super::state::Studio;
use rivet_project::{Kind, Target, Targets};
use xui::arrange::{Handle, LayoutExt, column, combo_box};
use xui::widget::{ComboBox, Menu};

/// The commands that choose a machine, with its [`Target::id`]. "PC" is the one of the
/// project's kind.
const COMMANDS: [(Cmd, &str); 5] = [
    (Cmd::TargetPc, "pc"),
    (Cmd::TargetMegaDrive, "md"),
    (Cmd::TargetSnes, "snes"),
    (Cmd::TargetPs1, "ps1"),
    (Cmd::TargetNintendo64, "n64"),
];

/// The chooser in the toolbar. Its items cannot change, so that it is made anew for
/// other machines.
#[derive(Default)]
pub(super) struct Chooser {
    targets: Vec<Target>,
    combo: Handle<ComboBox<Msg>>,
}

impl Studio {
    /// What the project is made for; without one, all of 2D.
    pub(super) fn targets(&self) -> Targets {
        match &self.project {
            Some(project) => project.manifest.targets.clone(),
            None => Targets::all(Kind::Flat),
        }
    }

    /// The machine chosen in the toolbar, or the first of a project that does not have
    /// that one.
    pub(super) fn target(&self) -> Target {
        let targets = self.targets();
        let chosen = targets.named(&self.settings.target);
        chosen.unwrap_or(targets.first())
    }

    /// The machine that the current file is looked at for: the chosen one, unless the file
    /// is for others.
    pub(super) fn shown_target(&self) -> Target {
        let shown = self.project.as_ref().zip(self.current_tab());
        shown.map_or(self.target(), |(project, tab)| {
            project.machine_of(tab.name(), self.target())
        })
    }

    /// Obeys one of the [`COMMANDS`].
    pub(super) fn choose_target(&mut self, command: Cmd) {
        let ids = COMMANDS.iter().find(|(of, _)| *of == command);
        let Some(target) = ids.and_then(|(_, id)| self.targets().named(id).ok()) else {
            return;
        };
        self.settings.target = target.id().to_owned();
        self.show_target();
        self.keep_settings();
        self.request_check();
    }

    /// Shows the machines of the project, and which is chosen, in the menu, the
    /// toolbar and the status bar, and lets that one be heard.
    pub(super) fn show_target(&mut self) {
        let (targets, chosen) = (self.targets(), self.target());
        mark(&self.widgets.menu.get(), &targets, chosen);
        if self.chooser.targets != targets.list() {
            self.make_chooser(targets.list());
        }
        let row = targets.list().iter().position(|target| *target == chosen);
        self.chooser.combo.get().select(row.unwrap_or_default());
        self.widgets.status.get().set_text(3, chosen.title());
        self.hear(chosen);
    }

    fn make_chooser(&mut self, targets: &[Target]) {
        let names: Vec<&str> = targets.iter().map(|target| target.title()).collect();
        let commands: Vec<Cmd> = targets.iter().filter_map(|t| command(*t)).collect();
        let combo = Handle::new();
        let layout = column().child(
            combo_box(&names)
                .on_select(move |row| Msg::Do(commands[row]))
                .bind(&combo)
                .height(28),
        );
        match self.widgets.target.get().set_layout(layout) {
            Ok(()) => {
                self.chooser = Chooser {
                    targets: targets.to_vec(),
                    combo,
                }
            }
            Err(error) => self.log(format!("cannot show the targets: {error}")),
        }
    }
}

fn command(target: Target) -> Option<Cmd> {
    let found = COMMANDS.iter().find(|(_, id)| *id == target.id());
    found.map(|(command, _)| *command)
}

fn mark(menu: &Menu<Msg>, targets: &Targets, chosen: Target) {
    for (command, id) in COMMANDS {
        let entry = chrome::menu_id(command);
        menu.set_enabled(entry, targets.named(id).is_ok());
        menu.set_checked(entry, id == chosen.id());
    }
}
