//! The buttons that say which machine is heard, and what each cannot play.

use std::cell::RefCell;
use std::sync::Arc;

use rivet_project::{Kind, Target};
use xui_core::app::Ui;
use xui_core::arrange::{Entry as Placed, Handle, LayoutExt, toggle_button};
use xui_core::widget::{HasText, Placeable, ToggleButton};

use super::SoundMsg;
use super::list::Entry;
use crate::model::{Instrument, Limit, Roll, limits};

/// What there is to say about each machine of a kind of project.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Remarks(pub Vec<(Target, Remark)>);

/// What there is to say about a machine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Remark {
    /// Why it cannot play what is chosen.
    pub problem: Option<String>,
    /// What it plays in another way than it is written.
    pub limits: Vec<String>,
}

impl Remarks {
    /// What each machine of `project` cannot play of `entry` as it is written. `band` has
    /// the instruments that it can use.
    pub fn of(project: Kind, entry: Option<&Entry>, band: &[Arc<Instrument>]) -> Remarks {
        let met = match entry {
            Some(Entry::Piece(piece)) => limits(&Roll::new(piece, 0, &[]), piece, band),
            _ => Vec::new(),
        };
        let count = |limit| met.iter().filter(|(_, other)| *other == limit).count();
        let remark = |target| {
            let own = Limit::ALL.into_iter().filter(|l| l.is_on(target));
            let counted = own.map(|limit| (limit, count(limit)));
            let remark = Remark {
                problem: entry.and_then(|e| Some(e.problems().on(target)?.to_owned())),
                limits: counted
                    .filter(|(_, count)| *count > 0)
                    .map(|(limit, count)| limit.says(count))
                    .collect(),
            };
            (target, remark)
        };
        Remarks(project.targets().iter().copied().map(remark).collect())
    }

    /// What there is to say about `target`: nothing if it is a machine of others.
    pub fn on(&self, target: Target) -> Remark {
        let found = self.0.iter().find(|(other, _)| *other == target);
        found.map(|(_, remark)| remark.clone()).unwrap_or_default()
    }
}

/// Room for its name and a mark, in dips.
fn width(target: Target) -> f32 {
    match target {
        Target::Pc | Target::Pc3d => 48.0,
        Target::MegaDrive => 96.0,
        Target::Snes => 120.0,
        Target::Ps1 | Target::Nintendo64 => 100.0,
    }
}

pub(super) struct Switches<M: 'static> {
    /// One for each machine there is. Only those of the project's kind are shown.
    buttons: Vec<(Target, Handle<ToggleButton<M>>)>,
    shown: RefCell<Remarks>,
}

impl<M: 'static> Default for Switches<M> {
    fn default() -> Switches<M> {
        Switches {
            buttons: Kind::ALL
                .iter()
                .flat_map(|kind| kind.targets())
                .map(|target| (*target, Handle::new()))
                .collect(),
            shown: RefCell::default(),
        }
    }
}

impl<M: Clone + 'static> Switches<M> {
    /// The buttons, of which [`Switches::show`] hides some.
    pub fn build(&self, map: impl Fn(SoundMsg) -> M + Clone + 'static) -> Vec<Placed<M>> {
        let button = |(target, button): &(Target, Handle<ToggleButton<M>>)| {
            let (target, map) = (*target, map.clone());
            let build = toggle_button(target.title())
                .on_toggle(move |_| map(SoundMsg::Hear(target)))
                .bind(button);
            build.width(width(target))
        };
        self.buttons.iter().map(button).collect()
    }

    /// Shows the machines of a kind of project.
    pub fn show(&self, ui: &Ui<M>, kind: Kind) {
        for (target, button) in &self.buttons {
            ui.set_visible(button.get().id(), target.kind() == kind);
        }
    }

    /// Marks the machine that is heard.
    pub fn hear(&self, target: Target) {
        for (other, button) in &self.buttons {
            button.get().set_checked(*other == target);
        }
    }

    /// Puts a mark on the machines that cannot play what is chosen; resting on a
    /// button tells more.
    pub fn remark(&self, new: Remarks) {
        let old = self.shown.replace(new.clone());
        for (target, button) in &self.buttons {
            let new = new.on(*target);
            if old.on(*target) == new {
                continue;
            }
            let (title, button) = (target.title(), button.get());
            button.set_text(&match new.problem {
                Some(_) => format!("{title} !"),
                None => title.to_owned(),
            });
            let lines: Vec<&str> = (new.problem.iter().chain(&new.limits))
                .map(String::as_str)
                .collect();
            // Without a tip, the mark and the line below still tell.
            let _ = button.set_tooltip(&lines.join("\n"));
        }
    }

    pub fn remarks(&self) -> Remarks {
        self.shown.borrow().clone()
    }
}
