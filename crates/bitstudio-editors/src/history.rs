//! What is edited, with its history: every change is one undoable step.

use std::collections::VecDeque;

use rivet_space::{Draft, Level};

/// The most steps kept for undo.
const MAX_STEPS: usize = 100;

/// What a text file can hold.
pub trait Written: Clone + PartialEq {
    /// The text of its file.
    fn to_text(&self) -> String;
}

impl Written for Level {
    fn to_text(&self) -> String {
        Level::to_text(self)
    }
}

impl Written for Draft {
    fn to_text(&self) -> String {
        Draft::to_text(self)
    }
}

/// A level or a mesh being edited.
#[derive(Debug)]
pub struct Document<T> {
    now: T,
    /// The text of its file, but for how lines end.
    saved: String,
    /// What it was before each step.
    undo: VecDeque<T>,
    redo: Vec<T>,
    /// What the last step did, while more of the same joins it.
    run: Option<String>,
}

impl<T: Written> Document<T> {
    /// A document that matches its file.
    pub fn new(now: T) -> Document<T> {
        Document {
            saved: now.to_text(),
            now,
            undo: VecDeque::new(),
            redo: Vec::new(),
            run: None,
        }
    }

    /// It as it is now.
    pub fn now(&self) -> &T {
        &self.now
    }

    /// Whether it differs from what was last saved.
    pub fn is_dirty(&self) -> bool {
        self.now.to_text() != self.saved
    }

    /// Records that it is now in its file.
    pub fn mark_saved(&mut self) {
        self.saved = self.now.to_text();
        self.end_run();
    }

    /// Makes the next change a step of its own, even if it goes on with the last one.
    pub fn end_run(&mut self) {
        self.run = None;
    }

    /// Changes it. Changes in a row with the same name are one step, so that typing
    /// is not undone letter by letter, nor a drag pixel by pixel.
    pub fn change(&mut self, run: Option<&str>, change: impl FnOnce(&mut T)) {
        let before = self.now.clone();
        change(&mut self.now);
        if self.now == before {
            return;
        }
        self.redo.clear();
        if run.is_none() || self.run.as_deref() != run {
            self.undo.push_back(before);
            self.run = run.map(str::to_owned);
            if self.undo.len() > MAX_STEPS {
                self.undo.pop_front();
            }
        } else if self.undo.back() == Some(&self.now) {
            // Back where it began, there is nothing left to undo.
            self.undo.pop_back();
            self.end_run();
        }
    }

    /// Takes the last step back.
    pub fn undo(&mut self) {
        self.end_run();
        if let Some(before) = self.undo.pop_back() {
            self.redo.push(std::mem::replace(&mut self.now, before));
        }
    }

    /// Does the last undone step again.
    pub fn redo(&mut self) {
        self.end_run();
        if let Some(after) = self.redo.pop() {
            self.undo.push_back(std::mem::replace(&mut self.now, after));
        }
    }
}
