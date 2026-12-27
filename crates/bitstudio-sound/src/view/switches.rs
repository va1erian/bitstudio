//! The buttons that say which machine is heard, and what each cannot play.

use std::cell::RefCell;
use std::sync::Arc;

use rivet_project::Target;
use xui_core::arrange::{Build, Handle, toggle_button};
use xui_core::widget::{HasText, ToggleButton};

use super::SoundMsg;
use super::list::Entry;
use crate::model::{Instrument, Limit, Roll, limits};

const COUNT: usize = Target::FLAT.len();

/// What there is to say about each machine, in the order of [`Target::FLAT`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Remarks(pub [Remark; COUNT]);

/// What there is to say about a machine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Remark {
    /// Why it cannot play what is chosen.
    pub problem: Option<String>,
    /// What it plays in another way than it is written.
    pub limits: Vec<String>,
}

impl Remarks {
    /// What each machine cannot play of `entry` as it is written. `band` has the
    /// instruments that it can use.
    pub fn of(entry: Option<&Entry>, band: &[Arc<Instrument>]) -> Remarks {
        let met = match entry {
            Some(Entry::Piece(piece)) => limits(&Roll::new(piece, 0, &[]), piece, band),
            _ => Vec::new(),
        };
        let count = |limit| met.iter().filter(|(_, other)| *other == limit).count();
        Remarks(Target::FLAT.map(|target| {
            let own = Limit::ALL.into_iter().filter(|l| l.is_on(target));
            let counted = own.map(|limit| (limit, count(limit)));
            Remark {
                problem: entry.and_then(|e| Some(e.problems().on(target)?.to_owned())),
                limits: counted
                    .filter(|(_, count)| *count > 0)
                    .map(|(limit, count)| limit.says(count))
                    .collect(),
            }
        }))
    }

    pub fn on(&self, target: Target) -> &Remark {
        let at = Target::FLAT.iter().position(|other| *other == target);
        &self.0[at.unwrap_or(0)]
    }
}

pub(super) struct Switches<M: 'static> {
    buttons: [Handle<ToggleButton<M>>; COUNT],
    shown: RefCell<Remarks>,
}

impl<M: 'static> Default for Switches<M> {
    fn default() -> Switches<M> {
        Switches {
            buttons: std::array::from_fn(|_| Handle::new()),
            shown: RefCell::default(),
        }
    }
}

impl<M: Clone + 'static> Switches<M> {
    /// The buttons in the order of [`Target::FLAT`].
    pub fn build(
        &self,
        map: impl Fn(SoundMsg) -> M + Clone + 'static,
    ) -> [Build<ToggleButton<M>, M>; COUNT] {
        std::array::from_fn(|at| {
            let (target, map) = (Target::FLAT[at], map.clone());
            toggle_button(target.title())
                .on_toggle(move |_| map(SoundMsg::Hear(target)))
                .bind(&self.buttons[at])
        })
    }

    /// Marks the machine that is heard.
    pub fn hear(&self, target: Target) {
        for (other, button) in Target::FLAT.into_iter().zip(&self.buttons) {
            button.get().set_checked(other == target);
        }
    }

    /// Puts a mark on the machines that cannot play what is chosen; resting on a
    /// button tells more.
    pub fn remark(&self, new: Remarks) {
        let old = self.shown.replace(new.clone());
        for (at, (old, new)) in old.0.iter().zip(&new.0).enumerate() {
            if old == new {
                continue;
            }
            let (title, button) = (Target::FLAT[at].title(), self.buttons[at].get());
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
